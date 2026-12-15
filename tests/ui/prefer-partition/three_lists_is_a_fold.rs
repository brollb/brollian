// Neither `partition` nor `partition_map` spells three ways.
fn split(items: Vec<Item>) -> (Vec<Item>, Vec<Item>, Vec<Item>) {
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut c = Vec::new();
    for item in items {
        match item.rank() {
            0 => a.push(item),
            1 => b.push(item),
            _ => c.push(item),
        }
    }
    (a, b, c)
}
