//! A `_` arm over an enum answers for variants that do not exist yet.
//!
//! `match` on an enum is the one place the compiler will tell you about a variant you
//! forgot — until a wildcard arm takes that away. From then on a new variant falls into
//! the default silently: `assigned_worker()` returns `None` for a state that does have a
//! worker, and no test fails, because the test for the new variant has not been written.
//!
//! The rule cannot settle whether a given wildcard is deliberate, so it asks. What it
//! can settle is the two cases where asking would be wrong, and both are read off the
//! other arms and the wildcard's own body:
//!
//! - the arm already **raises** — `panic!`, `unreachable!`, `Err(..)` — which is exactly
//!   what a catch-all should do, so there is nothing to ask about
//! - fewer than two arms name a variant, so the scrutinee is an integer or a string, or
//!   the `match` is an `if let` in disguise and never claimed to cover anything
//!
//! One limit is worth stating: an arm naming a qualified constant (`limits::MIN`) parses
//! exactly as one naming a variant (`Status::Idle`), so a `match` over two such constants
//! is reported. A bare constant is not, because it parses as a binding instead.

use std::path::Path;

use syn::visit::{self, Visit};

use crate::config::{Config, SilentWildcardConfig};

use super::{is_test_cfg, Finding, Level, Rule};

pub struct SilentWildcard;

impl Rule for SilentWildcard {
    fn id(&self) -> &'static str {
        "silent-wildcard"
    }

    fn describe(&self) -> &'static str {
        "a `_` arm over an enum silently absorbs variants added later; raise instead"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.silent_wildcard;
        if cfg.skip_test_code() && super::is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            findings: Vec::new(),
            config: cfg,
            in_test: 0,
        };
        visitor.visit_file(file);
        visitor.findings.sort_by_key(|f| (f.line, f.column));
        visitor.findings
    }
}

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg SilentWildcardConfig,
    in_test: usize,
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

    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        visit::visit_expr_match(self, node);
        if self.in_test > 0 && self.config.skip_test_code() {
            return;
        }
        let Some(wildcard) = node.arms.iter().find(|arm| is_catch_all(&arm.pat)) else {
            return;
        };
        if is_raising(&wildcard.body, self.config) {
            return;
        }
        // The other arms are the only evidence of what is being matched: `syn` resolves
        // no types, and for this question it does not need to. A `match` on integers or
        // strings names no variants and so never reaches the threshold.
        let variants = node
            .arms
            .iter()
            .filter(|arm| !is_catch_all(&arm.pat) && names_a_variant(&arm.pat))
            .count();
        // One named arm is `if let` spelled as a `match`: nothing about it claims to
        // cover the variants, so its default is the point rather than an oversight.
        if variants < self.config.min_named_arms() {
            return;
        }
        let span = wildcard.pat_span();
        self.findings.push(Finding {
            rule: "silent-wildcard",
            line: span.start().line,
            column: span.start().column + 1,
            message: format!(
                "this arm absorbs every variant the other {variants} do not name, so a \
                 variant added later gets this answer silently: match the variants you \
                 mean, or raise here"
            ),
            others: Vec::new(),
        });
    }
}

/// An arm matching everything: `_`, or a bare binding like `other =>`.
fn is_catch_all(pat: &syn::Pat) -> bool {
    match pat {
        syn::Pat::Wild(_) => true,
        // `Some(x)` binds too, but only `x` on its own matches every value. A unit
        // variant in scope (`Pending =>`) looks the same, and starts with a capital.
        syn::Pat::Ident(ident) => {
            ident.subpat.is_none()
                && !ident
                    .ident
                    .to_string()
                    .starts_with(|c: char| c.is_uppercase())
        }
        _ => false,
    }
}

/// Whether an arm names an enum variant, which is the only thing a later version can add
/// more of.
fn names_a_variant(pat: &syn::Pat) -> bool {
    match pat {
        // A tuple-struct or struct pattern can only be a variant or a struct, never a
        // constant, so its spelling does not matter.
        syn::Pat::TupleStruct(_) | syn::Pat::Struct(_) => true,
        // A bare constant arrives as `Pat::Ident` and so is not counted. A qualified one
        // (`limits::MIN`) is a `Pat::Path` exactly like `Status::Idle`, and no amount of
        // syntax separates them -- which is what this rule being a question is for.
        syn::Pat::Path(_) => true,
        syn::Pat::Reference(inner) => names_a_variant(&inner.pat),
        syn::Pat::Paren(inner) => names_a_variant(&inner.pat),
        syn::Pat::Or(or) => or.cases.iter().any(names_a_variant),
        _ => false,
    }
}

/// Whether the arm refuses rather than answers. A block is judged by its last statement,
/// which is where a `match` arm's value comes from.
fn is_raising(expr: &syn::Expr, config: &SilentWildcardConfig) -> bool {
    match expr {
        syn::Expr::Macro(mac) => mac
            .mac
            .path
            .segments
            .last()
            .is_some_and(|s| config.is_raising_macro(&s.ident.to_string())),
        syn::Expr::Return(ret) => ret.expr.as_deref().is_some_and(|e| is_raising(e, config)),
        syn::Expr::Try(inner) => is_raising(&inner.expr, config),
        syn::Expr::Call(call) => match &*call.func {
            syn::Expr::Path(path) => path
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == "Err" || s.ident == "Failed"),
            _ => false,
        },
        syn::Expr::Block(block) => block
            .block
            .stmts
            .last()
            .is_some_and(|stmt| stmt_is_raising(stmt, config)),
        _ => false,
    }
}

fn stmt_is_raising(stmt: &syn::Stmt, config: &SilentWildcardConfig) -> bool {
    match stmt {
        syn::Stmt::Expr(expr, _) => is_raising(expr, config),
        syn::Stmt::Macro(mac) => mac
            .mac
            .path
            .segments
            .last()
            .is_some_and(|s| config.is_raising_macro(&s.ident.to_string())),
        _ => false,
    }
}

/// The span of an arm's pattern, which is what the reader needs to find it.
trait PatSpan {
    fn pat_span(&self) -> proc_macro2::Span;
}

impl PatSpan for syn::Arm {
    fn pat_span(&self) -> proc_macro2::Span {
        use syn::spanned::Spanned as _;
        self.pat.span()
    }
}
