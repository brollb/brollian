// A bare binding matches everything just as `_` does.
fn label(action: &Action) -> &'static str {
    match action {
        Action::Retire { .. } => "retire",
        Action::Dispatch { .. } => "dispatch",
        other => "unknown", //~ silent-wildcard
    }
}
