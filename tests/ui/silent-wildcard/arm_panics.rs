// A catch-all that refuses is exactly what the rule is asking for.
fn only_single(actions: &[Action]) -> &Action {
    match actions {
        [one] => one,
        _ => panic!("expected a single action, got {:?}", actions),
    }
}
