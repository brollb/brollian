fn split(groups: Vec<Group>) -> (Vec<Item>, Vec<Item>) {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    'outer: for group in groups {
        for item in group {
            if item.stop() {
                break 'outer;
            }
            if item.ok() { good.push(item) } else { bad.push(item) }
        }
    }
    (good, bad)
}
