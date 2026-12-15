//! The lines a change added, so a rule can be asked about those alone.
//!
//! A confirm-tier rule reports on correct code by design — every `pub` in a file, not
//! just the new ones — so on an existing tree it answers a question nobody asked. What
//! makes it useful is the diff: of the `pub` declarations in these files, which ones is
//! this change adding? That is a property of the revision range, not of the AST, so it
//! is applied as a filter over findings rather than pushed into the rules.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

/// Added line numbers, per absolute file path.
pub struct AddedLines {
    by_file: BTreeMap<PathBuf, BTreeSet<usize>>,
}

impl AddedLines {
    /// Lines added relative to `base`, for the repository containing `within`.
    ///
    /// `base` is passed to git as written, so `master`, `HEAD~3` and `origin/main...` all
    /// work. The two-dot form compares against the tip; three-dot against the merge base,
    /// which is what a pull request shows.
    pub fn since(base: &str, within: &Path) -> Result<Self> {
        let dir = if within.is_dir() {
            within.to_path_buf()
        } else {
            within.parent().unwrap_or(Path::new(".")).to_path_buf()
        };
        let root = run(&dir, &["rev-parse", "--show-toplevel"])?;
        let root = PathBuf::from(root.trim());
        // Zero context: a hunk then covers exactly the changed lines, with no unchanged
        // neighbours that would widen it.
        let patch = run(&dir, &["diff", "--unified=0", base, "--"])?;
        Ok(Self {
            by_file: parse(&patch, &root),
        })
    }

    /// Whether `line` in `file` is one the change added. A file the diff never mentions
    /// has nothing added, so nothing in it is new.
    pub fn contains(&self, file: &Path, line: usize) -> bool {
        let key = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
        self.by_file
            .get(&key)
            .is_some_and(|lines| lines.contains(&line))
    }

    pub fn files(&self) -> usize {
        self.by_file.len()
    }
}

fn run(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .with_context(|| format!("running git {}", args.join(" ")))?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Read `+++ b/<path>` for the file and `@@ -a,b +c,d @@` for its added lines.
fn parse(patch: &str, root: &Path) -> BTreeMap<PathBuf, BTreeSet<usize>> {
    let mut by_file: BTreeMap<PathBuf, BTreeSet<usize>> = BTreeMap::new();
    let mut current: Option<PathBuf> = None;
    for line in patch.lines() {
        if let Some(rest) = line.strip_prefix("+++ ") {
            // `/dev/null` is a deletion: there is no post-image to report findings in.
            current = rest
                .strip_prefix("b/")
                .map(|p| root.join(p))
                .map(|p| p.canonicalize().unwrap_or(p));
            continue;
        }
        let Some(rest) = line.strip_prefix("@@ ") else {
            continue;
        };
        let Some(file) = current.clone() else {
            continue;
        };
        // `@@ -a,b +c,d @@` — only the post-image side says which lines now exist.
        let Some(plus) = rest.split_whitespace().find(|t| t.starts_with('+')) else {
            continue;
        };
        let spec = &plus[1..];
        let (start, count): (usize, usize) = match spec.split_once(',') {
            Some((s, c)) => (s.parse().unwrap_or(0), c.parse().unwrap_or(0)),
            // A hunk with no count covers exactly one line.
            None => (spec.parse().unwrap_or(0), 1usize),
        };
        if start == 0 {
            continue;
        }
        by_file
            .entry(file)
            .or_default()
            .extend(start..start.saturating_add(count));
    }
    by_file
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATCH: &str = "\
diff --git a/src/one.rs b/src/one.rs
--- a/src/one.rs
+++ b/src/one.rs
@@ -3,0 +4,2 @@ impl Store {
+    pub fn drain(&self) {}
+
@@ -20 +21 @@
-    fn old(&self) {}
+    pub fn renamed(&self) {}
diff --git a/src/gone.rs b/src/gone.rs
--- a/src/gone.rs
+++ /dev/null
@@ -1,4 +0,0 @@
";

    #[test]
    fn reads_added_lines_per_hunk() {
        let map = parse(PATCH, Path::new("/repo"));
        let added = map.get(Path::new("/repo/src/one.rs")).unwrap();
        assert_eq!(
            added.iter().copied().collect::<Vec<_>>(),
            vec![4, 5, 21],
            "a `+c,d` hunk covers d lines from c, and a bare `+c` covers one"
        );
    }

    #[test]
    fn a_deleted_file_has_no_added_lines() {
        let map = parse(PATCH, Path::new("/repo"));
        assert!(
            !map.keys().any(|p| p.ends_with("gone.rs")),
            "a file whose post-image is /dev/null cannot hold a finding"
        );
    }

    #[test]
    fn a_zero_count_hunk_adds_nothing() {
        let map = parse("+++ b/x.rs\n@@ -1,2 +0,0 @@\n", Path::new("/repo"));
        assert!(map
            .get(Path::new("/repo/x.rs"))
            .is_none_or(BTreeSet::is_empty));
    }
}
