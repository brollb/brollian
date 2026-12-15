//! End-to-end guards for the behaviour that is not in any rule: which tier runs when,
//! and what reaches the exit code.
//!
//! The rules themselves are covered by `tests/ui`. What is covered here is the promise
//! the confirm tier makes — that it reports without gating — which is a property of the
//! binary rather than of any rule, and is the whole reason the tier exists.
//!
//! Every assertion on an exit code is paired with one on the output. A run that reported
//! nothing also exits 0, so without that pairing these would pass just as happily
//! against a linter that had stopped working.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn brollian(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brollian"))
        .args(args)
        .output()
        .expect("running brollian")
}

fn ui(rule: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/ui")
        .join(rule)
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_confirm_finding_reports_without_failing_the_run() {
    let dir = ui("visibility");
    let output = brollian(&["--only", "visibility", dir.to_str().unwrap()]);
    let reported = stdout(&output);

    assert!(
        reported.contains("[visibility] (confirm)"),
        "expected confirm-tier findings, got:\n{reported}"
    );
    assert!(
        output.status.success(),
        "a confirm finding must not fail the run, but the exit code was {:?}",
        output.status.code()
    );
}

#[test]
fn a_deny_finding_fails_the_run() {
    let dir = ui("ignored-errors");
    let output = brollian(&["--only", "ignored-errors", dir.to_str().unwrap()]);
    let reported = stdout(&output);

    assert!(
        reported.contains("[ignored-errors]"),
        "expected deny-tier findings, got:\n{reported}"
    );
    assert!(
        !reported.contains("(confirm)"),
        "a deny finding is not marked as a question:\n{reported}"
    );
    assert_eq!(
        output.status.code(),
        Some(1),
        "a deny finding must fail the run"
    );
}

#[test]
fn mixing_tiers_leaves_the_exit_code_to_the_deny_findings_alone() {
    // Both halves matter, and they are the same run with one fixture removed. The
    // directory holds many confirm findings and exactly one deny finding — the newtype
    // whose public field `newtype-privacy` answers outright.
    let dir = ui("visibility");
    let both = brollian(&["--confirm", dir.to_str().unwrap()]);
    let reported = stdout(&both);

    assert!(
        reported.contains("(confirm)") && reported.contains("[newtype-privacy]"),
        "this fixture set should produce both tiers, got:\n{reported}"
    );
    assert_eq!(
        both.status.code(),
        Some(1),
        "the one deny finding decides the exit code, whatever the questions say"
    );
    let summary = stderr(&both);
    assert!(
        summary.contains("1 finding(s)") && summary.contains("to confirm"),
        "defects and questions are counted separately:\n{summary}"
    );

    // The same run against a fixture with no deny finding: now only questions remain,
    // and the run is green.
    let questions_only = brollian(&[
        "--confirm",
        dir.join("pub_type_and_fields.rs").to_str().unwrap(),
    ]);
    assert!(
        stdout(&questions_only).contains("(confirm)"),
        "expected questions here, got:\n{}",
        stdout(&questions_only)
    );
    assert!(
        questions_only.status.success(),
        "a run whose only findings are questions must stay green; stderr:\n{}",
        stderr(&questions_only)
    );
}

#[test]
fn the_confirm_tier_is_off_unless_asked_for() {
    let dir = ui("visibility");
    let output = brollian(&[dir.to_str().unwrap()]);

    // The rule tag, not the bare word: every path in this fixture set contains
    // "visibility", so matching that would pass against any output at all.
    assert!(
        !stdout(&output).contains("[visibility]"),
        "a default run reports defects only:\n{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("[newtype-privacy]"),
        "the deny rules still run, so this is not passing by reporting nothing:\n{}",
        stdout(&output)
    );
}

#[test]
fn naming_a_confirm_rule_is_asking_for_it() {
    // `--only <rule>` is an explicit choice, so it does not also need `--confirm`.
    let dir = ui("visibility");
    let output = brollian(&["--only", "visibility", dir.to_str().unwrap()]);

    assert!(
        stdout(&output).contains("[visibility]"),
        "naming a confirm rule should run it:\n{}",
        stdout(&output)
    );
}

#[test]
fn the_listing_says_which_tier_a_rule_is_in() {
    let output = brollian(&["--list"]);
    let listed = stdout(&output);

    assert!(
        listed.contains("visibility") && listed.contains("confirm"),
        "--list must show the tier:\n{listed}"
    );
    assert!(
        listed.contains("ignored-errors") && listed.contains("deny"),
        "--list must show the tier:\n{listed}"
    );
}

#[test]
fn no_fail_keeps_a_deny_finding_from_failing_the_run() {
    let dir = ui("ignored-errors");
    let output = brollian(&[
        "--no-fail",
        "--only",
        "ignored-errors",
        dir.to_str().unwrap(),
    ]);

    assert!(
        stdout(&output).contains("[ignored-errors]"),
        "--no-fail reports, it does not silence:\n{}",
        stdout(&output)
    );
    assert!(output.status.success(), "--no-fail must exit 0");
}

/// `--diff` is the difference between an inventory and a review, so what it filters out
/// matters as much as what it keeps. A real repository is cheaper to be sure about than
/// a hand-built patch, and the hunk parsing itself is unit-tested in `src/diff.rs`.
#[test]
fn diff_reports_only_on_the_lines_a_change_added() {
    let repo = scratch_repo("diff-added-lines");
    let file = repo.join("src.rs");

    write(
        &file,
        "pub struct Existing {\n    pub already_here: u64,\n}\n",
    );
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["add", "-A"]);
    commit(&repo, "base");

    write(
        &file,
        "pub struct Existing {\n    pub already_here: u64,\n}\n\npub struct Added {\n    pub brand_new: u64,\n}\n",
    );

    let output = brollian(&[
        "--only",
        "visibility",
        "--diff",
        "HEAD",
        file.to_str().unwrap(),
    ]);
    let reported = stdout(&output);

    assert!(
        reported.contains("`Added`") && reported.contains("brand_new"),
        "the added declarations must be reported:\n{reported}"
    );
    assert!(
        !reported.contains("`Existing`") && !reported.contains("already_here"),
        "an untouched declaration is not something this change is adding:\n{reported}"
    );

    // Without `--diff` the same file reports all four: the filter is doing the work, not
    // some accident of the fixture.
    let unscoped = stdout(&brollian(&["--only", "visibility", file.to_str().unwrap()]));
    assert!(
        unscoped.contains("`Existing`") && unscoped.contains("already_here"),
        "unscoped, every declaration is listed:\n{unscoped}"
    );

    std::fs::remove_dir_all(&repo).ok();
}

