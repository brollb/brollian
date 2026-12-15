//! Fields sharing a prefix are a struct that has not been named yet.
//!
//! `tls_cert`, `tls_key` and `tls_ca` beside `port` say there is a thing called TLS, and
//! the prefix is doing the job a type would: grouping. A `Tls` struct names the thing,
//! gives it a home for the methods that read all three, and lets a caller pass it whole.
//!
//! The prefix is most telling when the fields are all `Option`. Three optional fields
//! that are set together or not at all admit five states nothing means — a cert with no
//! key — and one `tls: Option<Tls>` makes them unrepresentable. So an all-optional group
//! is asked about at a lower count than a mixed one.
//!
//! It is a question, not a verdict: a prefix can be a qualifier rather than a noun.
//! `max_retries` and `max_connections` share a word, not a thing, so the words that
//! modify rather than name (`max`, `is`, `num`, ...) are not prefixes, and a project adds
//! its own. A struct whose every field shares the prefix already is the group — the
//! prefix is a stutter there, which is a different question — and is left alone, as is a
//! struct whose own name starts with the prefix.
//!
//! One finding per group, at its first field; every field is a place it can be reported,
//! so a change adding one to the group is seen under `--diff`.

use std::collections::BTreeMap;
use std::path::Path;

use syn::visit::{self, Visit};

use crate::config::{Config, PrefixedFieldsConfig};

use super::{is_test_cfg, is_test_path, Anchor, Finding, Level, Rule};

pub struct PrefixedFields;

impl Rule for PrefixedFields {
    fn id(&self) -> &'static str {
        "prefixed-fields"
    }

    fn describe(&self) -> &'static str {
        "fields sharing a prefix describe one thing: a struct holding them names it, and \
         an all-optional group becomes one `Option`"
    }

    fn level(&self) -> Level {
        Level::Confirm
    }

    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding> {
        let cfg = &config.prefixed_fields;
        if cfg.skip_test_code() && is_test_path(path) {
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
    config: &'cfg PrefixedFieldsConfig,
    /// Depth of enclosing `#[cfg(test)]` modules.
    in_test: usize,
}

/// One field of a candidate group.
struct Member {
    name: String,
    optional: bool,
    /// Named for the prefix alone.
    bare: bool,
    line: usize,
    column: usize,
}

impl Visitor<'_> {
    fn check_struct(&mut self, node: &syn::ItemStruct) {
        let syn::Fields::Named(fields) = &node.fields else {
            return;
        };
        let struct_name = node.ident.to_string();
        if self.config.is_exempt(&struct_name) || has_dictated_layout(&node.attrs) {
            return;
        }
        // A field named for the prefix alone — `tls: bool` beside `tls_cert` — keys the
        // same group as a prefixed one, and joins it without counting toward the floor:
        // `forward` beside `forward_backward` is one compound word, not a group.
        let mut groups: BTreeMap<String, Vec<Member>> = BTreeMap::new();
        for field in &fields.named {
            let Some(ident) = &field.ident else {
                continue;
            };
            let name = ident.to_string();
            let (key, bare) = match prefix_of(&name) {
                Some(prefix) => (prefix.to_string(), false),
                None => (name.trim_start_matches('_').to_string(), true),
            };
            let span = ident.span();
            groups.entry(key).or_default().push(Member {
                optional: is_option(&field.ty),
                bare,
                line: span.start().line,
                column: span.start().column + 1,
                name,
            });
        }

        let total = fields.named.len();
        for (prefix, mut members) in groups {
            if self.config.is_qualifier(&prefix) {
                continue;
            }
            // Every field sharing it means the struct already is the group.
            if members.len() == total {
                continue;
            }
            if struct_name.to_lowercase().starts_with(&prefix) {
                continue;
            }
            let all_optional = members.iter().all(|m| m.optional);
            let floor = if all_optional {
                self.config.min_optional_fields()
            } else {
                self.config.min_fields()
            };
            if members.iter().filter(|m| !m.bare).count() < floor {
                continue;
            }
            members.sort_by_key(|m| (m.line, m.column));
            let message = message(&struct_name, &prefix, &members);
            let mut anchors = members.iter().map(|m| Anchor {
                line: m.line,
                column: m.column,
                message: message.clone(),
            });
            let Some(first) = anchors.next() else {
                continue;
            };
            self.findings.push(Finding::grouped(
                "prefixed-fields",
                first,
                anchors.collect(),
            ));
        }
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

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        let in_test = self.in_test > 0 || node.attrs.iter().any(is_test_cfg);
        if !(in_test && self.config.skip_test_code()) {
            self.check_struct(node);
        }
        visit::visit_item_struct(self, node);
    }
}

fn message(struct_name: &str, prefix: &str, members: &[Member]) -> String {
    let names = members
        .iter()
        .map(|m| format!("`{}`", m.name))
        .collect::<Vec<_>>()
        .join(", ");
    let ty = pascal_case(prefix);
    let count = members.len();
    if members.iter().all(|m| m.optional) {
        format!(
            "`{struct_name}` has {count} optional fields prefixed `{prefix}_` ({names}): if \
             they are set together or not at all, one `{prefix}: Option<{ty}>` names the \
             thing and makes a half-set state unrepresentable"
        )
    } else {
        format!(
            "`{struct_name}` has {count} fields prefixed `{prefix}_` ({names}): they \
             describe one thing, and a `{ty}` struct holding them names it — `{prefix}: {ty}`"
        )
    }
}

/// The first word of a `snake_case` name, or `None` when it has only one. A leading
/// underscore marks the field unused, not a word.
fn prefix_of(name: &str) -> Option<&str> {
    let name = name.trim_start_matches('_');
    let (prefix, rest) = name.split_once('_')?;
    (!prefix.is_empty() && !rest.is_empty()).then_some(prefix)
}

fn pascal_case(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// A layout something else owns: `#[repr(C)]` mirrors a C struct, and a prost
/// `Message` mirrors a schema. Their field names are the other side's, so regrouping
/// them is not this code's call.
fn has_dictated_layout(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        let mut dictated = false;
        if attr.path().is_ident("repr") {
            let _ = attr.parse_nested_meta(|meta| {
                dictated |= meta.path.is_ident("C") || meta.path.is_ident("packed");
                Ok(())
            });
        } else if attr.path().is_ident("derive") {
            let _ = attr.parse_nested_meta(|meta| {
                dictated |= meta
                    .path
                    .segments
                    .last()
                    .is_some_and(|seg| seg.ident == "Message");
                Ok(())
            });
        }
        dictated
    })
}

/// `Option<T>` by its last path segment, so `std::option::Option<T>` counts too.
fn is_option(ty: &syn::Type) -> bool {
    let syn::Type::Path(path) = ty else {
        return false;
    };
    path.qself.is_none()
        && path
            .path
            .segments
            .last()
            .is_some_and(|seg| seg.ident == "Option")
}
