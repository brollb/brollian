//! A two-arm `match` where one arm only logs is an `inspect` plus the case you care about.
//!
//! `match x { Some(v) => debug!(..), None => do_the_work() }` spends a whole control
//! structure on a branch that has no effect. The logging arm is what `inspect` is for,
//! and what is left is a single question about the case that does something:
//!
//! ```ignore
//! deferred_into.inspect(|into| debug!(?into, "deferred into the next operation"));
//! if deferred_into.is_none() {
//!     self.spawn_output_state_persist(..);
//! }
//! ```
//!
//! Whether that reads better is a judgement — sometimes the symmetry of the `match` is
//! the clearer thing — so this asks rather than tells.
//!
//! It is deliberately narrow. Only `Some`/`None` and `Ok`/`Err` arms count, because
//! `inspect` and `inspect_err` exist on `Option` and `Result` and nowhere else, and a
//! log-only `None` arm is left alone because no combinator replaces it. What counts as
//! "only logging" is the project's own vocabulary, configured once under
//! `[ignored-errors]` and shared with the rule that discards errors.

use std::path::Path;

use syn::visit::{self, Visit};

use crate::config::{Config, IgnoredErrorsConfig, LogOnlyArmConfig};

use super::ignored_errors::is_reporting_expr;
use super::{is_test_cfg, Finding, Level, Rule};

pub struct LogOnlyArm;

impl Rule for LogOnlyArm {
    fn id(&self) -> &'static str {
        "log-only-arm"
    }

    fn describe(&self) -> &'static str {
        "a two-arm match whose one arm only logs: use inspect, then check the case you mean"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.log_only_arm;
        if cfg.skip_test_code() && super::is_test_path(path) {
            return Vec::new();
        }
        let mut visitor = Visitor {
            findings: Vec::new(),
            config: cfg,
            reporting: &config.ignored_errors,
            in_test: 0,
        };
        visitor.visit_file(file);
        visitor.findings.sort_by_key(|f| (f.line, f.column));
        visitor.findings
    }
}

/// Which combinator replaces an arm, which is also what makes the arm eligible.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Carrier {
    /// `Some(v)` / `Ok(v)` — `inspect`.
    Value,
    /// `Err(e)` — `inspect_err`.
    Error,
    /// `None` — no combinator takes its place, so it is never the reported arm.
    Absent,
}

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg LogOnlyArmConfig,
    reporting: &'cfg IgnoredErrorsConfig,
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
        if node.arms.len() > self.config.max_arms() {
            return;
        }
        // Every arm has to be one of the two shapes, or this is not an Option/Result
        // match and no combinator applies.
        let mut carriers = Vec::new();
        for arm in &node.arms {
            let Some(carrier) = carrier_of(&arm.pat) else {
                return;
            };
            carriers.push(carrier);
        }

        let reported: Vec<usize> = node
            .arms
            .iter()
            .enumerate()
            .filter_map(|(index, arm)| {
                (carriers[index] != Carrier::Absent && is_reporting_expr(&arm.body, self.reporting))
                    .then_some(index)
            })
            .collect();
        // Exactly one arm logs: if both do, nothing is left to keep the `match` for, and
        // for a `Result` that is the discarded error `ignored-errors` already reports.
        let [only] = reported[..] else {
            return;
        };
        if node
            .arms
            .iter()
            .enumerate()
            .all(|(index, arm)| index == only || is_reporting_expr(&arm.body, self.reporting))
        {
            return;
        }

        let combinator = match carriers[only] {
            Carrier::Error => "inspect_err",
            _ => "inspect",
        };
        use syn::spanned::Spanned as _;
        let span = node.arms[only].pat.span();
        self.findings.push(Finding {
            rule: "log-only-arm",
            line: span.start().line,
            column: span.start().column + 1,
            message: format!(
                "this arm only logs, so the `match` exists for a branch that has no \
                 effect: `.{combinator}(..)` covers it, leaving a single check for the \
                 case that does something"
            ),
            others: Vec::new(),
        });
    }
}

fn carrier_of(pat: &syn::Pat) -> Option<Carrier> {
    match pat {
        syn::Pat::TupleStruct(tuple) => match last_segment(&tuple.path)?.as_str() {
            "Some" | "Ok" => Some(Carrier::Value),
            "Err" => Some(Carrier::Error),
            _ => None,
        },
        // A bare `None` is a binding pattern as far as the parser is concerned, not a
        // path, so both spellings have to be read.
        syn::Pat::Ident(ident) if ident.subpat.is_none() && ident.ident == "None" => {
            Some(Carrier::Absent)
        }
        syn::Pat::Path(path) => match last_segment(&path.path)?.as_str() {
            "None" => Some(Carrier::Absent),
            _ => None,
        },
        syn::Pat::Reference(inner) => carrier_of(&inner.pat),
        syn::Pat::Paren(inner) => carrier_of(&inner.pat),
        _ => None,
    }
}

fn last_segment(path: &syn::Path) -> Option<String> {
    path.segments.last().map(|s| s.ident.to_string())
}
