//! A loop that fills two collections in one pass is a partition.
//!
//! `prefer-iterators` asks about a loop building *one* list and deliberately stops at
//! two — "building a second list ... is a fold, and no combinator chain says it". That
//! is where this rule starts: two is the case that does have a spelling.
//!
//! ```ignore
//! for (key, action) in plan {
//!     match action {
//!         Evict => displaced.push(key),
//!         Demote(source) => match start_demotion(..) {
//!             Ok(demotion) => demotions.push(demotion),
//!             Err(failed) => displaced.extend(failed.evicted()),
//!         },
//!     }
//! }
//! ```
//!
//! Which spelling replaces it depends on the two collections' element types, and this
//! linter resolves no types, so the message names the shape and leaves the choice: std's
//! `partition` when both hold the same type and the split is a predicate, `partition_map`
//! (itertools) when they differ, `fold` when neither fits.
//!
//! Unlike `prefer-iterators` the body is *not* required to be a pure accumulation. A
//! `map` closure that does work alongside its mapping is a smell; a partition closure
//! doing work is ordinary, so a loop that also logs or removes an entry still counts.
//! What disqualifies it is what a closure could not do at all: leaving the function,
//! propagating with `?`, awaiting, or crossing loop nesting with a labelled jump.
//!
//! Exactly two collections. One is `prefer-iterators`, and three or more is a `fold`,
//! which neither `partition` nor `partition_map` spells.

use std::collections::BTreeSet;
use std::collections::HashSet;
use std::path::Path;

use syn::visit::{self, Visit};

use crate::config::{Config, PreferPartitionConfig};

use super::{is_test_cfg, Finding, Level, Rule};

pub struct PreferPartition;

impl Rule for PreferPartition {
    fn id(&self) -> &'static str {
        "prefer-partition"
    }

    fn describe(&self) -> &'static str {
        "a loop filling two collections is a partition; say so with a combinator"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.prefer_partition;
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
    config: &'cfg PreferPartitionConfig,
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

    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        visit::visit_expr_for_loop(self, node);
        if self.in_test > 0 && self.config.skip_test_code() {
            return;
        }
        // The loop variable is in scope inside the body; a collection built there is
        // scratch, not an accumulator the loop is filling.
        let mut scan = BodyScan {
            config: self.config,
            targets: BTreeSet::new(),
            declared: collect_pat_idents(&node.pat).into_iter().collect(),
            disqualified: false,
        };
        scan.visit_block(&node.body);
        if scan.disqualified || scan.targets.len() != 2 {
            return;
        }
        let mut names = scan.targets.into_iter();
        let (first, second) = (
            names.next().unwrap_or_default(),
            names.next().unwrap_or_default(),
        );
        let span = node.for_token.span;
        self.findings.push(Finding {
            rule: "prefer-partition",
            line: span.start().line,
            column: span.start().column + 1,
            message: format!(
                "this loop fills `{first}` and `{second}` in one pass, which is a \
                 partition: `partition` says it when both hold the same type and the \
                 split is a predicate, `partition_map` (itertools) when they differ, and \
                 `fold` when neither fits"
            ),
            others: Vec::new(),
        });
    }
}

/// One pass over a loop body: which collections it adds to, and whether anything in it
/// could not move into a closure.
struct BodyScan<'cfg> {
    config: &'cfg PreferPartitionConfig,
    targets: BTreeSet<String>,
    /// Names bound inside the loop — the loop variable, and any `let` in the body.
    declared: HashSet<String>,
    disqualified: bool,
}

impl<'ast> Visit<'ast> for BodyScan<'_> {
    fn visit_local(&mut self, node: &'ast syn::Local) {
        self.declared.extend(collect_pat_idents(&node.pat));
        visit::visit_local(self, node);
    }

    // A nested loop has its own accumulation to answer for; counting its pushes here
    // would attribute them to this loop.
    fn visit_expr_for_loop(&mut self, _: &'ast syn::ExprForLoop) {}
    fn visit_expr_while(&mut self, _: &'ast syn::ExprWhile) {}
    fn visit_expr_loop(&mut self, _: &'ast syn::ExprLoop) {}

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if self.config.is_collection_method(&node.method.to_string()) {
            if let Some(name) = single_ident(&node.receiver) {
                if !self.declared.contains(&name) {
                    self.targets.insert(name);
                }
            }
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_return(&mut self, _: &'ast syn::ExprReturn) {
        self.disqualified = true;
    }

    fn visit_expr_try(&mut self, _: &'ast syn::ExprTry) {
        self.disqualified = true;
    }

    fn visit_expr_await(&mut self, _: &'ast syn::ExprAwait) {
        self.disqualified = true;
    }

    fn visit_expr_break(&mut self, node: &'ast syn::ExprBreak) {
        // A labelled jump crosses loop nesting, which no closure can do. A plain
        // `break` is a `take_while`, and the partition still holds.
        if node.label.is_some() {
            self.disqualified = true;
        }
        visit::visit_expr_break(self, node);
    }

    fn visit_expr_continue(&mut self, node: &'ast syn::ExprContinue) {
        if node.label.is_some() {
            self.disqualified = true;
        }
    }
}

/// The receiver as a plain name: `displaced` for `displaced.push(..)`, and nothing for
/// `self.inner.displaced.push(..)`, whose owner is not a local to be partitioned into.
fn single_ident(expr: &syn::Expr) -> Option<String> {
    match expr {
        syn::Expr::Path(path) => path.path.get_ident().map(ToString::to_string),
        syn::Expr::Reference(inner) => single_ident(&inner.expr),
        syn::Expr::Unary(unary) if matches!(unary.op, syn::UnOp::Deref(_)) => {
            single_ident(&unary.expr)
        }
        syn::Expr::Paren(inner) => single_ident(&inner.expr),
        _ => None,
    }
}

fn collect_pat_idents(pat: &syn::Pat) -> Vec<String> {
    let mut names = Vec::new();
    collect_into(pat, &mut names);
    names
}

fn collect_into(pat: &syn::Pat, names: &mut Vec<String>) {
    match pat {
        syn::Pat::Ident(ident) => {
            names.push(ident.ident.to_string());
            if let Some((_, sub)) = &ident.subpat {
                collect_into(sub, names);
            }
        }
        syn::Pat::Tuple(tuple) => tuple.elems.iter().for_each(|p| collect_into(p, names)),
        syn::Pat::TupleStruct(tuple) => tuple.elems.iter().for_each(|p| collect_into(p, names)),
        syn::Pat::Struct(structure) => structure
            .fields
            .iter()
            .for_each(|f| collect_into(&f.pat, names)),
        syn::Pat::Reference(inner) => collect_into(&inner.pat, names),
        syn::Pat::Type(inner) => collect_into(&inner.pat, names),
        syn::Pat::Or(or) => or.cases.iter().for_each(|p| collect_into(p, names)),
        syn::Pat::Slice(slice) => slice.elems.iter().for_each(|p| collect_into(p, names)),
        _ => {}
    }
}