/// `pseudo-builder` reports a type once, at its first setter. A change that adds a second
/// setter adds to that finding without touching its line, so `--diff` must still see it —
/// a change adding `with_connect_budget` beside `with_response_timeout` once reported
/// nothing.
#[test]
fn diff_reports_a_grouped_finding_at_the_member_a_change_added() {
    let base = "\
struct Client {
    timeout: u64,
    budget: u64,
}

impl Client {
    fn new() -> Self {
        Self { timeout: 0, budget: 0 }
    }

    fn with_timeout(mut self, timeout: u64) -> Self {
        self.timeout = timeout;
        self
    }
}
";
    let changed = "\
struct Client {
    timeout: u64,
    budget: u64,
}

impl Client {
    fn new() -> Self {
        Self { timeout: 0, budget: 0 }
    }

    fn with_timeout(mut self, timeout: u64) -> Self {
        self.timeout = timeout;
        self
    }

    fn with_budget(mut self, budget: u64) -> Self {
        self.budget = budget;
        self
    }
}
";
    let (reported, unscoped) =
        diff_after("grouped-setter", "src.rs", "pseudo-builder", base, changed);

    assert!(
        reported.contains(":16:8: [pseudo-builder]") && reported.contains("`Client::with_budget`"),
        "the added setter must be reported, at its own line:\n{reported}"
    );
    // Unscoped, the one finding sits at the pre-existing setter: that is what makes this
    // a grouped finding whose new member is not its anchor.
    assert!(
        unscoped.contains(":11:8: [pseudo-builder]") && unscoped.contains("(and 1 other)"),
        "unscoped, the type reports once at its first setter:\n{unscoped}"
    );
}

/// The other rules that report one finding for several items, each grown by a change
/// that leaves the first item untouched.
#[test]
fn diff_reports_a_flag_added_to_a_signature_that_had_one() {
    let base = "fn snap(\n    to_grid: bool,\n) {}\n";
    let changed = "fn snap(\n    to_grid: bool,\n    show_guides: bool,\n) {}\n";
    let (reported, unscoped) = diff_after("grouped-flag", "src.rs", "flag-argument", base, changed);

    assert!(
        reported.contains(":3:5: [flag-argument]"),
        "the added flag must be reported, at its own line:\n{reported}"
    );
    assert!(
        unscoped.contains(":2:5: [flag-argument]") && !unscoped.contains(":3:5:"),
        "unscoped, the signature reports once at its first flag:\n{unscoped}"
    );
}

