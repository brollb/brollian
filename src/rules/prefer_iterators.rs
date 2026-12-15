//! A loop that only accumulates a list is a pipeline written out by hand.
//!
//! `let mut out = Vec::new(); for x in xs { if !keep(x) { continue; } out.push(f(x)) }`
//! spends three constructs — a mutable local, a loop, and a branch — on what
//! `xs.iter().filter(..).map(..).collect()` says in one expression. `continue` is a
//! filter, `break` is a stopping condition, the `push` is a map, and the loop form
//! itself is only bookkeeping. All three spellings count: a plain `for`, a
//! `while let Some(x) = it.next()` doing its own stepping, and a bare `loop` with a
//! `match it.next()` whose `None` arm restates what an iterator's end already says.
//!
//! Whether the chain reads better is a judgement — sometimes the loop is the clearer
//! thing — so this asks rather than tells.
//!
//! What keeps the question honest is the guards, each present because a real loop
//! would otherwise have been asked about in error:
//!
//! - the loop draws items from another list, and not mutably — `iter_mut()` hides
//!   effects a mapping cannot have;
//! - the body's only effect is the accumulation: reading the list back,
//!   overwriting an entry, building a second list, or carrying state across
//!   iterations is a fold, and no combinator chain says it;
//! - no `return`, `?`, or `.await`: those leave the function, propagate an error,
//!   or take an async step, none of which a `map` closure can, so the suggested
//!   chain would not compile;
//! - no labeled `break`/`continue`, which cross loop nesting;
//! - and for the `.next()` forms, the body must not step the source iterator a
//!   second time — a variable number of elements per iteration has no `filter_map`
//!   spelling.
//!
//! The list must also be read after the loop, so the accumulation is the point of
//! the code rather than a dead local rustc already reports.

use std::collections::HashSet;
use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::config::Config;

use super::{is_test_cfg, is_test_path, Finding, Level, Rule};

pub struct PreferIterators;

impl Rule for PreferIterators {
    fn id(&self) -> &'static str {
        "prefer-iterators"
    }

    fn describe(&self) -> &'static str {
        "a loop that only builds a list from another: the same pipeline as \
         `filter`/`map`/`take_while` + `collect`, without the mutable accumulator"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let skip_test_code = config.prefer_iterators.skip_test_code();
        if skip_test_code && is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            findings: Vec::new(),
            skip_tests: skip_test_code,
            in_test: 0,
        };
        visitor.visit_file(file);
        // A macro body can be reached by more than one pass (see `walk_tokens`), so
        // the same loop can be found twice.
        let mut findings = visitor.findings;
        findings.sort_by_key(|f| (f.line, f.column));
        findings.dedup_by_key(|f| (f.line, f.column));
        findings
    }
}

/// One loop that passed the guards and is part of the accumulation.
struct Member {
    line: usize,
    column: usize,
    keyword: &'static str,
    has_continue: bool,
    has_break: bool,
}

struct Visitor {
    findings: Vec<Finding>,
    skip_tests: bool,
    in_test: usize,
}

impl Visitor {
    fn in_tests(&self) -> bool {
        self.skip_tests && self.in_test > 0
    }

    /// Recover the ordinary code inside a macro invocation, as `ignored-errors`
    /// does: the whole body is tried as statements first, then each brace-delimited
    /// group in turn, for a macro with its own grammar. Findings de-duplicate by
    /// position, so seeing the same loop twice is harmless.
    fn walk_tokens(&mut self, tokens: &proc_macro2::TokenStream) {
        use syn::parse::Parser as _;

        if let Ok(stmts) = syn::Block::parse_within.parse2(tokens.clone()) {
            self.scan_statements(&stmts);
            for stmt in &stmts {
                visit::visit_stmt(self, stmt);
            }
        }
        for tree in tokens.clone() {
            if let proc_macro2::TokenTree::Group(group) = tree {
                if group.delimiter() == proc_macro2::Delimiter::Brace {
                    self.walk_tokens(&group.stream());
                }
            }
        }
    }

