//! brollian — Rust lints for review comments clippy does not cover.
//!
//! Every rule here exists because it was written by hand in review often enough to be
//! worth mechanizing, and because no clippy lint implements it. Several clippy lints
//! that look like they would are documented in the README as rejected, with the reason.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;
use walkdir::WalkDir;

use brollian::config::Config;
use brollian::diff::AddedLines;
use brollian::rules::{self, is_suppressed, relative, Finding, Level, Rule};

#[derive(Parser)]
#[command(
    name = "brollian",
    about = "Rust lints for review comments clippy does not cover"
)]
struct Cli {
    /// Files or directories to check. A directory is walked for `*.rs`.
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,

    /// Only run these rules (comma-separated). Default: all.
    #[arg(long, value_delimiter = ',')]
    only: Vec<String>,

    /// List the available rules and exit.
    #[arg(long)]
    list: bool,

    /// Use this `brollian.toml` instead of searching upward from the first path.
    #[arg(long)]
    config: Option<PathBuf>,

    /// Print the settings in effect (and where they came from) and exit.
    #[arg(long)]
    print_config: bool,

    /// Report findings but exit 0. For a first look at an unprepared tree.
    #[arg(long)]
    no_fail: bool,

    /// Also run the confirm-tier rules, which ask about a decision rather than report a
    /// defect. They never affect the exit code — this is for reading a diff, not for CI.
    #[arg(long)]
    confirm: bool,

    /// Only report on lines this change added, against a git revision: `--diff master`,
    /// or `--diff origin/master...` for what a pull request shows.
    #[arg(long, value_name = "REV")]
    diff: Option<String>,
}

fn main() -> ExitCode {
    match run() {
        Ok(found) if found && !no_fail() => ExitCode::FAILURE,
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("brollian: {error:#}");
            ExitCode::FAILURE
        }
    }
}

// `run` already parsed the flag; re-reading it here keeps `main` a one-liner.
fn no_fail() -> bool {
    std::env::args().any(|a| a == "--no-fail")
}

