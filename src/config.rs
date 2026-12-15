//! `brollian.toml` — what a project counts as reporting rather than handling.
//!
//! Whether emitting a metric is "observability" or "work" is a project's call, not this
//! linter's, so the set is configurable rather than baked in.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

/// Macros that report a failure and do nothing else. Deliberately the common tracing and
/// stdlib names only: a project adds its own through `macros`.
const DEFAULT_MACROS: [&str; 7] = [
    "warn", "error", "info", "debug", "trace", "eprintln", "println",
];

pub const FILE_NAME: &str = "brollian.toml";

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    #[serde(default)]
    pub ignored_errors: IgnoredErrorsConfig,
    #[serde(default)]
    pub pseudo_builder: PseudoBuilderConfig,
    #[serde(default)]
    pub error_naming: ErrorNamingConfig,
    #[serde(default)]
    pub newtype_privacy: NewtypePrivacyConfig,
    #[serde(default)]
    pub crate_root_logic: CrateRootLogicConfig,
    #[serde(default)]
    pub visibility: VisibilityConfig,
    #[serde(default)]
    pub silent_wildcard: SilentWildcardConfig,
    #[serde(default)]
    pub fragile_drop: FragileDropConfig,
    #[serde(default)]
    pub log_only_arm: LogOnlyArmConfig,
    #[serde(default)]
    pub prefer_iterators: PreferIteratorsConfig,
    #[serde(default)]
    pub combinator_chain: CombinatorChainConfig,
    #[serde(default)]
    pub detached_spawn: DetachedSpawnConfig,
    #[serde(default)]
    pub flag_argument: FlagArgumentConfig,
    #[serde(default)]
    pub conversion_by_match: ConversionByMatchConfig,
    #[serde(default)]
    pub prefer_partition: PreferPartitionConfig,
    #[serde(default)]
    pub prefixed_fields: PrefixedFieldsConfig,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct IgnoredErrorsConfig {
    /// Macro names (the last path segment, so `tracing::warn` matches `warn`) that only
    /// report. Added to the built-in list unless `replace-macros` is set.
    #[serde(default)]
    macros: Vec<String>,

    /// Use `macros` alone, dropping the built-ins.
    #[serde(default)]
    replace_macros: bool,

    /// Method names that only report, for a project that reports through a call rather
    /// than a macro — `self.metrics.record_failure(&error)`. No built-ins: a method name
    /// means nothing without the project's own vocabulary.
    #[serde(default)]
    methods: Vec<String>,
}

impl IgnoredErrorsConfig {
    /// Whether `path`'s last segment names a reporting macro.
    pub fn is_reporting_macro(&self, path: &syn::Path) -> bool {
        let Some(name) = path.segments.last().map(|s| s.ident.to_string()) else {
            return false;
        };
        if self.macros.contains(&name) {
            return true;
        }
        !self.replace_macros && DEFAULT_MACROS.contains(&name.as_str())
    }

    /// Whether `name` is a method this project reports through.
    pub fn is_reporting_method(&self, name: &syn::Ident) -> bool {
        let name = name.to_string();
        self.methods.contains(&name)
    }

    /// The effective macro set, for `--print-config`.
    pub fn effective_macros(&self) -> Vec<String> {
        let mut names: Vec<String> = if self.replace_macros {
            Vec::new()
        } else {
            DEFAULT_MACROS.iter().map(|s| (*s).to_string()).collect()
        };
        names.extend(self.macros.iter().cloned());
        names.sort();
        names.dedup();
        names
    }

    pub fn effective_methods(&self) -> &[String] {
        &self.methods
    }
}

/// A type whose name ends in one of these is a real builder, not half of one.
const DEFAULT_BUILDER_SUFFIXES: [&str; 1] = ["Builder"];
/// Associated functions that count as "this type has a constructor".
const DEFAULT_CONSTRUCTORS: [&str; 2] = ["new", "with_capacity"];

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PseudoBuilderConfig {
    /// Added to the built-in suffixes unless `replace-builder-suffixes` is set.
    #[serde(default)]
    builder_suffixes: Vec<String>,

    #[serde(default)]
    replace_builder_suffixes: bool,

    /// Added to the built-in constructor names (`new`, `with_capacity`).
    #[serde(default)]
    constructors: Vec<String>,

    /// Type names to leave alone, for a shape that is deliberate.
    #[serde(default)]
    allow_types: Vec<String>,

    /// Leave setters in test code alone: a `#[cfg(test)]` knob on a production type, or
    /// a test-only type. Off by default, so a deny rule stays a deny rule.
    #[serde(default)]
    skip_test_code: bool,
}

