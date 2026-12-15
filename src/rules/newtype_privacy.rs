//! A newtype's inner field stays private.
//!
//! The point of `struct WorkerId(Uuid)` is that the compiler refuses to mix it with any
//! other `Uuid`. A public field hands the inner value back at every call site, so the
//! wrapper becomes a formality: `id.0` is a `Uuid` again, and nothing stops it being
//! passed where some other id belongs. Expose `into_inner`/`as_inner` when callers
//! genuinely need the value.
//!
//! Two shapes are exempt because a public field is the idiom rather than an oversight,
//! and both are visible in the file:
//!
//! - a type the test module builds by hand, under `#[cfg(test)]`
//! - a type a framework destructures, which is what implementing an extractor trait
//!   (`FromRequestParts`) says

use std::collections::BTreeSet;

use syn::visit::{self, Visit};

use crate::config::NewtypePrivacyConfig;

use super::{is_test_cfg, Finding, Rule};

pub struct NewtypePrivacy;

impl Rule for NewtypePrivacy {
    fn id(&self) -> &'static str {
        "newtype-privacy"
    }

    fn describe(&self) -> &'static str {
        "a newtype's inner field stays private; expose `into_inner`/`as_inner` instead"
    }

    fn check(
        &self,
        file: &syn::File,
        path: &std::path::Path,
        config: &crate::config::Config,
    ) -> Vec<Finding> {
        let cfg = &config.newtype_privacy;
        // A whole file of test code carries no `#[cfg(test)]` to read, so the path is
        // what says so: `testing.rs`, `tests/`, a `_test.rs` sibling.
        if cfg.skip_test_code() && super::is_test_path(path) {
            return Vec::new();
        }
        // The impl may come after the struct, so the extracted types are collected first.
        let mut extracted = Extracted {
            types: BTreeSet::new(),
            config: cfg,
        };
        extracted.visit_file(file);

        let mut visitor = Visitor {
            findings: Vec::new(),
            config: cfg,
            extracted: extracted.types,
            in_test: 0,
        };
        visitor.visit_file(file);
        visitor.findings.sort_by_key(|f| (f.line, f.column));
        visitor.findings
    }
}

/// Types that implement a trait meaning "a framework takes this apart".
struct Extracted<'cfg> {
    types: BTreeSet<String>,
    config: &'cfg NewtypePrivacyConfig,
}

impl<'ast> Visit<'ast> for Extracted<'_> {
    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        if let Some((_, path, _)) = &node.trait_ {
            let implements_extractor = path
                .segments
                .last()
                .is_some_and(|seg| self.config.is_extractor_trait(&seg.ident.to_string()));
            if implements_extractor {
                if let Some(name) = type_name(&node.self_ty) {
                    self.types.insert(name);
                }
            }
        }
        visit::visit_item_impl(self, node);
    }
}

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg NewtypePrivacyConfig,
    extracted: BTreeSet<String>,
    /// Depth of enclosing `#[cfg(test)]` modules.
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

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        if self.in_test > 0 && self.config.skip_test_code() {
            visit::visit_item_struct(self, node);
            return;
        }
        let name = node.ident.to_string();
        if self.config.is_exempt(&name) || self.extracted.contains(&name) {
            visit::visit_item_struct(self, node);
            return;
        }
        // A newtype is one unnamed field. Two is a pair, and a named field is a record.
        let syn::Fields::Unnamed(fields) = &node.fields else {
            visit::visit_item_struct(self, node);
            return;
        };
        let [field] = fields.unnamed.iter().collect::<Vec<_>>()[..] else {
            visit::visit_item_struct(self, node);
            return;
        };
        if matches!(field.vis, syn::Visibility::Public(_)) {
            let span = node.ident.span();
            self.findings.push(Finding {
                rule: "newtype-privacy",
                line: span.start().line,
                column: span.start().column + 1,
                message: format!(
                    "`{name}`'s inner field is public, so `.0` hands the wrapped value \
                     back and the newtype stops separating it from any other: make the \
                     field private and add `into_inner`/`as_inner` if callers need it"
                ),
                others: Vec::new(),
            });
        }
        visit::visit_item_struct(self, node);
    }
}

fn type_name(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(path) = ty else {
        return None;
    };
    path.path.segments.last().map(|s| s.ident.to_string())
}
