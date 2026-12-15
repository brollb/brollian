// A project whose refusal goes through its own macro names it.
fn pick(slot: &Slot) -> u8 {
    match slot {
        Slot::First => 0,
        Slot::Second => 1,
        _ => refuse!("unknown slot"),
    }
}