    /// Find `let mut v = <empty Vec or String>` followed by the loop, or run of
    /// loops, that fills it.
    fn scan_statements(&mut self, stmts: &[syn::Stmt]) {
        for i in 0..stmts.len() {
            let syn::Stmt::Local(local) = &stmts[i] else {
                continue;
            };
            let Some(list) = accumulator_binding(local) else {
                continue;
            };

            let mut members: Vec<Member> = Vec::new();
            let mut j = i + 1;
            loop {
                let Some(stmt) = stmts.get(j) else { break };
                let Some(expr) = as_loop(stmt) else { break };
                let Some((keyword, form)) = classify(expr) else {
                    break;
                };
                let Some((has_continue, has_break)) = scan_body(expr, &form, &list) else {
                    break;
                };
                let span = expr.span();
                members.push(Member {
                    line: span.start().line,
                    column: span.start().column + 1,
                    keyword,
                    has_continue,
                    has_break,
                });
                j += 1;
            }
            if members.is_empty() {
                continue;
            }
            // The accumulation has to be the point of the code: a list built and
            // never read is a dead local, not a pipeline to ask about.
            if !mentioned_after(&stmts[j..], &list) {
                continue;
            }
            for member in members {
                self.findings.push(Finding {
                    rule: "prefer-iterators",
                    line: member.line,
                    column: member.column,
                    message: message(&member, &list),
                    others: Vec::new(),
                });
            }
        }
    }
}

impl<'ast> Visit<'ast> for Visitor {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        let is_test = node.attrs.iter().any(is_test_cfg);
        if is_test {
            self.in_test += 1;
        }
        visit::visit_item_mod(self, node);
        if is_test {
            self.in_test -= 1;
        }
    }

    fn visit_block(&mut self, node: &'ast syn::Block) {
        if !self.in_tests() {
            self.scan_statements(&node.stmts);
        }
        visit::visit_block(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if !self.in_tests() {
            self.walk_tokens(&node.tokens);
        }
        visit::visit_macro(self, node);
    }
}

/// Which loop form, and for the `.next()` forms, the iterator being stepped — the
/// body must not step it a second time.
enum Form {
    For,
    Next { source: Option<String> },
}

impl Form {
    fn source(&self) -> Option<String> {
        match self {
            Form::For => None,
            Form::Next { source } => source.clone(),
        }
    }
}

fn message(member: &Member, list: &str) -> String {
    let control = match (member.has_continue, member.has_break) {
        (true, true) => "`continue` is a filter and `break` is a stopping condition",
        (true, false) => "`continue` is a filter",
        (false, true) => "`break` is a stopping condition",
        (false, false) => "each iteration is a map",
    };
    format!(
        "this {} builds `{list}` by hand: {control} — `filter`/`map`/`take_while` \
         + `collect` say the same without the mutable list",
        member.keyword
    )
}

fn as_loop(stmt: &syn::Stmt) -> Option<&syn::Expr> {
    match stmt {
        syn::Stmt::Expr(expr, _) => match expr {
            syn::Expr::ForLoop(_) | syn::Expr::While(_) | syn::Expr::Loop(_) => Some(expr),
            _ => None,
        },
        _ => None,
    }
}

