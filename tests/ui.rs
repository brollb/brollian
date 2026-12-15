//! File-based UI tests, in the shape rustc and clippy use.
//!
//! Each case under `tests/ui/<rule>/` is a small Rust snippet with its expectation
//! annotated beside the code it is about, so a reviewer reads both at once:
//!
//! ```ignore
//! if let Err(e) = remove_file(&path) {
//!     //~^ ignored-errors
//!     warn!(error = %e, "failed to unlink");
//! }
//! ```
//!
//! `//~ rule` marks a finding on that same line, `//~^ rule` one line above, `//~^^` two,
//! and so on. Add `: substring` to assert part of the message. A file with no annotations
//! asserts **no** findings — that is how a negative case is written.
//!
//! Every **deny-tier** rule runs against every case regardless of which directory it is
//! in, so a fixture for one rule that trips another is a failure rather than a silent
//! pass. A confirm-tier rule runs only against its own directory: it reports on ordinary
//! correct code by design, so it firing on another rule's fixture says nothing.
//!
//! A case that needs settings gets a sibling `<case>.toml`, which is an ordinary
//! `brollian.toml`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use brollian::config::Config;
use brollian::rules::{self, Level};

/// One `//~` annotation: the line it points at, the rule, and an optional message probe.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Expectation {
    line: usize,
    rule: String,
    message_contains: Option<String>,
}

/// What a rule actually reported.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Actual {
    line: usize,
    rule: String,
    message: String,
}

#[test]
fn ui() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/ui");
    let cases = collect_cases(&root);
    assert!(!cases.is_empty(), "no cases found under {}", root.display());

    let mut report = String::new();
    let mut failed = 0usize;
    for case in &cases {
        if let Err(problem) = run_case(case, &root) {
            failed += 1;
            let name = case.strip_prefix(&root).unwrap_or(case).display();
            let _ = write!(report, "\n--- {name} ---\n{problem}");
        }
    }

    assert!(
        failed == 0,
        "{failed} of {} ui case(s) failed:\n{report}",
        cases.len()
    );
}

fn collect_cases(root: &Path) -> Vec<PathBuf> {
    let mut cases = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                cases.push(path);
            }
        }
    }
    cases.sort();
    cases
}

fn run_case(path: &Path, root: &Path) -> Result<(), String> {
    let source = std::fs::read_to_string(path).map_err(|e| format!("reading: {e}"))?;
    let config = load_case_config(path)?;

    let parsed =
        syn::parse_file(&source).map_err(|e| format!("the snippet does not parse as Rust: {e}"))?;

    // A rule that reads the path must see the case's own name, not where the suite
    // happens to live: every case is under `tests/`, which would read as test code.
    let seen_as = path
        .strip_prefix(root)
        .ok()
        .and_then(|rel| rel.iter().skip(1).collect::<PathBuf>().into())
        .unwrap_or_else(|| PathBuf::from(path.file_name().unwrap_or_default()));

    let own_directory = path
        .strip_prefix(root)
        .ok()
        .and_then(|rel| rel.components().next())
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .unwrap_or_default();

    let mut actual: Vec<Actual> = rules::all()
        .iter()
        .filter(|rule| rule.level() == Level::Deny || rule.id() == own_directory)
        .flat_map(|rule| rule.check(&parsed, &seen_as, &config))
        .filter(|f| !rules::is_suppressed(&source, f))
        .map(|f| Actual {
            line: f.line,
            rule: f.rule.to_string(),
            message: f.message,
        })
        .collect();
    actual.sort();

    let expected = parse_expectations(&source);
    compare(&expected, &actual)
}

/// A sibling `<case>.toml`, else the defaults.
fn load_case_config(case: &Path) -> Result<Config, String> {
    let toml_path = case.with_extension("toml");
    if !toml_path.is_file() {
        return Ok(Config::default());
    }
    Config::load(&toml_path).map_err(|e| format!("reading {}: {e:#}", toml_path.display()))
}

