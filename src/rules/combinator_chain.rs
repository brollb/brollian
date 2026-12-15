//! A method chain past a few links is a pipeline with no names in it.
//!
//! ```ignore
//! self.stations.iter().filter(..).flat_map(..).flat_map(..).map(..).collect()
//! ```
//!
//! Each link is a stage, and the reader has to hold every one of them in mind at
//! once, because none of them has a name. Naming a stage — `let visible = …;` —
//! gives the intermediate result a word, and the word is usually the part the
//! author would rather say: "the visible states", not "the flat_map of stations".
//!
//! Every method-call link counts, not just iterator adapters: a `.trim()` in the
//! spine costs the reader the same as a `filter`, and no name list stays current
//! with a project's own methods. Formatting does not come into it — a chain one
//! stage per line is the same chain, and names carry what line breaks only
//! gesture at.
//!
//! Whether a chain is too long is a judgement, so this asks rather than tells, and
//! `max-chain` is where the asking starts: at the default of 4, a project's
//! everyday 3–4 link chains stay quiet and 5+ is a question.
//!
//! The counting is structural rather than textual, which is what keeps it honest:
//! a chain inside a closure argument is that closure's chain, counted on its own
//! and asked about where it starts; `?` and `.await` are stages the reader already
//! sees, and each one splits a chain in two; and field accesses are not links —
//! `engine.state.config.bindings` is one receiver, however deep it reaches.

use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::config::Config;

use super::{is_test_cfg, is_test_path, Finding, Level, Rule};

pub struct CombinatorChain;

impl Rule for CombinatorChain {
    fn id(&self) -> &'static str {
        "combinator-chain"
    }

    fn describe(&self) -> &'static str {
        "a method chain longer than `max-chain`: bind the stages that carry meaning to variables"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.combinator_chain;
        if cfg.skip_test_code() && is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            findings: Vec::new(),
            max_chain: cfg.max_chain(),
            skip_tests: cfg.skip_test_code(),
            in_test: 0,
            in_spine: false,
        };
        visitor.visit_file(file);
        // A macro body can be reached by more than one pass (see `walk_tokens`), so
        // the same chain can be found twice.
        let mut findings = visitor.findings;
        findings.sort_by_key(|f| (f.line, f.column));
        findings.dedup_by_key(|f| (f.line, f.column));
        findings
    }
}

struct Visitor {
    findings: Vec<Finding>,
    max_chain: usize,
    skip_tests: bool,
    in_test: usize,
    /// Set while descending through a receiver that is itself a method call: every
    /// call below is a link of the chain already being measured, not a chain of
    /// its own.
    in_spine: bool,
}

impl Visitor {
    fn in_tests(&self) -> bool {
        self.skip_tests && self.in_test > 0
    }

    /// Recover the ordinary code inside a macro invocation, as `ignored-errors`
    /// does: the whole body is tried as statements first, then each brace-delimited
    /// group in turn, for a macro with its own grammar. Findings de-duplicate by
    /// position, so seeing the same chain twice is harmless.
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

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        if !self.in_spine && !self.in_tests() {
            let links = spine_links(node);
            if links > self.max_chain {
                let span = node.span();
                self.findings.push(Finding {
                    rule: "combinator-chain",
                    line: span.start().line,
                    column: span.start().column + 1,
                    message: format!(
                        "a chain of {links} calls is {links} unnamed stages in one expression: \
                         bind the stages that carry meaning to variables"
                    ),
                    others: Vec::new(),
                });
            }
        }
        // The spine continues only through a method-call receiver. An argument —
        // a closure, a nested call — holds chains of its own, and they start fresh.
        let saved = self.in_spine;
        self.in_spine = matches!(strip_parens(&node.receiver), syn::Expr::MethodCall(_));
        visit::visit_expr(self, &node.receiver);
        self.in_spine = false;
        for arg in &node.args {
            visit::visit_expr(self, arg);
        }
        self.in_spine = saved;
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if !self.in_tests() {
            self.walk_tokens(&node.tokens);
        }
        visit::visit_macro(self, node);
    }
}

/// How many method calls the spine of this one holds, receiver to receiver.
fn spine_links(call: &syn::ExprMethodCall) -> usize {
    let mut links = 1;
    let mut receiver: &syn::Expr = &call.receiver;
    while let syn::Expr::MethodCall(inner) = strip_parens(receiver) {
        links += 1;
        receiver = &inner.receiver;
    }
    links
}

fn strip_parens(expr: &syn::Expr) -> &syn::Expr {
    match expr {
        syn::Expr::Paren(inner) => strip_parens(&inner.expr),
        other => other,
    }
}
