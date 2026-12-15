// At `min-named-arms = 3` two named arms are below the floor and three are at it.
fn two(state: &State) -> u8 {
    match state {
        State::Idle => 0,
        State::Busy => 1,
        _ => 2,
    }
}

fn three(state: &State) -> u8 {
    match state {
        State::Idle => 0,
        State::Busy => 1,
        State::Draining => 2,
        _ => 3, //~ silent-wildcard: the other 3 do not name
    }
}
