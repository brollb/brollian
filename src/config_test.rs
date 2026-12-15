use super::*;

fn parse(toml_src: &str) -> Config {
    toml::from_str(toml_src).expect("fixture parses")
}

fn path(src: &str) -> syn::Path {
    syn::parse_str(src).expect("fixture parses")
}

#[test]
fn defaults_cover_the_common_tracing_macros() {
    let cfg = Config::default().ignored_errors;
    assert!(cfg.is_reporting_macro(&path("warn")));
    assert!(
        cfg.is_reporting_macro(&path("tracing::error")),
        "matches the last segment"
    );
    assert!(
        !cfg.is_reporting_macro(&path("counter")),
        "a metric is work by default"
    );
}

#[test]
fn macros_extend_the_defaults() {
    let cfg = parse(
        r#"
        [ignored-errors]
        macros = ["counter", "histogram"]
        "#,
    )
    .ignored_errors;
    assert!(
        cfg.is_reporting_macro(&path("counter")),
        "the added one counts"
    );
    assert!(
        cfg.is_reporting_macro(&path("warn")),
        "and the built-ins survive"
    );
}

#[test]
fn replace_macros_drops_the_defaults() {
    let cfg = parse(
        r#"
        [ignored-errors]
        macros = ["slog"]
        replace-macros = true
        "#,
    )
    .ignored_errors;
    assert!(cfg.is_reporting_macro(&path("slog")));
    assert!(!cfg.is_reporting_macro(&path("warn")), "built-ins are gone");
}

#[test]
fn methods_have_no_built_ins() {
    let empty = Config::default().ignored_errors;
    let ident: syn::Ident = syn::parse_str("record_failure").expect("fixture parses");
    assert!(!empty.is_reporting_method(&ident));

    let cfg = parse(
        r#"
        [ignored-errors]
        methods = ["record_failure"]
        "#,
    )
    .ignored_errors;
    assert!(cfg.is_reporting_method(&ident));
}

#[test]
fn an_unknown_key_is_an_error_rather_than_a_silent_no_op() {
    let result: Result<Config, _> = toml::from_str(
        r#"
        [ignored-errors]
        macroz = ["typo"]
        "#,
    );
    assert!(result.is_err(), "a misspelled key must not pass silently");
}

#[test]
fn prefer_iterators_skips_test_code_by_default() {
    assert!(Config::default().prefer_iterators.skip_test_code());
}

#[test]
fn combinator_chain_reports_past_four_links_by_default() {
    let cfg = Config::default().combinator_chain;
    assert_eq!(cfg.max_chain(), 4, "a 5-link chain is the first question");
    assert!(cfg.skip_test_code());
}

#[test]
fn combinator_chain_threshold_is_configurable() {
    let cfg = parse(
        r#"
        [combinator-chain]
        max-chain = 2
        "#,
    )
    .combinator_chain;
    assert_eq!(cfg.max_chain(), 2);
    assert!(
        cfg.skip_test_code(),
        "an unrelated key leaves the built-in default in place"
    );
}

#[test]
fn detached_spawn_defaults_to_the_plain_name() {
    let cfg = Config::default().detached_spawn;
    let spawn: syn::Ident = syn::parse_str("spawn").expect("fixture parses");
    let spawn_local: syn::Ident = syn::parse_str("spawn_local").expect("fixture parses");
    assert!(cfg.is_spawn_function(&spawn), "tokio::spawn, thread::spawn");
    assert!(!cfg.is_spawn_function(&spawn_local), "not a built-in");
    assert!(cfg.skip_test_code());
}

#[test]
fn detached_spawn_names_extend_the_builtin() {
    let cfg = parse(
        r#"
        [detached-spawn]
        spawn-functions = ["spawn_local"]
        "#,
    )
    .detached_spawn;
    let spawn_local: syn::Ident = syn::parse_str("spawn_local").expect("fixture parses");
    let spawn: syn::Ident = syn::parse_str("spawn").expect("fixture parses");
    assert!(cfg.is_spawn_function(&spawn_local), "the added one counts");
    assert!(cfg.is_spawn_function(&spawn), "and the built-in survives");
}

#[test]
fn flag_argument_defaults_to_the_setter_idiom() {
    let cfg = Config::default().flag_argument;
    let set_visible: syn::Ident = syn::parse_str("set_visible").expect("fixture parses");
    let snap: syn::Ident = syn::parse_str("snap").expect("fixture parses");
    assert!(
        cfg.is_setter(&set_visible),
        "the name ends in the thing, the bool is its value"
    );
    assert!(!cfg.is_setter(&snap));
    assert!(cfg.skip_test_code());
}

#[test]
fn flag_argument_setter_prefixes_extend_the_builtin() {
    let cfg = parse(
        r#"
        [flag-argument]
        setter-prefixes = ["apply_"]
        "#,
    )
    .flag_argument;
    let apply_resize: syn::Ident = syn::parse_str("apply_resize").expect("fixture parses");
    let set_ssd: syn::Ident = syn::parse_str("set_ssd").expect("fixture parses");
    assert!(cfg.is_setter(&apply_resize), "the added one counts");
    assert!(cfg.is_setter(&set_ssd), "and the built-in survives");
}

#[test]
fn prefer_iterators_can_hold_test_code_to_the_rule() {
    let cfg = parse(
        r#"
        [prefer-iterators]
        skip-test-code = false
        "#,
    )
    .prefer_iterators;
    assert!(!cfg.skip_test_code());
}

#[test]
fn effective_macros_are_reported_for_print_config() {
    let cfg = parse(
        r#"
        [ignored-errors]
        macros = ["counter"]
        "#,
    )
    .ignored_errors;
    let names = cfg.effective_macros();
    assert!(names.contains(&"counter".to_string()));
    assert!(names.contains(&"warn".to_string()));
    assert_eq!(
        names.len(),
        8,
        "got {names:?}, want the 7 built-ins plus one"
    );
}
