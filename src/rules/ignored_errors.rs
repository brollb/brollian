//! `if let Err(e) = x { <only logging> }` should be `let _ = x.inspect_err(..)`.
//!
//! Both forms discard the error. The `if let` reads like handling, so a reader has to
//! check the body to learn that nothing recovers; `let _ =` says so at the binding.
//!
//! Clippy has no lint for this, and its nearest neighbour is hostile to it:
//! `let_underscore_must_use` fires on the very `let _ = x.inspect_err(..)` this asks for,
//! because `inspect_err` hands the `Result` back.

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::config::IgnoredErrorsConfig;

use super::{Finding, Rule};

pub struct IgnoredErrors;

impl Rule for IgnoredErrors {
    fn id(&self) -> &'static str {
        "ignored-errors"
    }

    fn describe(&self) -> &'static str {
        "an error that is only logged should be discarded visibly: let _ = x.inspect_err(..)"
    }

    fn check(
        &self,
        file: &syn::File,
        _path: &std::path::Path,
        config: &crate::config::Config,
    ) -> Vec<Finding> {
        let mut visitor = Visitor {
            findings: Vec::new(),
            config: &config.ignored_errors,
        };
        visitor.visit_file(file);
        // A macro body can be reached by more than one pass (see `walk_tokens`), so the
        // same discard can be found twice.
        let mut findings = visitor.findings;
        findings.sort_by_key(|f| (f.line, f.column));
        findings.dedup_by_key(|f| (f.line, f.column));
        findings
    }
}

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg IgnoredErrorsConfig,
}

impl Visitor<'_> {
    /// Recover the ordinary code inside a macro invocation.
    ///
    /// The whole body is tried as statements first, which covers a macro whose body is
    /// just code. A macro with its own grammar — `tokio::select!`'s `pat = fut => expr`
    /// arms, `matches!`'s patterns — will not parse that way, so each brace-delimited
    /// group is then tried in turn, which reaches the arm bodies.
    ///
    /// Both passes can see the same code, so `check` de-duplicates by position.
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
    /// `syn` keeps a macro invocation as an opaque token stream, so anything written
    /// inside one is invisible to the visitor.
    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        self.walk_tokens(&node.tokens);
        visit::visit_macro(self, node);
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        // An `else` makes this a real two-way branch, not a discard.
        if node.else_branch.is_none()
            && is_err_binding(&node.cond)
            && reports_only(&node.then_branch, self.config)
        {
            let span = node.span();
            self.findings.push(Finding {
                rule: "ignored-errors",
                line: span.start().line,
                column: span.start().column + 1,
                message: "this only reports the error; discard it visibly with \
                          `let _ = ….inspect_err(|e| …)`"
                    .to_string(),
                others: Vec::new(),
            });
        }
        visit::visit_expr_if(self, node);
    }
}

/// `if let Err(..) = <expr>` — the scrutinee is a `Result` by construction, which is why
/// this rule needs no type information.
fn is_err_binding(cond: &syn::Expr) -> bool {
    let syn::Expr::Let(let_expr) = cond else {
        return false;
    };
    let pat = strip_refs(&let_expr.pat);
    let syn::Pat::TupleStruct(tuple) = pat else {
        return false;
    };
    tuple
        .path
        .segments
        .last()
        .is_some_and(|seg| seg.ident == "Err")
}

fn strip_refs(pat: &syn::Pat) -> &syn::Pat {
    match pat {
        syn::Pat::Reference(inner) => strip_refs(&inner.pat),
        other => other,
    }
}

/// Every statement in the block reports and nothing else happens.
///
/// Empty is not "log only": an empty arm is a deliberate silent drop, and rewriting it
/// would claim a log that is not there.
pub(crate) fn reports_only(block: &syn::Block, cfg: &IgnoredErrorsConfig) -> bool {
    !block.stmts.is_empty() && block.stmts.iter().all(|s| is_reporting_stmt(s, cfg))
}

pub(crate) fn is_reporting_stmt(stmt: &syn::Stmt, cfg: &IgnoredErrorsConfig) -> bool {
    match stmt {
        syn::Stmt::Macro(mac) => cfg.is_reporting_macro(&mac.mac.path),
        syn::Stmt::Expr(expr, _) => is_reporting_expr(expr, cfg),
        // A `let`, an item: the body is building something, not just reporting.
        _ => false,
    }
}

pub(crate) fn is_reporting_expr(expr: &syn::Expr, cfg: &IgnoredErrorsConfig) -> bool {
    match expr {
        syn::Expr::Macro(mac) => cfg.is_reporting_macro(&mac.mac.path),
        // Either the method itself is one the project reports through
        // (`self.metrics.record_failure(&error)`, named in `brollian.toml`), or the
        // receiver is — `counter!("…").increment(1)` is one emission, and the macro that
        // names it sits at the bottom of the chain.
        syn::Expr::MethodCall(call) => {
            cfg.is_reporting_method(&call.method) || is_reporting_expr(&call.receiver, cfg)
        }
        // A guard around the logs — `if e.kind() != NotFound { warn!(..) }`, or an
        // if/else that logs differently per case. The condition is a question, not an
        // effect, so only the branches have to be reporting.
        syn::Expr::If(inner) => {
            reports_only(&inner.then_branch, cfg)
                && match &inner.else_branch {
                    None => true,
                    Some((_, otherwise)) => is_reporting_expr(otherwise, cfg),
                }
        }
        syn::Expr::Block(block) => reports_only(&block.block, cfg),
        // `match` on the error to report differently per variant.
        syn::Expr::Match(m) => {
            !m.arms.is_empty() && m.arms.iter().all(|arm| is_reporting_expr(&arm.body, cfg))
        }
        _ => false,
    }
}
