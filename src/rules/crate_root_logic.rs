//! A crate root is doc comments and re-exports, not logic.
//!
//! `lib.rs` is the first thing a reader opens, and its job is to say what the crate
//! contains and where to find it. Logic living there has no name of its own to be found
//! under, and the map turns into the territory: a reader looking for the retry policy
//! opens the root and has to read past it to learn the crate's shape.
//!
//! `mod`, `use`, `pub use`, type aliases and constants are what a root is for, so none of
//! them count. Items inside a `#[cfg(test)]` module do not count either — tests in the
//! root are a separate question from logic in the root.
//!
//! A root that must hold an entry point is exempt, and the file says which: a
//! `#[proc_macro_derive]` or a `#[pymodule]` has nowhere else it can live.

use std::path::Path;

use syn::visit::{self, Visit};

use super::{is_test_cfg, Anchor, Finding, Rule};

pub struct CrateRootLogic;

impl Rule for CrateRootLogic {
    fn id(&self) -> &'static str {
        "crate-root-logic"
    }

    fn describe(&self) -> &'static str {
        "a crate root is doc comments and re-exports; move logic into named modules"
    }

    fn check(&self, file: &syn::File, path: &Path, config: &crate::config::Config) -> Vec<Finding> {
        let cfg = &config.crate_root_logic;
        let is_root = path
            .file_name()
            .is_some_and(|n| cfg.is_root(&n.to_string_lossy()));
        if !is_root {
            return Vec::new();
        }
        if cfg.allow_entry_points() && holds_entry_point(file) {
            return Vec::new();
        }

        let mut counter = Counter {
            items: Vec::new(),
            in_test: 0,
        };
        counter.visit_file(file);

        let max = cfg.max_items();
        if counter.items.len() <= max {
            return Vec::new();
        }
        // Report once, at the first item: the whole root is one decision to move. Every
        // item is a place it can be reported, so one a change adds is seen under --diff.
        let first_name = &counter.items[0].2;
        let message = format!(
            "this crate root defines {} items, starting with `{first_name}`: a root is doc \
             comments and re-exports, so move these into named modules (at most {max} \
             is allowed here)",
            counter.items.len()
        );
        let mut anchors = counter.items.iter().map(|(line, column, _)| Anchor {
            line: *line,
            column: *column,
            message: message.clone(),
        });
        let first = anchors.next().expect("more items than the maximum");
        vec![Finding::grouped(
            "crate-root-logic",
            first,
            anchors.collect(),
        )]
    }
}

struct Counter {
    /// (line, column, name) for each item that counts.
    items: Vec<(usize, usize, String)>,
    in_test: usize,
}

impl Counter {
    fn record(&mut self, ident: &syn::Ident) {
        if self.in_test > 0 {
            return;
        }
        let span = ident.span();
        self.items.push((
            span.start().line,
            span.start().column + 1,
            ident.to_string(),
        ));
    }
}

impl<'ast> Visit<'ast> for Counter {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        // `mod foo;` is the map. `mod foo { .. }` written out in the root is territory,
        // so its contents are counted — but a test module is neither.
        let is_test = node.attrs.iter().any(is_test_cfg);
        if is_test {
            self.in_test += 1;
        }
        visit::visit_item_mod(self, node);
        if is_test {
            self.in_test -= 1;
        }
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.record(&node.sig.ident);
        visit::visit_item_fn(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.record(&node.ident);
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.record(&node.ident);
        visit::visit_item_enum(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.record(&node.ident);
        visit::visit_item_trait(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        if self.in_test == 0 {
            // An impl has no ident of its own; it is named for what it is implemented on.
            if let syn::Type::Path(path) = &*node.self_ty {
                if let Some(seg) = path.path.segments.last() {
                    self.record(&seg.ident);
                }
            }
        }
        visit::visit_item_impl(self, node);
    }
}

/// A root that must hold a `#[proc_macro*]` or `#[pymodule]` entry point: the attribute
/// is only legal there, so the logic beside it has nowhere else to go.
fn holds_entry_point(file: &syn::File) -> bool {
    struct Finder(bool);
    impl<'ast> Visit<'ast> for Finder {
        fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
            let name = attr
                .path()
                .segments
                .last()
                .map(|s| s.ident.to_string())
                .unwrap_or_default();
            if name.starts_with("proc_macro") || name == "pymodule" {
                self.0 = true;
            }
        }
    }
    let mut finder = Finder(false);
    finder.visit_file(file);
    finder.0
}
