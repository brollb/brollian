fn pick(slot: &Slot) -> u8 {
    match slot {
        Slot::First => 0,
        Slot::Second => 1,
        _ => unreachable!("Slot has exactly two variants"),
    }
}
