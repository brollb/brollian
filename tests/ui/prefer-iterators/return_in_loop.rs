// A `return` inside the loop means the list can be abandoned partway: a fallible
// collect is a different question than this rule asks.
fn parse_all(items: &[Item]) -> Option<Vec<Parsed>> {
    let mut parsed = Vec::new();
    for item in items {
        let Some(p) = parse(item) else { return None };
        parsed.push(p);
    }
    Some(parsed)
}
