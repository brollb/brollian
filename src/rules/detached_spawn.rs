//! A spawn returns the only leash on the work it starts, and dropping it at birth
//! means nobody waits: a `Child` lingers as a zombie in a parent that outlives it,
//! a task runs with nothing that ever observes its panic or its stall.
//! Fire-and-forget is sometimes the right call — a reaper thread, a daemon — so
//! this asks rather than tells. Its job is to make the detachment a decision
//! instead of a default.
//!
//! Three shapes count:
//! - a statement whose whole expression is the spawn: `tokio::spawn(fut);`
//! - a visible discard: `let _ = tokio::spawn(fut);` — saying "I know" does not
//!   watch anything, and it has to stay a finding, because `let _ = ….inspect_err(..)`
//!   is `ignored-errors`' own remedy and following that advice must not silence a
//!   still-detached spawn;
//! - the corpus's shape, `if let Err(e) = …spawn() { .. }`: the failure is handled
//!   and the success is dropped — the `Ok` arm is where the handle lives, and an
//!   `if let Err` cannot reach it.
//!
//! What counts as a spawn is deliberately narrow, because the syntax cannot read
//! return types. Free functions named `spawn` (plus whatever `spawn-functions`
//! adds) cover `tokio::spawn`, `thread::spawn`, and the plain spelling. Method
//! calls named `spawn` count only when rooted in `Command::new(..)` or
//! `Builder::new(..)` — the std/tokio process and thread builders, whose handle
//! is unambiguously the only leash. A `JoinSet`'s or `TaskTracker`'s `spawn` keeps
//! the task itself, so dropping its return is the design; calloop's
//! `handle.spawn(..)` returns nothing to drop; and a `fn spawn(..)` is a
//! definition, not a call.
//!
//! The check sees through the wrappers that keep the handle inside the value —
//! `inspect`, `inspect_err`, `map`, `map_err`, `ok`, `expect`, `unwrap` — so the
//! remedy for a log-only branch still leaves the question standing. `.await` and
//! `.detach()` end the walk: awaited means waited, detached means decided.

use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::config::{Config, DetachedSpawnConfig};

use super::{is_test_cfg, is_test_path, Finding, Level, Rule};

pub struct DetachedSpawn;

impl Rule for DetachedSpawn {
    fn id(&self) -> &'static str {
        "detached-spawn"
    }

    fn describe(&self) -> &'static str {
        "a spawn whose returned handle is dropped at birth: keep it and wait, or make \
         the fire-and-forget explicit"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.detached_spawn;
        if cfg.skip_test_code() && is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            findings: Vec::new(),
            config: cfg,
            skip_tests: cfg.skip_test_code(),
            in_test: 0,
        };
        visitor.visit_file(file);
        // A macro body can be reached by more than one pass (see `walk_tokens`), so
        // the same spawn can be found twice.
        let mut findings = visitor.findings;
        findings.sort_by_key(|f| (f.line, f.column));
        findings.dedup_by_key(|f| (f.line, f.column));
        findings
    }
}

/// Methods whose result still carries the spawn's handle, so dropping the wrapped
/// value still drops the handle. `ignored-errors`' remedy — `.inspect_err(..)` —
/// is in here on purpose.
const HANDLE_PRESERVING: [&str; 8] = [
    "inspect",
    "inspect_err",
    "map",
    "map_err",
    "ok",
    "err",
    "expect",
    "unwrap",
];

const DROPPED: &str = "the handle this spawn returns is dropped at birth: nothing waits \
                       on the child or watches the task — keep it and wait, or make the \
                       fire-and-forget explicit";

const ERR_ONLY: &str = "this handles the spawn's failure and drops its success: the Ok \
                        arm is the handle, and nothing ever waits on it — keep it and \
                        wait on it";

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg DetachedSpawnConfig,
    skip_tests: bool,
    in_test: usize,
}