/// Whether the loop is one of the three shapes that draw from a list.
fn classify(expr: &syn::Expr) -> Option<(&'static str, Form)> {
    match expr {
        syn::Expr::ForLoop(f) => {
            if source_is_mutable(&f.expr) {
                return None;
            }
            Some(("for loop", Form::For))
        }
        syn::Expr::While(w) => {
            let syn::Expr::Let(cond) = &*w.cond else {
                return None;
            };
            if !is_some_pattern(&cond.pat) {
                return None;
            }
            let call = as_next_call(&cond.expr)?;
            Some((
                "while-let loop",
                Form::Next {
                    source: path_key(&call.receiver),
                },
            ))
        }
        syn::Expr::Loop(l) => {
            match l.body.stmts.first()? {
                syn::Stmt::Expr(syn::Expr::Match(m), _) => {
                    let call = as_next_call(&m.expr)?;
                    // Exactly one arm gives up at the end of the source; the rest
                    // consume an item. Any other shape is not hand-stepping.
                    let mut none_arms = 0;
                    for arm in &m.arms {
                        if is_none_pattern(&arm.pat) {
                            if !is_bare_break(&arm.body) {
                                return None;
                            }
                            none_arms += 1;
                        } else if !is_some_pattern(&arm.pat) {
                            return None;
                        }
                    }
                    if none_arms != 1 || m.arms.is_empty() {
                        return None;
                    }
                    Some((
                        "bare `loop`",
                        Form::Next {
                            source: path_key(&call.receiver),
                        },
                    ))
                }
                // `let Some(x) = it.next() else { break };`
                syn::Stmt::Local(local) => {
                    let init = local.init.as_ref()?;
                    let (_, diverge) = init.diverge.as_ref()?;
                    let syn::Expr::Block(diverge) = &**diverge else {
                        return None;
                    };
                    let [syn::Stmt::Expr(syn::Expr::Break(b), _)] = diverge.block.stmts.as_slice()
                    else {
                        return None;
                    };
                    if b.label.is_some() || b.expr.is_some() {
                        return None;
                    }
                    if !is_some_pattern(&local.pat) {
                        return None;
                    }
                    let call = as_next_call(&init.expr)?;
                    Some((
                        "bare `loop`",
                        Form::Next {
                            source: path_key(&call.receiver),
                        },
                    ))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// The loop is stepping the iterator itself — or writing into what it iterates.
fn source_is_mutable(expr: &syn::Expr) -> bool {
    match strip_parens(expr) {
        syn::Expr::Reference(r) => r.mutability.is_some(),
        syn::Expr::MethodCall(m) => {
            let name = m.method.to_string();
            name == "to_mut" || name.ends_with("_mut") || source_is_mutable(&m.receiver)
        }
        _ => false,
    }
}

/// Run the guards over one loop body. `Some((has_continue, has_break))` when the
/// loop is a pure accumulation.
fn scan_body(expr: &syn::Expr, form: &Form, list: &str) -> Option<(bool, bool)> {
    let mut scan = BodyScan::new(list, form.source());
    match expr {
        syn::Expr::ForLoop(f) => {
            if !bind(&f.pat, &mut scan) {
                return None;
            }
            for stmt in &f.body.stmts {
                scan.visit_stmt(stmt);
            }
        }
        syn::Expr::While(w) => {
            let syn::Expr::Let(cond) = &*w.cond else {
                return None;
            };
            if !bind(&cond.pat, &mut scan) {
                return None;
            }
            for stmt in &w.body.stmts {
                scan.visit_stmt(stmt);
            }
        }
        syn::Expr::Loop(l) => {
            match l.body.stmts.first()? {
                // The scrutinee is the stepping the loop form already does, so the
                // arms are scanned but `it.next()` itself is not.
                syn::Stmt::Expr(syn::Expr::Match(m), _) => {
                    for arm in &m.arms {
                        if !bind(&arm.pat, &mut scan) {
                            return None;
                        }
                        if let Some((_, guard)) = &arm.guard {
                            scan.visit_expr(guard);
                        }
                        scan.visit_expr(&arm.body);
                    }
                    for stmt in &l.body.stmts[1..] {
                        scan.visit_stmt(stmt);
                    }
                }
                syn::Stmt::Local(local) => {
                    if !bind(&local.pat, &mut scan) {
                        return None;
                    }
                    for stmt in &l.body.stmts[1..] {
                        scan.visit_stmt(stmt);
                    }
                }
                _ => return None,
            }
        }
        _ => return None,
    }
    scan.verdict()
}

/// Register the names a loop's own binding introduces: per-iteration locals, which
/// assigning to is fine. `false` when one of them shadows the accumulator.
fn bind(pat: &syn::Pat, scan: &mut BodyScan) -> bool {
    let names = collect_pat_idents(pat);
    if names.iter().any(|n| n == &scan.list) {
        return false;
    }
    scan.declared.extend(names);
    true
}

/// One pass over a loop body: what it pushes, and everything else it touches.
struct BodyScan {
    list: String,
    source_receiver: Option<String>,
    pushes: usize,
    mentions: usize,
    declared: HashSet<String>,
    disqualify: Option<&'static str>,
    has_continue: bool,
    has_break: bool,
}

impl BodyScan {
    fn new(list: &str, source_receiver: Option<String>) -> Self {
        Self {
            list: list.to_string(),
            source_receiver,
            pushes: 0,
            mentions: 0,
            declared: HashSet::new(),
            disqualify: None,
            has_continue: false,
            has_break: false,
        }
    }

    fn verdict(self) -> Option<(bool, bool)> {
        if self.disqualify.is_some() {
            return None;
        }
        // Every mention of the list's name was a push receiver: the body never
        // reads it back, overwrites an entry, or passes it into a macro.
        if self.mentions != self.pushes {
            return None;
        }
        if self.pushes == 0 {
            return None;
        }
        Some((self.has_continue, self.has_break))
    }

    /// An assignment is per-iteration when its target was declared inside the loop;
    /// anything else carries state across iterations, which is a fold, not a map.
    fn assign_to(&mut self, left: &syn::Expr) {
        match single_ident(left) {
            Some(name) if self.declared.contains(&name) => {}
            Some(_) => self.disqualify = Some("state carried across iterations"),
            None => self.disqualify = Some("the loop assigns beyond its own locals"),
        }
    }
}

impl<'ast> Visit<'ast> for BodyScan {
    fn visit_local(&mut self, node: &'ast syn::Local) {
        let mut names = Vec::new();
        collect_pat_idents_into(&node.pat, &mut names);
        if names.iter().any(|n| n == &self.list) {
            self.disqualify = Some("the list's name is shadowed inside the loop");
        }
        self.declared.extend(names);
        visit::visit_local(self, node);
        // `let .. else { .. }` — the diverge block is part of what the loop does,
        // and the default visit does not reach it.
        if let Some((_, diverge)) = node.init.as_ref().and_then(|i| i.diverge.as_ref()) {
            visit::visit_expr(self, diverge);
        }
    }

    fn visit_pat_ident(&mut self, node: &'ast syn::PatIdent) {
        if node.ident == self.list {
            self.disqualify = Some("the list's name is shadowed inside the loop");
        }
        visit::visit_pat_ident(self, node);
    }

    fn visit_expr_path(&mut self, node: &'ast syn::ExprPath) {
        if is_plain_ident(node).is_some_and(|ident| ident.to_string() == self.list) {
            self.mentions += 1;
        }
        visit::visit_expr_path(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        let method = node.method.to_string();
        if method == "push" || method == "push_str" {
            let target = single_ident(&node.receiver);
            if target.as_deref() == Some(self.list.as_str()) {
                self.pushes += 1;
            } else if target.is_some_and(|n| self.declared.contains(&n)) {
                // A scratch list built and used within one iteration.
            } else {
                self.disqualify = Some("the loop pushes to a second list");
            }
        } else if method == "next" && node.args.is_empty() {
            // Stepping the source again consumes a variable number of elements
            // per iteration; no `filter_map` closure can do that.
            if self.source_receiver.is_some() && path_key(&node.receiver) == self.source_receiver {
                self.disqualify = Some("the body steps the source iterator again");
            }
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_assign(&mut self, node: &'ast syn::ExprAssign) {
        self.assign_to(&node.left);
        visit::visit_expr_assign(self, node);
    }

    fn visit_expr_binary(&mut self, node: &'ast syn::ExprBinary) {
        if is_compound_assign(&node.op) {
            self.assign_to(&node.left);
        }
        visit::visit_expr_binary(self, node);
    }

    fn visit_expr_break(&mut self, node: &'ast syn::ExprBreak) {
        self.has_break = true;
        // A label crosses loop nesting, which `take_while` on a single stream
        // cannot express.
        if node.label.is_some() {
            self.disqualify = Some("a labeled break crosses loop nesting");
        }
        visit::visit_expr_break(self, node);
    }

    fn visit_expr_continue(&mut self, node: &'ast syn::ExprContinue) {
        self.has_continue = true;
        if node.label.is_some() {
            self.disqualify = Some("a labeled continue crosses loop nesting");
        }
        visit::visit_expr_continue(self, node);
    }

    fn visit_expr_return(&mut self, node: &'ast syn::ExprReturn) {
        self.disqualify = Some("the loop can leave the function mid-accumulation");
        visit::visit_expr_return(self, node);
    }

    fn visit_expr_yield(&mut self, node: &'ast syn::ExprYield) {
        self.disqualify = Some("the loop can yield mid-accumulation");
        visit::visit_expr_yield(self, node);
    }

    fn visit_expr_try(&mut self, node: &'ast syn::ExprTry) {
        self.disqualify = Some("the loop propagates errors with `?`");
        visit::visit_expr_try(self, node);
    }

    fn visit_expr_await(&mut self, node: &'ast syn::ExprAwait) {
        // No closure passed to a combinator can await, so the suggested chain
        // would not compile. Async iteration is a Stream, with its own
        // combinators and its own question.
        self.disqualify = Some("the body takes an async step");
        visit::visit_expr_await(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        // An identifier inside a macro is invisible to the methods above:
        // `warn!(%entries, ..)` and `format!("{entries}")` are reads of the list.
        self.mentions += scan_tokens(&node.tokens, &self.list);
        visit::visit_macro(self, node);
    }
}

/// Whether the list is read after the run of loops.
fn mentioned_after(stmts: &[syn::Stmt], list: &str) -> bool {
    let mut scan = BodyScan::new(list, None);
    for stmt in stmts {
        scan.visit_stmt(stmt);
    }
    scan.mentions > 0
}

/// Occurrences of `list` in a macro's tokens: as an identifier, or inside a
/// format string — `format!("{list}")` reads it just as surely.
fn scan_tokens(tokens: &proc_macro2::TokenStream, list: &str) -> usize {
    let mut count = 0;
    for tree in tokens.clone() {
        match tree {
            proc_macro2::TokenTree::Ident(ident) if ident.to_string() == list => count += 1,
            proc_macro2::TokenTree::Literal(literal) => {
                let text = literal.to_string();
                if ["}", ",", ":"]
                    .iter()
                    .any(|tail| text.contains(&format!("{{{list}{tail}")))
                {
                    count += 1;
                }
            }
            proc_macro2::TokenTree::Group(group) => count += scan_tokens(&group.stream(), list),
            _ => {}
        }
    }
    count
}

/// `let [mut] v = Vec::new() / vec![] / String::new() / …with_capacity(..)`,
/// bound to a plain name — an empty accumulator waiting to be filled.
fn accumulator_binding(local: &syn::Local) -> Option<String> {
    let syn::Pat::Ident(pat) = &local.pat else {
        return None;
    };
    if pat.subpat.is_some() {
        return None;
    }
    let init = local.init.as_ref()?;
    if !is_empty_collection(&init.expr) {
        return None;
    }
    Some(pat.ident.to_string())
}

fn is_empty_collection(expr: &syn::Expr) -> bool {
    match strip_parens(expr) {
        syn::Expr::Call(call) => {
            let syn::Expr::Path(path) = &*call.func else {
                return false;
            };
            if path.qself.is_some() || path.path.leading_colon.is_some() {
                return false;
            }
            // `Vec::new`, `Vec::with_capacity`, `String::new`, … — the two-segment
            // spellings. `vec![]` is the macro one, below.
            if path.path.segments.len() != 2 {
                return false;
            }
            let ty = &path.path.segments[0].ident;
            let constructor = &path.path.segments[1].ident;
            (ty == "Vec" || ty == "String")
                && (constructor == "new" || constructor == "with_capacity")
        }
        syn::Expr::Macro(mac) => {
            mac.mac
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == "vec")
                && matches!(mac.mac.tokens.to_string().trim(), "[]" | "{}")
        }
        _ => false,
    }
}

fn strip_parens(expr: &syn::Expr) -> &syn::Expr {
    match expr {
        syn::Expr::Paren(inner) => strip_parens(&inner.expr),
        other => other,
    }
}

fn strip_pat(pat: &syn::Pat) -> &syn::Pat {
    match pat {
        syn::Pat::Paren(inner) => strip_pat(&inner.pat),
        syn::Pat::Reference(inner) => strip_pat(&inner.pat),
        other => other,
    }
}

/// `<expr>.next()`.
fn as_next_call(expr: &syn::Expr) -> Option<&syn::ExprMethodCall> {
    let syn::Expr::MethodCall(call) = strip_parens(expr) else {
        return None;
    };
    if call.method != "next" || !call.args.is_empty() {
        return None;
    }
    Some(call)
}

fn is_some_pattern(pat: &syn::Pat) -> bool {
    matches!(strip_pat(pat), syn::Pat::TupleStruct(t) if last_segment(&t.path) == "Some")
}

fn is_none_pattern(pat: &syn::Pat) -> bool {
    match strip_pat(pat) {
        // A bare `None` parses as a binding, not a path, so both spellings count.
        syn::Pat::Ident(ident) if ident.subpat.is_none() => ident.ident == "None",
        syn::Pat::Path(path) => last_segment(&path.path) == "None",
        _ => false,
    }
}

fn is_bare_break(expr: &syn::Expr) -> bool {
    match expr {
        syn::Expr::Break(b) => b.label.is_none() && b.expr.is_none(),
        syn::Expr::Block(b) => {
            matches!(
                b.block.stmts.as_slice(),
                [syn::Stmt::Expr(syn::Expr::Break(b), _)] if b.label.is_none() && b.expr.is_none()
            )
        }
        _ => false,
    }
}

fn last_segment(path: &syn::Path) -> String {
    path.segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default()
}

/// The name a simple path expression refers to, or none when the expression is not
/// a plain `a::b` path — a field, a call, a parenthesized something.
fn is_plain_ident(path: &syn::ExprPath) -> Option<&syn::Ident> {
    if path.qself.is_some()
        || path.path.leading_colon.is_some()
        || path.path.segments.len() != 1
        || !matches!(path.path.segments[0].arguments, syn::PathArguments::None)
    {
        return None;
    }
    Some(&path.path.segments[0].ident)
}

fn single_ident(expr: &syn::Expr) -> Option<String> {
    match strip_parens(expr) {
        syn::Expr::Path(path) => is_plain_ident(path).map(|ident| ident.to_string()),
        _ => None,
    }
}

/// The path a receiver names, as a comparable string. `None` when the receiver is
/// not a plain path — the re-stepping guard then stays quiet rather than guess.
fn path_key(expr: &syn::Expr) -> Option<String> {
    let syn::Expr::Path(path) = strip_parens(expr) else {
        return None;
    };
    if path.qself.is_some()
        || path.path.leading_colon.is_some()
        || path
            .path
            .segments
            .iter()
            .any(|s| !matches!(s.arguments, syn::PathArguments::None))
    {
        return None;
    }
    Some(
        path.path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"),
    )
}

fn is_compound_assign(op: &syn::BinOp) -> bool {
    matches!(
        op,
        syn::BinOp::AddAssign(_)
            | syn::BinOp::SubAssign(_)
            | syn::BinOp::MulAssign(_)
            | syn::BinOp::DivAssign(_)
            | syn::BinOp::RemAssign(_)
            | syn::BinOp::BitAndAssign(_)
            | syn::BinOp::BitOrAssign(_)
            | syn::BinOp::BitXorAssign(_)
            | syn::BinOp::ShlAssign(_)
            | syn::BinOp::ShrAssign(_)
    )
}

fn collect_pat_idents(pat: &syn::Pat) -> Vec<String> {
    let mut names = Vec::new();
    collect_pat_idents_into(pat, &mut names);
    names
}

fn collect_pat_idents_into(pat: &syn::Pat, names: &mut Vec<String>) {
    match pat {
        syn::Pat::Ident(ident) => {
            names.push(ident.ident.to_string());
            if let Some((_, sub)) = &ident.subpat {
                collect_pat_idents_into(sub, names);
            }
        }
        syn::Pat::Reference(inner) => collect_pat_idents_into(&inner.pat, names),
        syn::Pat::Paren(inner) => collect_pat_idents_into(&inner.pat, names),
        syn::Pat::Tuple(tuple) => tuple
            .elems
            .iter()
            .for_each(|e| collect_pat_idents_into(e, names)),
        syn::Pat::TupleStruct(tuple) => tuple
            .elems
            .iter()
            .for_each(|e| collect_pat_idents_into(e, names)),
        syn::Pat::Struct(strukt) => strukt
            .fields
            .iter()
            .for_each(|f| collect_pat_idents_into(&f.pat, names)),
        syn::Pat::Slice(slice) => slice
            .elems
            .iter()
            .for_each(|e| collect_pat_idents_into(e, names)),
        syn::Pat::Or(or) => or
            .cases
            .iter()
            .for_each(|e| collect_pat_idents_into(e, names)),
        syn::Pat::Type(typed) => collect_pat_idents_into(&typed.pat, names),
        _ => {}
    }
}
