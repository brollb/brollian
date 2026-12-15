fn split(items: Vec<Item>) -> Result<(Vec<Item>, Vec<Item>), Error> {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for item in items {
        let checked = item.check()?;
        if checked.ok() { good.push(checked) } else { bad.push(checked) }
    }
    Ok((good, bad))
}