fn run() -> Result<bool> {
    let cli = Cli::parse();
    let rules = rules::all();

    if cli.list {
        for rule in &rules {
            let tier = match rule.level() {
                Level::Deny => "deny   ",
                Level::Confirm => "confirm",
            };
            println!("{:<18} {tier}  {}", rule.id(), rule.describe());
        }
        return Ok(false);
    }

    // Naming a rule is the intent to run it, whatever tier it is in; otherwise the
    // confirm tier is opt-in, because its findings are questions and a default run
    // should only report defects.
    let selected: Vec<&Box<dyn Rule>> = if cli.only.is_empty() {
        rules
            .iter()
            .filter(|r| cli.confirm || r.level() == Level::Deny)
            .collect()
    } else {
        rules
            .iter()
            .filter(|r| cli.only.iter().any(|s| s == r.id()))
            .collect()
    };
    if selected.is_empty() {
        anyhow::bail!(
            "no rule matched --only; `brollian --list` shows the {} available",
            rules.len()
        );
    }

    let (config, source) = load_config(&cli)?;
    if cli.print_config {
        println!("config: {source}");
        let ie = &config.ignored_errors;
        println!("\n[ignored-errors]");
        println!("  reporting macros : {}", ie.effective_macros().join(", "));
        let methods = ie.effective_methods();
        println!(
            "  reporting methods: {}",
            if methods.is_empty() {
                "(none)".to_string()
            } else {
                methods.join(", ")
            }
        );
        let pb = &config.pseudo_builder;
        println!("\n[pseudo-builder]");
        println!(
            "  builder suffixes : {}",
            pb.effective_builder_suffixes().join(", ")
        );
        println!(
            "  constructors     : {}",
            pb.effective_constructors().join(", ")
        );
        println!("  skip test code   : {}", pb.skip_test_code());
        let exempt = pb.exempt_types();
        println!(
            "  exempt types     : {}",
            if exempt.is_empty() {
                "(none)".to_string()
            } else {
                exempt.join(", ")
            }
        );
        let en = &config.error_naming;
        println!("\n[error-naming]");
        println!("  require suffix   : {}", en.require_error_suffix());
        println!(
            "  min words        : {}",
            en.min_words()
                .map_or("(off)".to_string(), |n| n.to_string())
        );
        let en_exempt = en.exempt_types();
        println!(
            "  exempt types     : {}",
            if en_exempt.is_empty() {
                "(none)".to_string()
            } else {
                en_exempt.join(", ")
            }
        );
        let np = &config.newtype_privacy;
        println!("\n[newtype-privacy]");
        println!(
            "  extractor traits : {}",
            np.effective_extractor_traits().join(", ")
        );
        println!("  skip test code   : {}", np.skip_test_code());
        let np_exempt = np.exempt_types();
        println!(
            "  exempt types     : {}",
            if np_exempt.is_empty() {
                "(none)".to_string()
            } else {
                np_exempt.join(", ")
            }
        );
        let cr = &config.crate_root_logic;
        println!("\n[crate-root-logic]");
        println!("  roots            : {}", cr.effective_roots().join(", "));
        println!("  max items        : {}", cr.max_items());
        println!("  allow entry pts  : {}", cr.allow_entry_points());
        let vis = &config.visibility;
        println!("\n[visibility]  (confirm tier)");
        println!("  kinds            : {}", vis.effective_kinds().join(", "));
        println!("  skip test code   : {}", vis.skip_test_code());
        let vis_exempt = vis.exempt_types();
        println!(
            "  exempt names     : {}",
            if vis_exempt.is_empty() {
                "(none)".to_string()
            } else {
                vis_exempt.join(", ")
            }
        );
        let sw = &config.silent_wildcard;
        println!("\n[silent-wildcard]  (confirm tier)");
        println!(
            "  raising macros   : {}",
            sw.effective_raising_macros().join(", ")
        );
        println!("  min named arms   : {}", sw.min_named_arms());
        println!("  skip test code   : {}", sw.skip_test_code());
        let fd = &config.fragile_drop;
        println!("\n[fragile-drop]  (confirm tier)");
        println!(
            "  panicking calls  : {}",
            fd.effective_panicking().join(", ")
        );
        println!(
            "  blocking calls   : {}",
            fd.effective_blocking().join(", ")
        );
        println!("  skip test code   : {}", fd.skip_test_code());
        let la = &config.log_only_arm;
        println!("\n[log-only-arm]  (confirm tier)");
        println!("  max arms         : {}", la.max_arms());
        println!("  skip test code   : {}", la.skip_test_code());
        println!("  reporting set    : from [ignored-errors]");
        let pi = &config.prefer_iterators;
        println!("\n[prefer-iterators]  (confirm tier)");
        println!("  skip test code   : {}", pi.skip_test_code());
        let cc = &config.combinator_chain;
        println!("\n[combinator-chain]  (confirm tier)");
        println!("  max chain        : {}", cc.max_chain());
        println!("  skip test code   : {}", cc.skip_test_code());
        let ds = &config.detached_spawn;
        println!("\n[detached-spawn]  (confirm tier)");
        println!(
            "  spawn functions  : {}",
            ds.effective_spawn_functions().join(", ")
        );
        println!("  skip test code   : {}", ds.skip_test_code());
        let fa = &config.flag_argument;
        println!("\n[flag-argument]  (confirm tier)");
        println!(
            "  setter prefixes  : {}",
            fa.effective_setter_prefixes().join(", ")
        );
        println!("  skip test code   : {}", fa.skip_test_code());
        let cm = &config.conversion_by_match;
        println!("\n[conversion-by-match]  (confirm tier)");
        println!(
            "  combinators      : {}",
            cm.effective_combinators().join(", ")
        );
        println!(
            "  fn name prefixes : {}",
            cm.effective_conversion_prefixes().join(", ")
        );
        println!("  min arms         : {}", cm.min_arms());
        println!("  skip test code   : {}", cm.skip_test_code());
        let pp = &config.prefer_partition;
        println!("\n[prefer-partition]  (confirm tier)");
        println!(
            "  collection calls : {}",
            pp.effective_collection_methods().join(", ")
        );
        println!("  skip test code   : {}", pp.skip_test_code());
        let pf = &config.prefixed_fields;
        println!("\n[prefixed-fields]  (confirm tier)");
        println!("  min fields       : {}", pf.min_fields());
        println!("  min if optional  : {}", pf.min_optional_fields());
        println!(
            "  qualifiers       : {}",
            pf.effective_qualifiers().join(", ")
        );
        println!("  allowed types    : {}", pf.exempt_types().join(", "));
        println!("  skip test code   : {}", pf.skip_test_code());
        return Ok(false);
    }

    let added = match &cli.diff {
        Some(base) => {
            let within = cli
                .paths
                .first()
                .cloned()
                .unwrap_or_else(|| PathBuf::from("."));
            let added = AddedLines::since(base, &within)?;
            eprintln!(
                "brollian: reporting only on lines added against {base} ({} file(s) changed)",
                added.files()
            );
            Some(added)
        }
        None => None,
    };

    let cwd = std::env::current_dir().unwrap_or_default();
    let mut defects = 0usize;
    let mut questions = 0usize;
    let mut skipped = 0usize;

    for path in &cli.paths {
        for file in rust_files(path) {
            let source = std::fs::read_to_string(&file)
                .with_context(|| format!("reading {}", file.display()))?;
            // A file this linter cannot parse is reported, not silently passed: the
            // alternative is a rule that quietly stops covering whatever stops parsing.
            let parsed = match syn::parse_file(&source) {
                Ok(parsed) => parsed,
                Err(error) => {
                    eprintln!("brollian: skipping {}: {error}", relative(&file, &cwd));
                    skipped += 1;
                    continue;
                }
            };
            // Relative to what was asked for, not absolute: a rule that reads the path
            // should not answer differently because the checkout happens to sit under a
            // directory called `tests`.
            let seen_as = file.strip_prefix(path).unwrap_or(&file);
            // The level travels with the finding rather than living on it: the rule
            // registry is the one place that says which tier a rule is in.
            // Two named stages: what the rules said, then what survives the filters.
            // One chain doing both was `combinator-chain`'s own first finding here.
            let checks: Vec<(Level, Finding)> = selected
                .iter()
                .flat_map(|rule| {
                    let level = rule.level();
                    rule.check(&parsed, seen_as, &config)
                        .into_iter()
                        .map(move |f| (level, f))
                })
                .collect();
            let mut findings: Vec<(Level, Finding)> = checks
                .into_iter()
                .filter(|(_, f)| !is_suppressed(&source, f))
                .filter_map(|(level, f)| {
                    match &added {
                        Some(a) => f.at_first_kept(|line| a.contains(&file, line)),
                        None => Some(f),
                    }
                    .map(|f| (level, f))
                })
                .collect();
            findings.sort_by_key(|(_, f)| (f.line, f.column));
            for (level, finding) in &findings {
                println!("{}:{}", relative(&file, &cwd), finding.render(*level));
                match level {
                    Level::Deny => defects += 1,
                    Level::Confirm => questions += 1,
                }
            }
        }
    }

    if skipped > 0 {
        eprintln!("brollian: {skipped} file(s) could not be parsed");
    }
    if defects > 0 || questions > 0 {
        let mut summary = String::new();
        if defects > 0 {
            summary.push_str(&format!("{defects} finding(s)"));
        }
        if questions > 0 {
            if !summary.is_empty() {
                summary.push_str(", ");
            }
            summary.push_str(&format!("{questions} to confirm"));
        }
        eprintln!("\nbrollian: {summary}");
    }
    // Only a defect fails the run. A confirm-tier finding is a question, and a question
    // that fails CI is a gate wearing a different name.
    Ok(defects > 0)
}

fn rust_files(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.to_path_buf()];
    }
    let walk = WalkDir::new(path)
        .into_iter()
        .filter_entry(|e| e.file_name() != "target")
        .filter_map(Result::ok);
    walk.map(walkdir::DirEntry::into_path)
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect()
}

/// Explicit `--config`, else the nearest `brollian.toml` at or above the first path.
fn load_config(cli: &Cli) -> Result<(Config, String)> {
    if let Some(path) = &cli.config {
        return Ok((Config::load(path)?, path.display().to_string()));
    }
    let start = cli
        .paths
        .first()
        .cloned()
        .unwrap_or_else(|| PathBuf::from("."));
    match Config::discover(&start) {
        Some(found) => {
            let config = Config::load(&found)?;
            Ok((config, found.display().to_string()))
        }
        None => Ok((Config::default(), "built-in defaults".to_string())),
    }
}
