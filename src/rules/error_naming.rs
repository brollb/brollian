//! Error types are named for the operation that failed.
//!
//! Two checks, because the convention has two halves and they do not hold equally well.
//!
//! The suffix half is crisp: a type that derives `Error` and is not named `…Error` reads
//! as an ordinary value at every use site, and `Result<T, DaemonRefusal>` does not say
//! that the second parameter is the failure.
//!
//! The shape half is a heuristic, and is a heuristic on purpose. `UploadError` names the
//! operation in its one word and is fine; `TransportError` names a subsystem and leaves
//! "which call failed" to the reader. A word count cannot tell those apart, so `min-words`
//! starts at the convention's floor and is meant to be tuned against a real tree rather
//! than trusted.

use syn::visit::{self, Visit};

use crate::config::ErrorNamingConfig;

use super::{Finding, Rule};

pub struct ErrorNaming;

impl Rule for ErrorNaming {
    fn id(&self) -> &'static str {
        "error-naming"
    }

    fn describe(&self) -> &'static str {
        "an error type is named for the operation that failed, and ends in `Error`"
    }

    fn check(
        &self,
        file: &syn::File,
        _path: &std::path::Path,
        config: &crate::config::Config,
    ) -> Vec<Finding> {
        let mut visitor = Visitor {
            findings: Vec::new(),
            config: &config.error_naming,
        };
        visitor.visit_file(file);
        visitor.findings.sort_by_key(|f| (f.line, f.column));
        visitor.findings
    }
}

struct Visitor<'cfg> {
    findings: Vec<Finding>,
    config: &'cfg ErrorNamingConfig,
}

impl Visitor<'_> {
    fn inspect(&mut self, name: &syn::Ident, attrs: &[syn::Attribute]) {
        let text = name.to_string();
        if self.config.is_exempt(&text) {
            return;
        }
        let derives_error = derives_error(attrs);
        let named_error = text.ends_with("Error");
        // Not an error type at all unless it says so one way or the other.
        if !derives_error && !named_error {
            return;
        }

        let span = name.span();
        let (line, column) = (span.start().line, span.start().column + 1);

        if derives_error && !named_error && self.config.require_error_suffix() {
            self.findings.push(Finding {
                rule: "error-naming",
                line,
                column,
                message: format!(
                    "`{text}` derives `Error` but is not named `…Error`, so a \
                     `Result<_, {text}>` does not read as a failure: name it `{text}Error`"
                ),
                others: Vec::new(),
            });
            return;
        }

        let Some(min) = self.config.min_words() else {
            return;
        };
        let words = split_camel(&text);
        if words.len() < min {
            self.findings.push(Finding {
                rule: "error-naming",
                line,
                column,
                message: format!(
                    "`{text}` is {} word(s): name the operation that failed, not just the \
                     subsystem it came from (`RegionCreateError`, not `RegionError`)",
                    words.len()
                ),
                others: Vec::new(),
            });
        }
    }
}

impl<'ast> Visit<'ast> for Visitor<'_> {
    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.inspect(&node.ident, &node.attrs);
        visit::visit_item_enum(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.inspect(&node.ident, &node.attrs);
        visit::visit_item_struct(self, node);
    }
}

/// `#[derive(.., thiserror::Error, ..)]` — matched on the last path segment, so both the
/// qualified and imported spellings count.
fn derives_error(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !attr.path().is_ident("derive") {
            return false;
        }
        let mut found = false;
        let _ = attr.parse_nested_meta(|meta| {
            if meta
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == "Error")
            {
                found = true;
            }
            Ok(())
        });
        found
    })
}

/// Split a `CamelCase` name into words, keeping an acronym together: `ParseS3UrlError`
/// is four, not six.
fn split_camel(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut words = Vec::new();
    let mut current = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let starts_word = c.is_uppercase()
            && !current.is_empty()
            && (
                // a lowercase or digit before an uppercase ends the previous word
                chars[i - 1].is_lowercase() || chars[i - 1].is_ascii_digit()
                // `SEndpoint` inside an acronym run: the last capital starts the word
                || chars.get(i + 1).is_some_and(|n| n.is_lowercase())
            );
        if starts_word {
            words.push(std::mem::take(&mut current));
        }
        current.push(c);
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

#[cfg(test)]
#[path = "error_naming_test.rs"]
mod tests;
