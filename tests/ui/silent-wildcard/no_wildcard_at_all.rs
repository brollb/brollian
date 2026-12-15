// The shape the rule is asking for: every variant named, so the compiler guards it.
fn label(state: &State) -> &'static str {
    match state {
        State::Idle => "idle",
        State::Busy => "busy",
    }
}
