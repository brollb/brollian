async fn split(items: Vec<Item>) -> (Vec<Item>, Vec<Item>) {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for item in items {
        let checked = item.check().await;
        if checked.ok() { good.push(checked) } else { bad.push(checked) }
    }
    (good, bad)
}