impl PseudoBuilderConfig {
    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }

    /// A real builder, or explicitly exempted.
    pub fn is_exempt(&self, type_name: &str) -> bool {
        if self.allow_types.iter().any(|t| t == type_name) {
            return true;
        }
        if self
            .builder_suffixes
            .iter()
            .any(|s| type_name.ends_with(s.as_str()))
        {
            return true;
        }
        !self.replace_builder_suffixes
            && DEFAULT_BUILDER_SUFFIXES
                .iter()
                .any(|s| type_name.ends_with(s))
    }

    pub fn is_constructor(&self, name: &str) -> bool {
        self.constructors.iter().any(|c| c == name) || DEFAULT_CONSTRUCTORS.contains(&name)
    }

    pub fn effective_builder_suffixes(&self) -> Vec<String> {
        let mut names: Vec<String> = if self.replace_builder_suffixes {
            Vec::new()
        } else {
            DEFAULT_BUILDER_SUFFIXES
                .iter()
                .map(|s| (*s).to_string())
                .collect()
        };
        names.extend(self.builder_suffixes.iter().cloned());
        names.sort();
        names.dedup();
        names
    }

    pub fn effective_constructors(&self) -> Vec<String> {
        let mut names: Vec<String> = DEFAULT_CONSTRUCTORS
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        names.extend(self.constructors.iter().cloned());
        names.sort();
        names.dedup();
        names
    }

    pub fn exempt_types(&self) -> &[String] {
        &self.allow_types
    }
}

/// The convention's floor: `<noun><verb>Error` / `<verb><noun>Error`.
const DEFAULT_MIN_WORDS: usize = 3;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct ErrorNamingConfig {
    /// Flag a type that derives `Error` but is not named `…Error`.
    #[serde(default = "yes")]
    require_error_suffix: bool,

    /// Flag an error type with fewer than this many camelCase words. `0` turns the
    /// check off and leaves the suffix check alone; see the rule's docs for why this
    /// one wants tuning.
    #[serde(default = "default_min_words")]
    min_words: usize,

    /// Names to leave alone — `ApiError` at an HTTP boundary, say.
    #[serde(default)]
    allow_types: Vec<String>,
}

fn yes() -> bool {
    true
}

fn default_min_words() -> usize {
    DEFAULT_MIN_WORDS
}

impl Default for ErrorNamingConfig {
    fn default() -> Self {
        Self {
            require_error_suffix: true,
            min_words: DEFAULT_MIN_WORDS,
            allow_types: Vec::new(),
        }
    }
}

impl ErrorNamingConfig {
    pub fn is_exempt(&self, type_name: &str) -> bool {
        self.allow_types.iter().any(|t| t == type_name)
    }

    pub fn require_error_suffix(&self) -> bool {
        self.require_error_suffix
    }

    /// `None` when the word-count check is off.
    pub fn min_words(&self) -> Option<usize> {
        (self.min_words > 0).then_some(self.min_words)
    }

    pub fn exempt_types(&self) -> &[String] {
        &self.allow_types
    }
}

