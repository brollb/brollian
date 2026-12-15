//! A destructor runs where a caller cannot see it, so it must not fail or block.
//!
//! Two API guidelines, and they fail in different ways. A `Drop` that panics
//! (C-DTOR-FAIL) aborts the process outright when it runs during an unwind, because
//! panicking while already panicking has nowhere to go. A `Drop` that blocks
//! (C-DTOR-BLOCK) stalls whichever thread drops the value — and in an async task that is
//! a runtime worker, so unrelated tasks stop with it.
//!
//! Neither is always wrong: a lock held for one field swap is not a stall, and an
//! `unwrap` on an invariant the type itself maintains may be sound. What is always true
//! is that the call site cannot see any of this, so the decision belongs in the open.
//! The fix is usually an explicit `close()` or `shutdown()` that callers can await and
//! handle, leaving `Drop` as the best-effort path.

use std::path::Path;

use syn::visit::{self, Visit};

use crate::config::{Config, FragileDropConfig};

use super::{Anchor, Finding, Level, Rule};

pub struct FragileDrop;

impl Rule for FragileDrop {
    fn id(&self) -> &'static str {
        "fragile-drop"
    }

    fn describe(&self) -> &'static str {
        "a `Drop` impl that can panic or block; offer an explicit close()/shutdown()"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.fragile_drop;
        if cfg.skip_test_code() && super::is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            findings: Vec::new(),
            config: cfg,
        };
        visitor.visit_file(file);
        visitor.findings.sort_by_key(|f| (f.line, f.column));
        visitor.findings
    }
}

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg FragileDropConfig,
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        visit::visit_item_impl(self, node);
        let is_drop = node
            .trait_
            .as_ref()
            .and_then(|(_, path, _)| path.segments.last())
            .is_some_and(|seg| seg.ident == "Drop");
        if !is_drop {
            return;
        }
        let name = type_name(&node.self_ty).unwrap_or_else(|| "this type".to_string());
        let mut found = Hazards {
            config: self.config,
            panicking: Vec::new(),
            blocking: Vec::new(),
        };
        found.visit_item_impl(node);

        if let Some(finding) = grouped(found.panicking, |what| {
            format!(
                "`{name}`'s `Drop` can panic here (`{what}`), and a panic while \
                 already unwinding aborts the process: confirm this cannot fail, or \
                 move it into an explicit `close()` callers can handle"
            )
        }) {
            self.findings.push(finding);
        }
        if let Some(finding) = grouped(found.blocking, |what| {
            format!(
                "`{name}`'s `Drop` may block here (`{what}`), which stalls whichever \
                 thread drops the value — a runtime worker, inside an async task: \
                 confirm this is bounded, or offer an awaitable `shutdown()`"
            )
        }) {
            self.findings.push(finding);
        }
    }
}

/// The panicking and the blocking calls inside one `Drop` body. Each kind is one
/// finding, at the first call visited: they are two decisions about the destructor, not
/// one per line.
struct Hazards<'cfg> {
    config: &'cfg FragileDropConfig,
    panicking: Vec<(usize, usize, String)>,
    blocking: Vec<(usize, usize, String)>,
}

impl Hazards<'_> {
    fn record(&mut self, name: &str, span: proc_macro2::Span) {
        let at = (span.start().line, span.start().column + 1, name.to_string());
        if self.config.is_panicking(name) {
            self.panicking.push(at.clone());
        }
        if self.config.is_blocking(name) {
            self.blocking.push(at);
        }
    }
}

impl<'ast> Visit<'ast> for Hazards<'_> {
    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        self.record(&node.method.to_string(), node.method.span());
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_macro(&mut self, node: &'ast syn::ExprMacro) {
        if let Some(seg) = node.mac.path.segments.last() {
            self.record(&seg.ident.to_string(), seg.ident.span());
        }
        visit::visit_expr_macro(self, node);
    }

    fn visit_stmt_macro(&mut self, node: &'ast syn::StmtMacro) {
        if let Some(seg) = node.mac.path.segments.last() {
            self.record(&seg.ident.to_string(), seg.ident.span());
        }
        visit::visit_stmt_macro(self, node);
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(path) = &*node.func {
            if let Some(seg) = path.path.segments.last() {
                self.record(&seg.ident.to_string(), seg.ident.span());
            }
        }
        visit::visit_expr_call(self, node);
    }
}

/// One finding for a kind of hazard, at the first call visited. Every call is a place it can be
/// reported, so one a change adds to a `Drop` that already had one is seen under --diff.
fn grouped(
    calls: Vec<(usize, usize, String)>,
    message: impl Fn(&str) -> String,
) -> Option<Finding> {
    let mut anchors = calls.into_iter().map(|(line, column, what)| Anchor {
        line,
        column,
        message: message(&what),
    });
    let first = anchors.next()?;
    Some(Finding::grouped("fragile-drop", first, anchors.collect()))
}

fn type_name(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(path) = ty else {
        return None;
    };
    path.path.segments.last().map(|s| s.ident.to_string())
}