#[test]
fn diff_reports_an_item_added_to_a_crate_root_already_over_the_limit() {
    let base = "fn one() {}\nfn two() {}\nfn three() {}\nfn four() {}\n";
    let changed = "fn one() {}\nfn two() {}\nfn three() {}\nfn four() {}\nfn five() {}\n";
    let (reported, unscoped) =
        diff_after("grouped-root", "lib.rs", "crate-root-logic", base, changed);

    assert!(
        reported.contains(":5:4: [crate-root-logic]") && reported.contains("defines 5 items"),
        "the added item must be reported, at its own line:\n{reported}"
    );
    assert!(
        unscoped.contains(":1:4: [crate-root-logic]"),
        "unscoped, the root reports once at its first item:\n{unscoped}"
    );
}

#[test]
fn diff_reports_a_hazard_added_to_a_drop_that_had_one() {
    let base = "\
impl Drop for Guard {
    fn drop(&mut self) {
        self.first.take().unwrap();
    }
}
";
    let changed = "\
impl Drop for Guard {
    fn drop(&mut self) {
        self.first.take().unwrap();
        self.second.take().expect(\"held until drop\");
    }
}
";
    let (reported, unscoped) = diff_after("grouped-drop", "src.rs", "fragile-drop", base, changed);

    assert!(
        reported.contains(":4:28: [fragile-drop]") && reported.contains("(`expect`)"),
        "the added panicking call must be reported, at its own line:\n{reported}"
    );
    assert!(
        unscoped.contains(":3:27: [fragile-drop]") && !unscoped.contains(":4:28:"),
        "unscoped, the `Drop` reports once at its first panicking call:\n{unscoped}"
    );
}

#[test]
fn diff_reports_a_field_that_makes_a_prefix_a_group() {
    let base =
        "struct Marker {\n    version: u32,\n    pod_uid: String,\n    pod_name: String,\n}\n";
    let changed = "struct Marker {\n    version: u32,\n    pod_uid: String,\n    pod_name: String,\n    pod_namespace: String,\n}\n";
    let (reported, unscoped) =
        diff_after("grouped-prefix", "src.rs", "prefixed-fields", base, changed);

    assert!(
        reported.contains(":5:5: [prefixed-fields]") && reported.contains("3 fields"),
        "the field that crossed the floor must be reported, at its own line:\n{reported}"
    );
    assert!(
        unscoped.contains(":3:5: [prefixed-fields]") && !unscoped.contains(":5:5:"),
        "unscoped, the group reports once at its first field:\n{unscoped}"
    );
}

/// Commit `base` as `name` in a scratch repository, rewrite it to `changed`, and return
/// what `rule` reports under `--diff HEAD` and then unscoped.
fn diff_after(case: &str, name: &str, rule: &str, base: &str, changed: &str) -> (String, String) {
    let repo = scratch_repo(&format!("diff-{case}"));
    let file = repo.join(name);

    write(&file, base);
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["add", "-A"]);
    commit(&repo, "base");
    write(&file, changed);

    // The directory, not the file: `crate-root-logic` reads the name relative to it.
    let path = repo.to_str().unwrap();
    let reported = stdout(&brollian(&["--only", rule, "--diff", "HEAD", path]));
    let unscoped = stdout(&brollian(&["--only", rule, path]));

    std::fs::remove_dir_all(&repo).ok();
    (reported, unscoped)
}

#[test]
fn diff_against_an_unchanged_tree_reports_nothing() {
    let repo = scratch_repo("diff-no-changes");
    let file = repo.join("src.rs");

    write(&file, "pub struct Settled {\n    pub field: u64,\n}\n");
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["add", "-A"]);
    commit(&repo, "base");

    let output = brollian(&[
        "--only",
        "visibility",
        "--diff",
        "HEAD",
        file.to_str().unwrap(),
    ]);

    assert!(
        stdout(&output).trim().is_empty(),
        "nothing was added, so nothing is new:\n{}",
        stdout(&output)
    );
    assert!(output.status.success());
}

fn scratch_repo(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("brollian-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("creating the scratch repository");
    dir
}

fn write(path: &Path, contents: &str) {
    std::fs::write(path, contents).expect("writing the fixture");
}

fn git(repo: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(repo)
        .args(args)
        .output()
        .expect("running git");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Identity on the command line, so the test does not depend on the machine's git config.
fn commit(repo: &Path, message: &str) {
    git(
        repo,
        &[
            "-c",
            "user.email=brollian@example.invalid",
            "-c",
            "user.name=brollian",
            "commit",
            "--quiet",
            "-m",
            message,
        ],
    );
}
