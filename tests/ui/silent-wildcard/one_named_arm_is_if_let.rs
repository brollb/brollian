// The doc comment would say "if that's what this is".
// One named arm never claimed to cover the space, so its default is the point.
fn as_dram(location: &Location) -> Option<DramLocation> {
    match location {
        Location::Dram(l) => Some(*l),
        _ => None,
    }
}
