//! A `match` that turns one type into another is a conversion; give it a name.
//!
//! `.map_err(|e| match e { .. })` spells out a conversion at the call site, where it is
//! read once and reused never. Named, it moves out of the way:
//!
//! ```ignore
//! impl From<SubmitError> for ApiError { .. }
//! // the combinator then disappears entirely, because `?` applies `From` itself
//! self.shell.submit(op, inputs).await?
//! ```
//!
//! Where the orphan rule forbids the impl — both types foreign to this crate — the
//! answer is the same shape with a different home: a named function holding the `match`.
//! So the orphan rule changes where the conversion lives, not whether it should be
//! inlined, and this rule does not try to detect it.
//!
//! Two shapes carry a conversion. In a **closure** the combinator says so: `map_err` is
//! the error-conversion call, so no naming heuristic is needed. In a **function** the
//! name has to say so, because a `match` from `A` to `B` is just as often a projection —
//! `fn effect(self) -> Effect` reads as "an op *has* an effect", and `From<Op> for
//! Effect` would be wrong. The `as_`/`to_`/`into_`/`from_` vocabulary is what separates
//! them.

use std::path::Path;

use syn::visit::{self, Visit};

use crate::config::{Config, ConversionByMatchConfig};

use super::{is_test_cfg, Finding, Level, Rule};

pub struct ConversionByMatch;

impl Rule for ConversionByMatch {
    fn id(&self) -> &'static str {
        "conversion-by-match"
    }

    fn describe(&self) -> &'static str {
        "a match converting one type to another belongs in `impl From` or a named function"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.conversion_by_match;
        if cfg.skip_test_code() && super::is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            findings: Vec::new(),
            config: cfg,
            in_test: 0,
            in_conversion_impl: 0,
            self_ty: Vec::new(),
        };
        visitor.visit_file(file);
        visitor.findings.sort_by_key(|f| (f.line, f.column));
        visitor.findings
    }
}

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg ConversionByMatchConfig,
    in_test: usize,
    /// Depth of enclosing `impl From`/`TryFrom`/`Into`, where the conversion already has
    /// the name this rule is asking for.
    in_conversion_impl: usize,
    /// The enclosing impl's self type, so an arm written `Self::Foo` can be resolved.
    self_ty: Vec<String>,
}

impl Visitor<'_> {
    fn skip(&self) -> bool {
        self.in_test > 0 && self.config.skip_test_code()
    }

    fn report(&mut self, at: proc_macro2::Span, message: String) {
        self.findings.push(Finding {
            rule: "conversion-by-match",
            line: at.start().line,
            column: at.start().column + 1,
            message,
            others: Vec::new(),
        });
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
        let converting = node
            .trait_
            .as_ref()
            .and_then(|(_, path, _)| path.segments.last())
            .is_some_and(|seg| {
                matches!(seg.ident.to_string().as_str(), "From" | "TryFrom" | "Into")
            });
        if converting {
            self.in_conversion_impl += 1;
        }
        self.self_ty
            .push(type_name(&node.self_ty).unwrap_or_default());
        visit::visit_item_impl(self, node);
        self.self_ty.pop();
        if converting {
            self.in_conversion_impl -= 1;
        }
    }

    /// `.map_err(|e| match e { .. })` — the combinator is what says this is a conversion.
    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        visit::visit_expr_method_call(self, node);
        if self.skip() || !self.config.is_combinator(&node.method.to_string()) {
            return;
        }
        let [syn::Expr::Closure(closure)] = &node.args.iter().collect::<Vec<_>>()[..] else {
            return;
        };
        let [syn::Pat::Ident(param)] = &closure.inputs.iter().collect::<Vec<_>>()[..] else {
            return;
        };
        let Some(matched) = as_match(&closure.body) else {
            return;
        };
        // The closure must match on its own argument; anything else is a decision taken
        // on some other value that happens to live in a closure.
        if !is_path_to(&matched.expr, &param.ident.to_string()) {
            return;
        }
        let Some(built) = single_built_type(matched, self.config, self.self_ty.last()) else {
            return;
        };
        let method = node.method.to_string();
        self.report(
            node.method.span(),
            format!(
                "every arm of this `match` builds `{built}`, so it is a conversion \
                 written inline: `impl From<..> for {built}` names it once and lets `?` \
                 apply it, dropping the `{method}` entirely — or a named function, where \
                 the orphan rule forbids the impl"
            ),
        );
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        visit::visit_item_fn(self, node);
        self.check_fn(&node.sig, &node.block);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        visit::visit_impl_item_fn(self, node);
        if self.in_conversion_impl > 0 {
            return;
        }
        self.check_fn(&node.sig, &node.block);
    }
}

