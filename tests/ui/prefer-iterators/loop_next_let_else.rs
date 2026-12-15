// The let-else spelling of the same hand-stepped loop.
fn kept_names(items: impl Iterator<Item = Item>) -> Vec<String> {
    let mut items = items;
    let mut kept = Vec::new();
    loop { //~ prefer-iterators
        let Some(item) = items.next() else { break };
        if item.score < 10 {
            continue;
        }
        kept.push(item.name);
    }
    kept
}