impl Visitor<'_> {
    fn in_tests(&self) -> bool {
        self.skip_tests && self.in_test > 0
    }

    fn note(&mut self, expr: &syn::Expr, message: &str) {
        if self.in_tests() {
            return;
        }
        let span = expr.span();
        self.findings.push(Finding {
            rule: "detached-spawn",
            line: span.start().line,
            column: span.start().column + 1,
            message: message.to_string(),
            others: Vec::new(),
        });
    }

    /// Recover the ordinary code inside a macro invocation, as `ignored-errors`
    /// does: the whole body is tried as statements first, then each brace-delimited
    /// group in turn, for a macro with its own grammar. Findings de-duplicate by
    /// position, so seeing the same spawn twice is harmless.
    fn walk_tokens(&mut self, tokens: &proc_macro2::TokenStream) {
        use syn::parse::Parser as _;

        if let Ok(stmts) = syn::Block::parse_within.parse2(tokens.clone()) {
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
}

impl<'ast> Visit<'ast> for Visitor<'_> {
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

    /// A spawn that is the whole statement: the handle lands on the floor.
    fn visit_stmt(&mut self, node: &'ast syn::Stmt) {
        if let syn::Stmt::Expr(expr, Some(_)) = node {
            if spawn_at_root(expr, self.config) {
                self.note(expr, DROPPED);
            }
        }
        visit::visit_stmt(self, node);
    }

    /// `let _ = spawn(..)` — the discard is visible, but seeing the handle is not
    /// holding it.
    fn visit_local(&mut self, node: &'ast syn::Local) {
        if let Some(init) = node.init.as_ref() {
            if is_underscore(&node.pat) && spawn_at_root(&init.expr, self.config) {
                self.note(&init.expr, DROPPED);
            }
        }
        visit::visit_local(self, node);
    }

    /// `if let Err(e) = spawn(..)`: the failure is handled and the success — the
    /// handle — is dropped, because the `Ok` arm is unreachable.
    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        if let syn::Expr::Let(cond) = &*node.cond {
            if is_err_pattern(&cond.pat) && spawn_at_root(&cond.expr, self.config) {
                self.note(&cond.expr, ERR_ONLY);
            }
        }
        visit::visit_expr_if(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if !self.in_tests() {
            self.walk_tokens(&node.tokens);
        }
        visit::visit_macro(self, node);
    }
}

/// Whether a spawn call sits at the root of this expression, seen through the
/// wrappers that keep the handle inside the value. `.await` and anything else
/// that is not a call ends the walk: waited or decided.
fn spawn_at_root(expr: &syn::Expr, config: &DetachedSpawnConfig) -> bool {
    let mut expr = expr;
    loop {
        match strip_parens(expr) {
            syn::Expr::Call(call) => {
                let syn::Expr::Path(func) = &*call.func else {
                    return false;
                };
                return func
                    .path
                    .segments
                    .last()
                    .is_some_and(|segment| config.is_spawn_function(&segment.ident));
            }
            syn::Expr::MethodCall(method) => {
                let name = method.method.to_string();
                if HANDLE_PRESERVING.contains(&name.as_str()) {
                    expr = &method.receiver;
                    continue;
                }
                return name == "spawn" && rooted_in_command_or_builder(&method.receiver);
            }
            _ => return false,
        }
    }
}

/// `Command::new(..)` or `Builder::new(..)` at the bottom of a receiver spine —
/// the std and tokio shapes whose handle is the only leash.
fn rooted_in_command_or_builder(mut expr: &syn::Expr) -> bool {
    loop {
        match strip_parens(expr) {
            syn::Expr::MethodCall(method) => expr = &method.receiver,
            syn::Expr::Call(call) => {
                let syn::Expr::Path(func) = &*call.func else {
                    return false;
                };
                let segments = &func.path.segments;
                if segments.len() < 2 {
                    return false;
                }
                let rooted = &segments[segments.len() - 2].ident;
                return segments.last().is_some_and(|s| s.ident == "new")
                    && (rooted == "Command" || rooted == "Builder");
            }
            _ => return false,
        }
    }
}

fn strip_parens(expr: &syn::Expr) -> &syn::Expr {
    match expr {
        syn::Expr::Paren(inner) => strip_parens(&inner.expr),
        other => other,
    }
}

/// `Err(e)` — including the `Result::Err(e)` spelling and references around it.
fn is_err_pattern(pat: &syn::Pat) -> bool {
    let pat = match pat {
        syn::Pat::Paren(inner) => &inner.pat,
        syn::Pat::Reference(inner) => &inner.pat,
        other => other,
    };
    matches!(pat, syn::Pat::TupleStruct(tuple) if last_segment(&tuple.path) == "Err")
}

fn last_segment(path: &syn::Path) -> String {
    path.segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default()
}

fn is_underscore(pat: &syn::Pat) -> bool {
    match pat {
        syn::Pat::Wild(_) => true,
        syn::Pat::Ident(ident) => ident.subpat.is_none() && ident.ident == "_",
        _ => false,
    }
}
