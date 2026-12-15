//! A constructor plus chained by-value `self -> Self` setters on the same type: half a
//! builder. Either commit to a real `FooBuilder` with a terminal `build()`, or take the
//! arguments in the constructor.
//!
//! The half-measure costs what both whole answers give you. A real builder can require
//! what must be set and validate once at `build()`; a plain constructor makes the
//! required arguments the signature. A type that is constructed and then reconfigured
//! can be observed in a state the constructor never promised, and nothing says which
//! setters were meant to be called.
//!
//! Detected on the shape rather than the `with_` prefix, so a chained `enable_x(mut self)
//! -> Self` is the same finding, as is `with_x(self, x) -> Self { Self { x, ..self } }`.
//! Types whose name ends in a configured builder suffix are real builders and are left
//! alone. With `skip-test-code`, setters in test code are too.

use std::collections::BTreeMap;

use syn::visit::{self, Visit};

use crate::config::PseudoBuilderConfig;

use super::{is_test_cfg, is_test_path, Anchor, Finding, Rule};

pub struct PseudoBuilder;

impl Rule for PseudoBuilder {
    fn id(&self) -> &'static str {
        "pseudo-builder"
    }

    fn describe(&self) -> &'static str {
        "a constructor plus chained by-value `self -> Self` setters: commit to a builder or take the arguments"
    }

    fn check(
        &self,
        file: &syn::File,
        path: &std::path::Path,
        config: &crate::config::Config,
    ) -> Vec<Finding> {
        let cfg = &config.pseudo_builder;
        if cfg.skip_test_code() && is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            types: BTreeMap::new(),
            config: cfg,
            in_test: 0,
        };
        visitor.visit_file(file);

        let mut findings: Vec<Finding> = visitor
            .types
            .into_iter()
            .filter(|(_, seen)| seen.has_constructor && !seen.setters.is_empty())
            .map(|(name, seen)| {
                // One finding per type: the setters are one design decision, not N. Each
                // setter is a place it can be reported, so a new one is seen under --diff.
                let others = match seen.setters.len() {
                    1 => String::new(),
                    2 => " (and 1 other)".to_string(),
                    n => format!(" (and {} others)", n - 1),
                };
                let mut anchors = seen
                    .setters
                    .into_iter()
                    .map(|(line, column, setter)| Anchor {
                        line,
                        column,
                        message: format!(
                            "`{name}::{setter}` consumes `self` and returns `Self`{others}, \
                             alongside a constructor: commit to a dedicated `{name}Builder` \
                             with a terminal `build()`, or take the argument in the constructor"
                        ),
                    });
                let first = anchors.next().expect("filtered to types with a setter");
                Finding::grouped("pseudo-builder", first, anchors.collect())
            })
            .collect();
        findings.sort_by_key(|f| (f.line, f.column));
        findings
    }
}

#[derive(Default)]
struct Seen {
    has_constructor: bool,
    /// (line, column, method name) for each chained setter.
    setters: Vec<(usize, usize, String)>,
}

struct Visitor<'cfg> {
    types: BTreeMap<String, Seen>,
    config: &'cfg PseudoBuilderConfig,
    /// Depth of `#[cfg(test)]` modules and impl blocks around the current item.
    in_test: usize,
}

impl Visitor<'_> {
    fn skips_tests_at(&self, attrs: &[syn::Attribute]) -> bool {
        self.config.skip_test_code() && (self.in_test > 0 || attrs.iter().any(is_test_cfg))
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

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        // A trait impl cannot choose its signatures, so it cannot be this.
        if node.trait_.is_some() {
            visit::visit_item_impl(self, node);
            return;
        }
        let Some(name) = type_name(&node.self_ty) else {
            visit::visit_item_impl(self, node);
            return;
        };
        if self.config.is_exempt(&name) {
            visit::visit_item_impl(self, node);
            return;
        }

        // A setter gated on its impl block or on itself is test code, as one in a test
        // module is; the constructor still counts wherever it is.
        let impl_in_tests = self.skips_tests_at(&node.attrs);
        let skipped: Vec<bool> = node
            .items
            .iter()
            .map(|item| match item {
                syn::ImplItem::Fn(method) => impl_in_tests || self.skips_tests_at(&method.attrs),
                _ => false,
            })
            .collect();
        // Impl blocks for one type may be split across the file, so accumulate.
        let seen = self.types.entry(name).or_default();
        for (item, in_tests) in node.items.iter().zip(skipped) {
            let syn::ImplItem::Fn(method) = item else {
                continue;
            };
            let method_name = method.sig.ident.to_string();
            if self.config.is_constructor(&method_name) && takes_no_self(&method.sig) {
                seen.has_constructor = true;
            } else if !in_tests && is_chained_setter(&method.sig) {
                let span = method.sig.ident.span();
                seen.setters
                    .push((span.start().line, span.start().column + 1, method_name));
            }
        }
        visit::visit_item_impl(self, node);
    }
}

fn type_name(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(path) = ty else {
        return None;
    };
    path.path.segments.last().map(|s| s.ident.to_string())
}

/// An associated function: no receiver, so it is a constructor rather than a method.
fn takes_no_self(sig: &syn::Signature) -> bool {
    !sig.inputs
        .iter()
        .any(|arg| matches!(arg, syn::FnArg::Receiver(_)))
}

/// `fn name(self, x) -> Self` or `fn name(mut self, ..) -> Self` — consumes the value and
/// hands it back, which is what makes it chainable. `&mut self` is an ordinary setter and
/// not this pattern. A plain `self` with no argument is the shape of a consuming transform
/// (`normalized(self) -> Self`): with nothing passed in, there is nothing being set.
fn is_chained_setter(sig: &syn::Signature) -> bool {
    let Some(syn::FnArg::Receiver(receiver)) = sig.inputs.first() else {
        return false;
    };
    let sets_something = receiver.mutability.is_some() || sig.inputs.len() > 1;
    receiver.reference.is_none() && sets_something && returns_self(&sig.output)
}

fn returns_self(output: &syn::ReturnType) -> bool {
    let syn::ReturnType::Type(_, ty) = output else {
        return false;
    };
    type_name(ty).is_some_and(|name| name == "Self")
}
