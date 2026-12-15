// A bare `loop` stepping an iterator by hand: `continue` is the filter, and the
// `None => break` arm restates what the iterator's own end already says.
fn kept_names(items: impl Iterator<Item = Item>) -> Vec<String> {
    let mut items = items;
    let mut kept = Vec::new();
    loop { //~ prefer-iterators
        match items.next() {
            Some(item) if item.score < 10 => continue,
            Some(item) => kept.push(item.name),
            None => break,
        }
    }
    kept
}
