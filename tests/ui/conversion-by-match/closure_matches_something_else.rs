// The closure decides on a different value, so this is not a conversion of its argument.
fn choose(outcome: Outcome, state: &State) -> Mapped {
    run(outcome).map_err(|e| match state {
        State::Idle => Mapped::Idle,
        State::Busy => Mapped::Busy,
    })
}
