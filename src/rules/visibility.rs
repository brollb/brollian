//! Every `pub` is a decision; this lists them so it is made rather than defaulted to.
//!
//! Visibility is the one property of an item that cannot be checked by reading the item.
//! `pub fn drain` is correct if callers outside the crate drain, and wrong if they do
//! not, and nothing in the declaration says which. So this rule proves nothing — it
//! reports the declarations whose visibility the author chose, and asks for each one
//! whether a narrower answer would do. That is why it is [`Level::Confirm`] and never
//! fails a run.
//!
//! What it leaves out is everything where `pub` was not a choice: an item in a trait or
//! in a trait impl takes its visibility from the trait, and `pub(crate)` / `pub(super)`
//! is already a narrowing rather than a default. `pub use` is likewise how a crate
//! narrows what a module exposes, so re-exports are off unless asked for.
//!
//! Scoped to a diff — the changed files, not a whole tree — this is the list of API
//! surface a change adds.

use std::path::Path;

use syn::spanned::Spanned as _;
use syn::visit::{self, Visit};

use crate::config::{Config, VisibilityConfig, VisibilityKind};

use super::{is_test_cfg, Finding, Level, Rule};

pub struct Visibility;

impl Rule for Visibility {
    fn id(&self) -> &'static str {
        "visibility"
    }

    fn describe(&self) -> &'static str {
        "confirm each `pub` is needed, and could not be `pub(crate)` or narrower"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.visibility;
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
    config: &'cfg VisibilityConfig,
    /// Depth of enclosing `#[cfg(test)]` modules.
    in_test: usize,
}

impl Visitor<'_> {
    /// Record `what` if its visibility was chosen and this kind is being listed.
    ///
    /// `at` is the span to point at and `name` the bare identifier an `allow-types`
    /// entry would match; they differ for a tuple field, which has no ident to point at.
    fn report(
        &mut self,
        kind: VisibilityKind,
        vis: &syn::Visibility,
        at: proc_macro2::Span,
        name: &str,
        what: &str,
    ) {
        if self.in_test > 0 && self.config.skip_test_code() {
            return;
        }
        if !matches!(vis, syn::Visibility::Public(_)) {
            return;
        }
        if !self.config.lists(kind) || self.config.is_exempt(name) {
            return;
        }
        let span = at;
        self.findings.push(Finding {
            rule: "visibility",
            line: span.start().line,
            column: span.start().column + 1,
            message: format!(
                "{what} is `pub`: confirm it is called from outside this crate, and make \
                 it `pub(crate)` or `pub(super)` if it is not"
            ),
            others: Vec::new(),
        });
    }

    /// Every field of a record or a tuple of two or more. A lone unnamed field is a
    /// newtype, which `newtype-privacy` answers outright rather than asking about.
    fn report_fields(&mut self, owner: &syn::Ident, fields: &syn::Fields) {
        let single_tuple_field = matches!(fields, syn::Fields::Unnamed(f) if f.unnamed.len() == 1);
        if single_tuple_field {
            return;
        }
        for (index, field) in fields.iter().enumerate() {
            let (name, label, at) = match &field.ident {
                Some(ident) => (
                    ident.to_string(),
                    format!("`{owner}::{ident}`"),
                    ident.span(),
                ),
                // A tuple field has no ident, so it is pointed at by its own declaration
                // rather than the struct's name — on one line per field, those differ.
                None => (
                    format!("{owner}.{index}"),
                    format!("`{owner}.{index}`"),
                    field.ty.span(),
                ),
            };
            self.report(VisibilityKind::Field, &field.vis, at, &name, &label);
        }
    }
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        let is_test = node.attrs.iter().any(is_test_cfg);
        if is_test {
            self.in_test += 1;
        }
        let label = format!("module `{}`", node.ident);
        self.report(
            VisibilityKind::Mod,
            &node.vis,
            node.ident.span(),
            &node.ident.to_string(),
            &label,
        );
        visit::visit_item_mod(self, node);
        if is_test {
            self.in_test -= 1;
        }
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        let label = format!("`{}`", node.ident);
        self.report(
            VisibilityKind::Type,
            &node.vis,
            node.ident.span(),
            &node.ident.to_string(),
            &label,
        );
        self.report_fields(&node.ident, &node.fields);
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        // A variant's fields are as public as the enum, with no `pub` to choose, so only
        // the enum itself is a decision.
        let label = format!("`{}`", node.ident);
        self.report(
            VisibilityKind::Type,
            &node.vis,
            node.ident.span(),
            &node.ident.to_string(),
            &label,
        );
        visit::visit_item_enum(self, node);
    }

    fn visit_item_union(&mut self, node: &'ast syn::ItemUnion) {
        let label = format!("`{}`", node.ident);
        self.report(
            VisibilityKind::Type,
            &node.vis,
            node.ident.span(),
            &node.ident.to_string(),
            &label,
        );
        visit::visit_item_union(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        let label = format!("type alias `{}`", node.ident);
        self.report(
            VisibilityKind::Type,
            &node.vis,
            node.ident.span(),
            &node.ident.to_string(),
            &label,
        );
        visit::visit_item_type(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        let label = format!("trait `{}`", node.ident);
        self.report(
            VisibilityKind::Trait,
            &node.vis,
            node.ident.span(),
            &node.ident.to_string(),
            &label,
        );
        // A trait's items have no visibility of their own, so there is nothing below to
        // ask about.
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        let label = format!("`{}`", node.sig.ident);
        self.report(
            VisibilityKind::Fn,
            &node.vis,
            node.sig.ident.span(),
            &node.sig.ident.to_string(),
            &label,
        );
        visit::visit_item_fn(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        let label = format!("`{}`", node.ident);
        self.report(
            VisibilityKind::Const,
            &node.vis,
            node.ident.span(),
            &node.ident.to_string(),
            &label,
        );
        visit::visit_item_const(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        let label = format!("`{}`", node.ident);
        self.report(
            VisibilityKind::Const,
            &node.vis,
            node.ident.span(),
            &node.ident.to_string(),
            &label,
        );
        visit::visit_item_static(self, node);
    }

    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        if !matches!(node.vis, syn::Visibility::Public(_))
            || !self.config.lists(VisibilityKind::Use)
        {
            return;
        }
        if self.in_test > 0 && self.config.skip_test_code() {
            return;
        }
        // A `use` tree has no single ident, so the report is anchored at the `pub`.
        let span = node.vis.span();
        self.findings.push(Finding {
            rule: "visibility",
            line: span.start().line,
            column: span.start().column + 1,
            message: "this re-export is `pub`: confirm the crate means to expose it, and \
                      make it `pub(crate)` or drop the `pub` if not"
                .to_string(),
            others: Vec::new(),
        });
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        // A trait impl cannot choose its visibility — the trait already did.
        if node.trait_.is_some() {
            return;
        }
        visit::visit_item_impl(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        let label = format!("`{}`", node.sig.ident);
        self.report(
            VisibilityKind::Fn,
            &node.vis,
            node.sig.ident.span(),
            &node.sig.ident.to_string(),
            &label,
        );
        visit::visit_impl_item_fn(self, node);
    }
}
