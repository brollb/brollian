// `prefer-iterators` answers the single-accumulator case.
fn collect(items: Vec<Item>) -> Vec<Item> {
    let mut out = Vec::new();
    for item in items {
        out.push(item);
    }
    out
}
