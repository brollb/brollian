//! A bare `bool` parameter makes the call site say nothing.
//!
//! `cmd_resize_column(true)` sends the reader to the definition to learn which way
//! `true` points — and in the corpus that dispatched it, the answer was already in
//! hand: the match arm is named `GrowColumn`, and the call throws the name away.
//! The fix names the choice where the call makes it: a two-variant enum parameter
//! (`Resize::{Grow, Shrink}`), or two methods.
//!
//! The setter idiom is the boundary, and bento calibrates it: `set_ssd(false)` and
//! `set_idle_hint(true)` name the thing, and the bool is its value — so a function
//! whose name starts with `set_` (plus whatever `setter-prefixes` adds) is not
//! asked about. `Option<bool>` is not a flag either: `Some(true)` says at the call
//! site what a bare `true` cannot.
//!
//! Who chose the signature decides who is asked. A trait *declaration* chose it,
//! for its implementors and its callers both, so the question goes there; an impl
//! answers a signature it cannot change, so it is exempt — `pseudo-builder`
//! exempts trait impls for the same reason. Test code is skipped by default.
//!
//! One finding per function, at the first bare bool: the signature is one design
//! decision, not one per parameter (`pseudo-builder` counts a type once for the
//! same reason).

use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::config::{Config, FlagArgumentConfig};

use super::{is_test_cfg, is_test_path, Anchor, Finding, Level, Rule};

pub struct FlagArgument;

impl Rule for FlagArgument {
    fn id(&self) -> &'static str {
        "flag-argument"
    }

    fn describe(&self) -> &'static str {
        "a bare `bool` parameter says nothing at the call site: a two-variant enum \
         names the choice, or two methods do"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.flag_argument;
        if cfg.skip_test_code() && is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            findings: Vec::new(),
            config: cfg,
            skip_tests: cfg.skip_test_code(),
            in_test: 0,
            in_trait_impl: 0,
        };
        visitor.visit_file(file);
        visitor.findings
    }
}

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg FlagArgumentConfig,
    skip_tests: bool,
    in_test: usize,
    in_trait_impl: usize,
}

impl Visitor<'_> {
    fn in_tests(&self) -> bool {
        self.skip_tests && self.in_test > 0
    }

    fn check_signature(
        &mut self,
        attrs: &[syn::Attribute],
        name: &syn::Ident,
        sig: &syn::Signature,
    ) {
        // The test attribute can sit on the function itself, not only on a
        // module: `#[cfg(test)] fn snapshot_opts(..)` is test code wherever the
        // gate is written.
        let gated = attrs.iter().any(is_test_cfg);
        if gated {
            self.in_test += 1;
        }
        let finding = self.find_flag(name, sig);
        if gated {
            self.in_test -= 1;
        }
        if let Some(finding) = finding {
            self.findings.push(finding);
        }
    }

    fn find_flag(&mut self, name: &syn::Ident, sig: &syn::Signature) -> Option<Finding> {
        if self.in_tests() || self.in_trait_impl > 0 {
            return None;
        }
        if self.config.is_setter(name) {
            return None;
        }
        let message = format!(
            "a bare `bool` parameter says nothing at the call site: `{name}(true)` \
             makes the reader look up which way `true` points — a two-variant enum \
             names the choice there, or two methods do"
        );
        // One finding per function, at the first bare bool; every flag is a place it can
        // be reported, so one a change adds to a multi-line signature is seen under --diff.
        let mut flags = sig.inputs.iter().filter_map(|input| match input {
            syn::FnArg::Typed(pat_type) if is_bare_bool(&pat_type.ty) => {
                let span = pat_type.span();
                Some(Anchor {
                    line: span.start().line,
                    column: span.start().column + 1,
                    message: message.clone(),
                })
            }
            _ => None,
        });
        let first = flags.next()?;
        Some(Finding::grouped("flag-argument", first, flags.collect()))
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

    /// An impl answering a trait cannot choose its signatures; the finding
    /// belongs to the declaration.
    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        let in_trait = node.trait_.is_some();
        if in_trait {
            self.in_trait_impl += 1;
        }
        visit::visit_item_impl(self, node);
        if in_trait {
            self.in_trait_impl -= 1;
        }
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.check_signature(&node.attrs, &node.sig.ident, &node.sig);
        visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.check_signature(&node.attrs, &node.sig.ident, &node.sig);
        visit::visit_impl_item_fn(self, node);
    }

    /// A trait declaration chose the signature its implementors and callers
    /// inherit, so the question is asked where the fix lives.
    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        self.check_signature(&node.attrs, &node.sig.ident, &node.sig);
        visit::visit_trait_item_fn(self, node);
    }
}

/// A plain `bool` — not `Option<bool>`, not a reference, not a path into one.
fn is_bare_bool(ty: &syn::Type) -> bool {
    let syn::Type::Path(path) = ty else {
        return false;
    };
    path.qself.is_none()
        && path.path.leading_colon.is_none()
        && path.path.segments.len() == 1
        && path.path.segments[0].ident == "bool"
        && matches!(path.path.segments[0].arguments, syn::PathArguments::None)
}
