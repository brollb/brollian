// A list built and consumed within one iteration is not an accumulator the loop fills.
fn gather(groups: Vec<Group>) -> Vec<Item> {
    let mut out = Vec::new();
    for group in groups {
        let mut scratch = Vec::new();
        scratch.extend(group.items());
        out.push(scratch.len());
    }
    out
}
