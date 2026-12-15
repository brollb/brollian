//! Rule registry.
//!
//! A rule walks a parsed file and reports findings. Every rule here is purely
//! syntactic: it reads the AST and never resolves a type, which is what keeps this a
//! `syn` binary rather than a `dylint` driver pinned to a nightly.

use std::path::Path;

use crate::config::Config;

pub mod combinator_chain;
pub mod conversion_by_match;
pub mod crate_root_logic;
pub mod detached_spawn;
pub mod error_naming;
pub mod flag_argument;
pub mod fragile_drop;
pub mod ignored_errors;
pub mod log_only_arm;
pub mod newtype_privacy;
pub mod prefer_iterators;
pub mod prefer_partition;
pub mod prefixed_fields;
pub mod pseudo_builder;
pub mod silent_wildcard;
pub mod visibility;

/// How much authority a rule's finding carries.
///
/// The distinction is whether the rule can be *wrong about the code* or only about the
/// author's intent. A `Deny` rule reports something the code says plainly — an error is
/// discarded, a crate root holds logic — so a run that reports one fails. A `Confirm`
/// rule reports a decision that the syntax cannot settle either way, and exists to make
/// that decision explicit rather than default. It never fails a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Gate on it. A finding is a defect.
    Deny,
    /// Ask about it. A finding is a question for whoever is reading the diff.
    Confirm,
}

/// One reported violation, addressed the way an editor and a human both read.
pub struct Finding {
    pub rule: &'static str,
    pub line: usize,
    pub column: usize,
    pub message: String,
    /// A finding that stands for several items — a type's setters, a signature's flags —
    /// is reported at the first; these are the rest, in source order. A change that adds
    /// any of them is adding to this finding, so `--diff` has to see them.
    pub others: Vec<Anchor>,
}

/// Where a grouped finding can be reported, with its message as it reads there.
pub struct Anchor {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl Finding {
    /// One finding for several items, reported at `first` unless a filter says otherwise.
    pub fn grouped(rule: &'static str, first: Anchor, mut others: Vec<Anchor>) -> Self {
        // A visitor meets `a.lock().unwrap()` outside-in; a filter wants the earliest.
        others.sort_by_key(|other| (other.line, other.column));
        Self {
            rule,
            line: first.line,
            column: first.column,
            message: first.message,
            others,
        }
    }

    /// This finding at the first of its members whose line `keep` accepts, or `None` if
    /// it accepts none. For `--diff`, that points the reader at what the change added.
    pub fn at_first_kept(self, keep: impl Fn(usize) -> bool) -> Option<Self> {
        if keep(self.line) {
            return Some(self);
        }
        let mut others = self.others.into_iter();
        let at = others.by_ref().find(|other| keep(other.line))?;
        Some(Self::grouped(self.rule, at, others.collect()))
    }

    /// `line:column: [rule] message`, with the tier marked when it is not a defect.
    pub fn render(&self, level: Level) -> String {
        let tier = match level {
            Level::Deny => "",
            Level::Confirm => "(confirm) ",
        };
        format!(
            "{}:{}: [{}] {tier}{}",
            self.line, self.column, self.rule, self.message
        )
    }
}

/// A single check over one parsed file.
pub trait Rule {
    /// Stable identifier, used to select and to suppress.
    fn id(&self) -> &'static str;

    /// One line, imperative: what the author should do.
    fn describe(&self) -> &'static str;

    /// Whether a finding is a defect or a question. See [`Level`].
    fn level(&self) -> Level {
        Level::Deny
    }

    /// `path` is where the file came from, for a rule whose answer depends on it —
    /// a crate root, a test module. It is relative to whatever was scanned.
    fn check(&self, file: &syn::File, path: &Path, config: &Config) -> Vec<Finding>;
}

pub fn all() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(combinator_chain::CombinatorChain),
        Box::new(conversion_by_match::ConversionByMatch),
        Box::new(crate_root_logic::CrateRootLogic),
        Box::new(detached_spawn::DetachedSpawn),
        Box::new(error_naming::ErrorNaming),
        Box::new(flag_argument::FlagArgument),
        Box::new(fragile_drop::FragileDrop),
        Box::new(ignored_errors::IgnoredErrors),
        Box::new(log_only_arm::LogOnlyArm),
        Box::new(newtype_privacy::NewtypePrivacy),
        Box::new(prefer_iterators::PreferIterators),
        Box::new(prefer_partition::PreferPartition),
        Box::new(prefixed_fields::PrefixedFields),
        Box::new(pseudo_builder::PseudoBuilder),
        Box::new(silent_wildcard::SilentWildcard),
        Box::new(visibility::Visibility),
    ]
}

/// `// brollian:allow(<rule>)` on the line before, or at the end of, the reported line.
///
/// Read off the source text rather than the AST: a comment is not a node, and the
/// alternative — an `#[allow]`-style attribute — is not legal on an arbitrary statement.
pub fn is_suppressed(source: &str, finding: &Finding) -> bool {
    let needle = format!("brollian:allow({})", finding.rule);
    let lines: Vec<&str> = source.lines().collect();
    let idx = finding.line.saturating_sub(1);
    let own = lines.get(idx).is_some_and(|l| l.contains(&needle));
    let prev = idx
        .checked_sub(1)
        .and_then(|i| lines.get(i))
        .is_some_and(|l| l.trim_start().starts_with("//") && l.contains(&needle));
    own || prev
}

/// Whether `path` holds test-only code, by this repo's layout conventions: anything under
/// a `tests/` directory, a `foo_test.rs` sibling, or the `testing.rs` / `test_support.rs`
/// modules a crate exposes for its own tests.
///
/// A `#[cfg(test)]` module is a separate question answered from the AST; this is for the
/// test code that carries no attribute because the whole file is test-only.
/// `#[cfg(test)]`, and the `#[cfg(any(test, ..))]` spelling that also means test-only.
fn is_test_cfg(attr: &syn::Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    let mut mentions_test = false;
    let _ = attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("test") {
            mentions_test = true;
        }
        // `any(test, ..)` nests; descending is how the inner `test` is reached.
        let _ = meta.parse_nested_meta(|inner| {
            if inner.path.is_ident("test") {
                mentions_test = true;
            }
            Ok(())
        });
        Ok(())
    });
    mentions_test
}

pub fn is_test_path(path: &Path) -> bool {
    let in_tests_dir = path
        .components()
        .any(|c| c.as_os_str() == "tests" || c.as_os_str() == "benches");
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    in_tests_dir || name.ends_with("_test.rs") || name == "testing.rs" || name == "test_support.rs"
}

pub fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