impl Visitor<'_> {
    /// `fn as_host_location(&self) -> HostLocation { match self { .. } }`.
    fn check_fn(&mut self, sig: &syn::Signature, block: &syn::Block) {
        if self.skip() || sig.inputs.len() != 1 {
            return;
        }
        let name = sig.ident.to_string();
        if !self.config.is_conversion_name(&name) {
            return;
        }
        let [syn::Stmt::Expr(body, None)] = &block.stmts[..] else {
            return;
        };
        let Some(matched) = as_match(body) else {
            return;
        };
        // The one parameter, by whichever spelling it has.
        let scrutinee_ok = match sig.inputs.first() {
            Some(syn::FnArg::Receiver(_)) => is_path_to(&matched.expr, "self"),
            Some(syn::FnArg::Typed(arg)) => match &*arg.pat {
                syn::Pat::Ident(ident) => is_path_to(&matched.expr, &ident.ident.to_string()),
                _ => false,
            },
            None => false,
        };
        if !scrutinee_ok {
            return;
        }
        let Some(built) = single_built_type(matched, self.config, self.self_ty.last()) else {
            return;
        };
        self.report(
            sig.ident.span(),
            format!(
                "every arm of this `match` builds `{built}`, so `{name}` is a conversion: \
                 `impl From<..> for {built}` is where it belongs, so that `?` and \
                 `.into()` can reach it"
            ),
        );
    }
}

/// The `match` an expression is, looking through a block with a single tail expression.
fn as_match(expr: &syn::Expr) -> Option<&syn::ExprMatch> {
    match expr {
        syn::Expr::Match(matched) => Some(matched),
        syn::Expr::Block(block) => match &block.block.stmts[..] {
            [syn::Stmt::Expr(inner, None)] => as_match(inner),
            _ => None,
        },
        _ => None,
    }
}

fn is_path_to(expr: &syn::Expr, name: &str) -> bool {
    match expr {
        syn::Expr::Path(path) => path.path.is_ident(name),
        // `match &e` and `match *e` are the same decision on the same value.
        syn::Expr::Reference(inner) => is_path_to(&inner.expr, name),
        syn::Expr::Unary(unary) if matches!(unary.op, syn::UnOp::Deref(_)) => {
            is_path_to(&unary.expr, name)
        }
        _ => false,
    }
}

/// The one type every arm builds, or `None` if the arms disagree or any arm builds
/// something that is not a named type — a cast, a literal, a method call. Those are
/// projections: `InputChunk::Image { .. } => u64::from(n)` beside
/// `EncodedText { tokens } => tokens.len() as u64` counts tokens, it does not convert.
fn single_built_type(
    matched: &syn::ExprMatch,
    config: &ConversionByMatchConfig,
    self_ty: Option<&String>,
) -> Option<String> {
    if matched.arms.len() < config.min_arms() {
        return None;
    }
    let mut built: Option<String> = None;
    for arm in &matched.arms {
        let head = arm_head(&arm.body)?;
        let head = if head == "Self" {
            self_ty.filter(|name| !name.is_empty())?.clone()
        } else {
            head
        };
        match &built {
            None => built = Some(head),
            Some(seen) if *seen == head => {}
            Some(_) => return None,
        }
    }
    // A type, not a module or a local: conversions land on something capitalised.
    built.filter(|name| name.starts_with(char::is_uppercase))
}

/// The leading path segment of what an arm builds: `ApiError` for
/// `ApiError::unavailable(..)`, `ApiError::NotFound` and `ApiError { .. }`.
fn arm_head(expr: &syn::Expr) -> Option<String> {
    match expr {
        syn::Expr::Call(call) => arm_head(&call.func),
        syn::Expr::Path(path) if path.path.segments.len() >= 2 => {
            Some(path.path.segments.first()?.ident.to_string())
        }
        syn::Expr::Struct(structure) => Some(structure.path.segments.first()?.ident.to_string()),
        syn::Expr::Block(block) => match &block.block.stmts[..] {
            [syn::Stmt::Expr(inner, None)] => arm_head(inner),
            _ => None,
        },
        _ => None,
    }
}

fn type_name(ty: &syn::Type) -> Option<String> {
    let syn::Type::Path(path) = ty else {
        return None;
    };
    path.path.segments.last().map(|s| s.ident.to_string())
}