/// Implementing one of these says a framework takes the type apart, so its field is
/// public by design rather than by omission.
const DEFAULT_EXTRACTOR_TRAITS: [&str; 2] = ["FromRequestParts", "FromRequest"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct NewtypePrivacyConfig {
    /// Added to the built-in extractor traits.
    #[serde(default)]
    extractor_traits: Vec<String>,

    /// Leave types built by hand under `#[cfg(test)]` alone.
    #[serde(default = "yes")]
    skip_test_code: bool,

    #[serde(default)]
    allow_types: Vec<String>,
}

impl Default for NewtypePrivacyConfig {
    fn default() -> Self {
        Self {
            extractor_traits: Vec::new(),
            skip_test_code: true,
            allow_types: Vec::new(),
        }
    }
}

impl NewtypePrivacyConfig {
    pub fn is_extractor_trait(&self, name: &str) -> bool {
        self.extractor_traits.iter().any(|t| t == name) || DEFAULT_EXTRACTOR_TRAITS.contains(&name)
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }

    pub fn is_exempt(&self, type_name: &str) -> bool {
        self.allow_types.iter().any(|t| t == type_name)
    }

    pub fn effective_extractor_traits(&self) -> Vec<String> {
        let mut names: Vec<String> = DEFAULT_EXTRACTOR_TRAITS
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        names.extend(self.extractor_traits.iter().cloned());
        names.sort();
        names.dedup();
        names
    }

    pub fn exempt_types(&self) -> &[String] {
        &self.allow_types
    }
}

/// Files that are a crate root.
const DEFAULT_ROOTS: [&str; 1] = ["lib.rs"];
/// Doc comments, re-exports, a type alias or two — past that the root is holding logic.
const DEFAULT_MAX_ITEMS: usize = 3;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct CrateRootLogicConfig {
    /// File names treated as a crate root. Added to the built-in `lib.rs`.
    #[serde(default)]
    roots: Vec<String>,

    /// How many `fn` / `impl` / type definitions a root may hold before it is holding
    /// logic. Items under `#[cfg(test)]` never count.
    #[serde(default = "default_max_items")]
    max_items: usize,

    /// Leave a root that must hold a `#[proc_macro*]` or `#[pymodule]` entry point.
    #[serde(default = "yes")]
    allow_entry_points: bool,
}

fn default_max_items() -> usize {
    DEFAULT_MAX_ITEMS
}

impl Default for CrateRootLogicConfig {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            max_items: DEFAULT_MAX_ITEMS,
            allow_entry_points: true,
        }
    }
}

impl CrateRootLogicConfig {
    pub fn is_root(&self, file_name: &str) -> bool {
        self.roots.iter().any(|r| r == file_name) || DEFAULT_ROOTS.contains(&file_name)
    }

    pub fn max_items(&self) -> usize {
        self.max_items
    }

    pub fn allow_entry_points(&self) -> bool {
        self.allow_entry_points
    }

    pub fn effective_roots(&self) -> Vec<String> {
        let mut names: Vec<String> = DEFAULT_ROOTS.iter().map(|s| (*s).to_string()).collect();
        names.extend(self.roots.iter().cloned());
        names.sort();
        names.dedup();
        names
    }
}

