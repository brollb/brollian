// Two lists from one loop: the iteration is doing two things at once, and a single
// combinator chain cannot name either of them.
fn partition(items: &[Item]) -> Vec<&Item> {
    let mut dropped = Vec::new();
    let mut kept = Vec::new();
    for item in items {
        if item.score < 10 {
            dropped.push(item);
            continue;
        }
        kept.push(item);
    }
    kept
}
