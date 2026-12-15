// A `map` closure doing work alongside its mapping is a smell; a partition closure
// doing work is ordinary, so logging and a removal do not disqualify this.
fn split(items: Vec<Item>, store: &mut Store) -> (Vec<Item>, Vec<Item>) {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for item in items { //~ prefer-partition
        store.touch(&item);
        info!(?item, "considered");
        if item.ok() { good.push(item) } else { bad.push(item) }
    }
    (good, bad)
}