fn parse_expectations(source: &str) -> Vec<Expectation> {
    let mut expectations = Vec::new();
    for (index, text) in source.lines().enumerate() {
        let Some(rest) = text.split("//~").nth(1) else {
            continue;
        };
        let carets = rest.chars().take_while(|c| *c == '^').count();
        let body = rest[carets..].trim();
        if body.is_empty() {
            continue;
        }
        let (rule, message_contains) = match body.split_once(':') {
            Some((rule, probe)) => (rule.trim(), Some(probe.trim().to_string())),
            None => (body, None),
        };
        // `//~` is the line itself, `//~^` the one above it.
        let line = (index + 1).saturating_sub(carets);
        expectations.push(Expectation {
            line,
            rule: rule.to_string(),
            message_contains,
        });
    }
    expectations.sort();
    expectations
}

fn compare(expected: &[Expectation], actual: &[Actual]) -> Result<(), String> {
    let mut problems = String::new();

    let actual_keys: BTreeSet<(usize, &str)> =
        actual.iter().map(|a| (a.line, a.rule.as_str())).collect();
    let expected_keys: BTreeSet<(usize, &str)> =
        expected.iter().map(|e| (e.line, e.rule.as_str())).collect();

    for want in expected {
        if !actual_keys.contains(&(want.line, want.rule.as_str())) {
            let _ = writeln!(
                problems,
                "  expected `{}` at line {}, but nothing was reported there",
                want.rule, want.line
            );
            continue;
        }
        let Some(probe) = &want.message_contains else {
            continue;
        };
        let matched = actual
            .iter()
            .filter(|a| a.line == want.line && a.rule == want.rule)
            .any(|a| a.message.contains(probe.as_str()));
        if !matched {
            let got: Vec<&str> = actual
                .iter()
                .filter(|a| a.line == want.line && a.rule == want.rule)
                .map(|a| a.message.as_str())
                .collect();
            let _ = writeln!(
                problems,
                "  line {}: message does not contain {probe:?}\n    got: {got:?}",
                want.line
            );
        }
    }

    for got in actual {
        if !expected_keys.contains(&(got.line, got.rule.as_str())) {
            let _ = writeln!(
                problems,
                "  unexpected `{}` at line {}: {}\n    annotate it with `//~` or fix the rule",
                got.rule, got.line, got.message
            );
        }
    }

    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

/// The harness has to be trustworthy before the cases are, so it checks itself.
#[cfg(test)]
mod harness {
    use super::*;

    #[test]
    fn caret_count_selects_the_target_line() {
        let src = "a\nb\nc //~^^ some-rule\n";
        let found = parse_expectations(src);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 1, "two carets points two lines up");
        assert_eq!(found[0].rule, "some-rule");
        assert!(found[0].message_contains.is_none());
    }

    #[test]
    fn no_caret_is_the_line_itself() {
        let found = parse_expectations("x //~ some-rule\n");
        assert_eq!(found[0].line, 1);
    }

    #[test]
    fn a_message_probe_is_split_off() {
        let found = parse_expectations("x //~ some-rule: commit to a dedicated\n");
        assert_eq!(found[0].rule, "some-rule");
        assert_eq!(
            found[0].message_contains.as_deref(),
            Some("commit to a dedicated")
        );
    }

    #[test]
    fn a_missing_finding_is_reported() {
        let expected = vec![Expectation {
            line: 4,
            rule: "ignored-errors".to_string(),
            message_contains: None,
        }];
        let problem = compare(&expected, &[]).expect_err("should fail");
        assert!(
            problem.contains("expected `ignored-errors` at line 4"),
            "got {problem}"
        );
    }

    #[test]
    fn an_unannotated_finding_is_reported() {
        let actual = vec![Actual {
            line: 7,
            rule: "pseudo-builder".to_string(),
            message: "…".to_string(),
        }];
        let problem = compare(&[], &actual).expect_err("should fail");
        assert!(
            problem.contains("unexpected `pseudo-builder` at line 7"),
            "got {problem}"
        );
    }

    #[test]
    fn a_wrong_message_is_reported_even_when_the_line_matches() {
        let expected = vec![Expectation {
            line: 1,
            rule: "r".to_string(),
            message_contains: Some("expected text".to_string()),
        }];
        let actual = vec![Actual {
            line: 1,
            rule: "r".to_string(),
            message: "something else".to_string(),
        }];
        let problem = compare(&expected, &actual).expect_err("should fail");
        assert!(problem.contains("does not contain"), "got {problem}");
    }
}
