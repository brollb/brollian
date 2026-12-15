// A range source is an iterator too — the index exists only to reach into `items`,
// and a chain says it without the counter.
fn prefix_of(items: &[Item]) -> Vec<&Item> {
    let mut prefix = Vec::new();
    for i in 0..items.len() { //~ prefer-iterators
        prefix.push(&items[i]);
    }
    prefix
}