/// The declarations whose visibility is worth stating out loud. `Const` is off by
/// default — a public constant is usually as much of the API as the type it belongs to,
/// so listing it adds volume without adding a question — and `Use` because a re-export
/// is how a crate narrows what a module exposes, not a way of widening it.
const DEFAULT_VISIBILITY_KINDS: [VisibilityKind; 5] = [
    VisibilityKind::Type,
    VisibilityKind::Trait,
    VisibilityKind::Fn,
    VisibilityKind::Field,
    VisibilityKind::Mod,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VisibilityKind {
    /// `struct`, `enum`, `union`, and a `type` alias.
    Type,
    Trait,
    /// A free function or an inherent method.
    Fn,
    /// A named struct field, or a tuple field of a struct with more than one.
    Field,
    Mod,
    /// `const` and `static`.
    Const,
    /// A `pub use` re-export.
    Use,
}

impl VisibilityKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Type => "type",
            Self::Trait => "trait",
            Self::Fn => "fn",
            Self::Field => "field",
            Self::Mod => "mod",
            Self::Const => "const",
            Self::Use => "use",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct VisibilityConfig {
    /// Which `pub` declarations to list. Replaces the defaults rather than adding to
    /// them: the point of setting it is to ask about less, or about something else.
    #[serde(default = "default_visibility_kinds")]
    kinds: Vec<VisibilityKind>,

    /// Names whose public visibility is settled — a crate's deliberate entry points.
    #[serde(default)]
    allow_types: Vec<String>,

    #[serde(default = "yes")]
    skip_test_code: bool,
}

fn default_visibility_kinds() -> Vec<VisibilityKind> {
    DEFAULT_VISIBILITY_KINDS.to_vec()
}

impl Default for VisibilityConfig {
    fn default() -> Self {
        Self {
            kinds: default_visibility_kinds(),
            allow_types: Vec::new(),
            skip_test_code: true,
        }
    }
}

impl VisibilityConfig {
    pub fn lists(&self, kind: VisibilityKind) -> bool {
        self.kinds.contains(&kind)
    }

    pub fn is_exempt(&self, name: &str) -> bool {
        self.allow_types.iter().any(|t| t == name)
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }

    pub fn effective_kinds(&self) -> Vec<String> {
        self.kinds.iter().map(|k| k.as_str().to_string()).collect()
    }

    pub fn exempt_types(&self) -> Vec<String> {
        self.allow_types.clone()
    }
}

/// Macros whose job is to refuse. A wildcard arm reaching one of these is doing what a
/// catch-all should do, so there is nothing to ask about.
const DEFAULT_RAISING_MACROS: [&str; 6] = [
    "panic",
    "unreachable",
    "todo",
    "unimplemented",
    "bail",
    "abort",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct SilentWildcardConfig {
    /// Added to the built-in raising macros unless `replace-raising-macros` is set.
    #[serde(default)]
    raising_macros: Vec<String>,

    #[serde(default)]
    replace_raising_macros: bool,

    /// How many named variant arms a `match` must have before its wildcard is worth
    /// asking about. One named arm is `if let` written as a `match` -- the author never
    /// claimed to cover the space -- so the floor is two.
    #[serde(default = "default_min_named_arms")]
    min_named_arms: usize,

    #[serde(default = "yes")]
    skip_test_code: bool,
}

fn default_min_named_arms() -> usize {
    2
}

impl Default for SilentWildcardConfig {
    fn default() -> Self {
        Self {
            raising_macros: Vec::new(),
            replace_raising_macros: false,
            min_named_arms: default_min_named_arms(),
            skip_test_code: true,
        }
    }
}

impl SilentWildcardConfig {
    pub fn is_raising_macro(&self, name: &str) -> bool {
        if self.raising_macros.iter().any(|m| m == name) {
            return true;
        }
        !self.replace_raising_macros && DEFAULT_RAISING_MACROS.contains(&name)
    }

    pub fn min_named_arms(&self) -> usize {
        self.min_named_arms
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }

    pub fn effective_raising_macros(&self) -> Vec<String> {
        let mut names: Vec<String> = if self.replace_raising_macros {
            Vec::new()
        } else {
            DEFAULT_RAISING_MACROS
                .iter()
                .map(|s| (*s).to_string())
                .collect()
        };
        names.extend(self.raising_macros.iter().cloned());
        names.sort();
        names.dedup();
        names
    }
}

/// Calls that can panic. `unwrap`/`expect` are the common pair; the macros abort outright
/// when a destructor runs during an unwind.
const DEFAULT_PANICKING: [&str; 7] = [
    "unwrap",
    "expect",
    "panic",
    "unreachable",
    "assert",
    "assert_eq",
    "assert_ne",
];

/// Calls that can wait. A sync `lock` is included because the thread it parks may be a
/// runtime worker; a project whose locks are never contended in `Drop` can drop it.
const DEFAULT_BLOCKING: [&str; 8] = [
    "block_on",
    "blocking_send",
    "blocking_recv",
    "blocking_lock",
    "lock",
    "join",
    "recv",
    "sleep",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct FragileDropConfig {
    /// Added to the built-ins unless the matching `replace-` flag is set.
    #[serde(default)]
    panicking: Vec<String>,
    #[serde(default)]
    replace_panicking: bool,
    #[serde(default)]
    blocking: Vec<String>,
    #[serde(default)]
    replace_blocking: bool,
    #[serde(default = "yes")]
    skip_test_code: bool,
}

impl Default for FragileDropConfig {
    fn default() -> Self {
        Self {
            panicking: Vec::new(),
            replace_panicking: false,
            blocking: Vec::new(),
            replace_blocking: false,
            skip_test_code: true,
        }
    }
}

impl FragileDropConfig {
    pub fn is_panicking(&self, name: &str) -> bool {
        self.panicking.iter().any(|m| m == name)
            || (!self.replace_panicking && DEFAULT_PANICKING.contains(&name))
    }

    pub fn is_blocking(&self, name: &str) -> bool {
        self.blocking.iter().any(|m| m == name)
            || (!self.replace_blocking && DEFAULT_BLOCKING.contains(&name))
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }

    pub fn effective_panicking(&self) -> Vec<String> {
        merge(&self.panicking, &DEFAULT_PANICKING, self.replace_panicking)
    }

    pub fn effective_blocking(&self) -> Vec<String> {
        merge(&self.blocking, &DEFAULT_BLOCKING, self.replace_blocking)
    }
}

// Every caller passes a named `replace_*` field, so each call site already says
// what the bool chooses.
// brollian:allow(flag-argument)
fn merge(extra: &[String], defaults: &[&str], replace: bool) -> Vec<String> {
    let mut names: Vec<String> = if replace {
        Vec::new()
    } else {
        defaults.iter().map(|s| (*s).to_string()).collect()
    };
    names.extend(extra.iter().cloned());
    names.sort();
    names.dedup();
    names
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct LogOnlyArmConfig {
    /// How many arms a `match` may have and still be "fairly trivial". Past two, the
    /// `match` is carrying real structure and replacing it with a combinator plus a
    /// check stops being a simplification.
    #[serde(default = "default_max_arms")]
    max_arms: usize,

    #[serde(default = "yes")]
    skip_test_code: bool,
}

fn default_max_arms() -> usize {
    2
}

impl Default for LogOnlyArmConfig {
    fn default() -> Self {
        Self {
            max_arms: default_max_arms(),
            skip_test_code: true,
        }
    }
}

impl LogOnlyArmConfig {
    pub fn max_arms(&self) -> usize {
        self.max_arms
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PreferIteratorsConfig {
    /// A test builds lists this way on purpose, so the question is not worth asking
    /// there by default.
    #[serde(default = "yes")]
    skip_test_code: bool,
}

impl Default for PreferIteratorsConfig {
    fn default() -> Self {
        Self {
            skip_test_code: true,
        }
    }
}

impl PreferIteratorsConfig {
    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }
}

/// The ceiling on a readable chain. At 4 a project's everyday 3–4 link chains stay
/// quiet; 5 is five unnamed stages in one expression.
const DEFAULT_MAX_CHAIN: usize = 4;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct CombinatorChainConfig {
    /// How many method-call links a chain may have before its stages should get
    /// names.
    #[serde(default = "default_max_chain")]
    max_chain: usize,

    /// A test spells its setup out inline, so the question is not worth asking
    /// there by default.
    #[serde(default = "yes")]
    skip_test_code: bool,
}

fn default_max_chain() -> usize {
    DEFAULT_MAX_CHAIN
}

impl Default for CombinatorChainConfig {
    fn default() -> Self {
        Self {
            max_chain: DEFAULT_MAX_CHAIN,
            skip_test_code: true,
        }
    }
}

impl CombinatorChainConfig {
    pub fn max_chain(&self) -> usize {
        self.max_chain
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }
}

/// Free functions whose name says "this starts concurrent work and returns the
/// handle to it". The built-in `spawn` covers `tokio::spawn`, `thread::spawn`, and
/// the plain spelling.
const DEFAULT_SPAWN_FUNCTIONS: [&str; 1] = ["spawn"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct DetachedSpawnConfig {
    /// Free-function names, matched on the last path segment. Added to the
    /// built-in `spawn` unless `replace-spawn-functions` is set.
    #[serde(default)]
    spawn_functions: Vec<String>,

    #[serde(default)]
    replace_spawn_functions: bool,

    /// A test detaches on purpose all the time; hold test code to the rule by
    /// turning this off.
    #[serde(default = "yes")]
    skip_test_code: bool,
}

impl Default for DetachedSpawnConfig {
    fn default() -> Self {
        Self {
            spawn_functions: Vec::new(),
            replace_spawn_functions: false,
            skip_test_code: true,
        }
    }
}

impl DetachedSpawnConfig {
    pub fn is_spawn_function(&self, name: &syn::Ident) -> bool {
        let name = name.to_string();
        if self.spawn_functions.iter().any(|f| *f == name) {
            return true;
        }
        !self.replace_spawn_functions && DEFAULT_SPAWN_FUNCTIONS.contains(&name.as_str())
    }

    pub fn effective_spawn_functions(&self) -> Vec<String> {
        merge(
            &self.spawn_functions,
            &DEFAULT_SPAWN_FUNCTIONS,
            self.replace_spawn_functions,
        )
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }
}

/// The setter idiom: the function's name ends in the thing, and the bool is its
/// value — `set_ssd(false)` reads; `snap(true)` does not.
const DEFAULT_SETTER_PREFIXES: [&str; 1] = ["set_"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct FlagArgumentConfig {
    /// Function-name prefixes that make a bare bool a value rather than a flag.
    /// Added to the built-in `set_` unless `replace-setter-prefixes` is set.
    #[serde(default)]
    setter_prefixes: Vec<String>,

    #[serde(default)]
    replace_setter_prefixes: bool,

    /// A test's helper signatures are not worth asking about by default.
    #[serde(default = "yes")]
    skip_test_code: bool,
}

impl Default for FlagArgumentConfig {
    fn default() -> Self {
        Self {
            setter_prefixes: Vec::new(),
            replace_setter_prefixes: false,
            skip_test_code: true,
        }
    }
}

impl FlagArgumentConfig {
    pub fn is_setter(&self, name: &syn::Ident) -> bool {
        let name = name.to_string();
        if !self.replace_setter_prefixes && name.starts_with("set_") {
            return true;
        }
        self.setter_prefixes
            .iter()
            .any(|prefix| name.starts_with(prefix.as_str()))
    }

    pub fn effective_setter_prefixes(&self) -> Vec<String> {
        merge(
            &self.setter_prefixes,
            &DEFAULT_SETTER_PREFIXES,
            self.replace_setter_prefixes,
        )
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }
}

/// Combinators whose closure argument is a conversion by definition. `map_err` is the
/// error-conversion call, and `?` applies `From` in its place.
const DEFAULT_COMBINATORS: [&str; 2] = ["map_err", "map"];

/// What separates a conversion from a projection in a function name. `fn effect(self) ->
/// Effect` is a projection -- an op *has* an effect -- and `From<Op> for Effect` would be
/// wrong; `as_host_location` converts.
const DEFAULT_CONVERSION_PREFIXES: [&str; 4] = ["to_", "into_", "as_", "from_"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct ConversionByMatchConfig {
    #[serde(default)]
    combinators: Vec<String>,
    #[serde(default)]
    replace_combinators: bool,
    #[serde(default)]
    conversion_prefixes: Vec<String>,
    #[serde(default)]
    replace_conversion_prefixes: bool,

    /// Arms a `match` needs before it is worth naming. One arm is not a `match`.
    #[serde(default = "default_min_arms")]
    min_arms: usize,

    #[serde(default = "yes")]
    skip_test_code: bool,
}

fn default_min_arms() -> usize {
    2
}

impl Default for ConversionByMatchConfig {
    fn default() -> Self {
        Self {
            combinators: Vec::new(),
            replace_combinators: false,
            conversion_prefixes: Vec::new(),
            replace_conversion_prefixes: false,
            min_arms: default_min_arms(),
            skip_test_code: true,
        }
    }
}

impl ConversionByMatchConfig {
    pub fn is_combinator(&self, name: &str) -> bool {
        self.combinators.iter().any(|c| c == name)
            || (!self.replace_combinators && DEFAULT_COMBINATORS.contains(&name))
    }

    pub fn is_conversion_name(&self, name: &str) -> bool {
        // A bare `from` is the trait method itself: it only reaches here when the
        // enclosing impl is not a conversion impl, which is a free function doing a
        // conversion by hand.
        name == "from"
            || self
                .effective_conversion_prefixes()
                .iter()
                .any(|p| name.starts_with(p.as_str()))
    }

    pub fn min_arms(&self) -> usize {
        self.min_arms
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }

    pub fn effective_combinators(&self) -> Vec<String> {
        merge(
            &self.combinators,
            &DEFAULT_COMBINATORS,
            self.replace_combinators,
        )
    }

    pub fn effective_conversion_prefixes(&self) -> Vec<String> {
        merge(
            &self.conversion_prefixes,
            &DEFAULT_CONVERSION_PREFIXES,
            self.replace_conversion_prefixes,
        )
    }
}

/// Methods that add to a list being built. Deliberately not `insert` or `append`: those
/// are as often a pre-existing map or buffer being mutated -- a storage tier taking an
/// entry -- as a partition output, and the receiver's name cannot tell the two apart. A
/// project that partitions into sets adds `insert` back.
const DEFAULT_COLLECTION_METHODS: [&str; 3] = ["push", "push_str", "extend"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PreferPartitionConfig {
    #[serde(default)]
    collection_methods: Vec<String>,
    #[serde(default)]
    replace_collection_methods: bool,
    #[serde(default = "yes")]
    skip_test_code: bool,
}

impl Default for PreferPartitionConfig {
    fn default() -> Self {
        Self {
            collection_methods: Vec::new(),
            replace_collection_methods: false,
            skip_test_code: true,
        }
    }
}

impl PreferPartitionConfig {
    pub fn is_collection_method(&self, name: &str) -> bool {
        self.collection_methods.iter().any(|m| m == name)
            || (!self.replace_collection_methods && DEFAULT_COLLECTION_METHODS.contains(&name))
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }

    pub fn effective_collection_methods(&self) -> Vec<String> {
        merge(
            &self.collection_methods,
            &DEFAULT_COLLECTION_METHODS,
            self.replace_collection_methods,
        )
    }
}

/// Words that modify a field rather than name a thing: `max_retries` and
/// `max_connections` share a word, not a struct.
const DEFAULT_QUALIFIERS: [&str; 13] = [
    "max", "min", "num", "is", "has", "default", "total", "first", "last", "next", "use", "enable",
    "allow",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PrefixedFieldsConfig {
    /// Fields a mixed group needs before it is worth asking about.
    #[serde(default = "default_min_prefixed_fields")]
    min_fields: usize,

    /// Fields an all-`Option` group needs. Lower, because optional fields that move
    /// together are where a half-set state hides.
    #[serde(default = "default_min_optional_fields")]
    min_optional_fields: usize,

    /// Prefixes that qualify rather than name. Added to the built-ins unless
    /// `replace-qualifiers` is set.
    #[serde(default)]
    qualifiers: Vec<String>,

    #[serde(default)]
    replace_qualifiers: bool,

    /// Struct names to leave alone, for a flat shape that is deliberate — a wire format.
    #[serde(default)]
    allow_types: Vec<String>,

    #[serde(default = "yes")]
    skip_test_code: bool,
}

fn default_min_prefixed_fields() -> usize {
    3
}

fn default_min_optional_fields() -> usize {
    2
}

impl Default for PrefixedFieldsConfig {
    fn default() -> Self {
        Self {
            min_fields: default_min_prefixed_fields(),
            min_optional_fields: default_min_optional_fields(),
            qualifiers: Vec::new(),
            replace_qualifiers: false,
            allow_types: Vec::new(),
            skip_test_code: true,
        }
    }
}

impl PrefixedFieldsConfig {
    pub fn is_qualifier(&self, prefix: &str) -> bool {
        self.qualifiers.iter().any(|q| q == prefix)
            || (!self.replace_qualifiers && DEFAULT_QUALIFIERS.contains(&prefix))
    }

    pub fn is_exempt(&self, type_name: &str) -> bool {
        self.allow_types.iter().any(|t| t == type_name)
    }

    pub fn min_fields(&self) -> usize {
        self.min_fields
    }

    pub fn min_optional_fields(&self) -> usize {
        self.min_optional_fields
    }

    pub fn skip_test_code(&self) -> bool {
        self.skip_test_code
    }

    pub fn effective_qualifiers(&self) -> Vec<String> {
        merge(
            &self.qualifiers,
            &DEFAULT_QUALIFIERS,
            self.replace_qualifiers,
        )
    }

    pub fn exempt_types(&self) -> &[String] {
        &self.allow_types
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }

    /// Nearest `brollian.toml` at or above `start`, as rustfmt and clippy resolve theirs.
    pub fn discover(start: &Path) -> Option<PathBuf> {
        let mut dir = if start.is_dir() {
            Some(start)
        } else {
            start.parent()
        };
        while let Some(current) = dir {
            let candidate = current.join(FILE_NAME);
            if candidate.is_file() {
                return Some(candidate);
            }
            dir = current.parent();
        }
        None
    }
}

#[cfg(test)]
#[path = "config_test.rs"]
mod tests;
