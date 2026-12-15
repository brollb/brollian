// A closure cannot leave the function, so the suggested chain would not compile.
fn split(items: Vec<Item>) -> Result<(Vec<Item>, Vec<Item>), Error> {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for item in items {
        if item.fatal() {
            return Err(Error::Fatal);
        }
        if item.ok() { good.push(item) } else { bad.push(item) }
    }
    Ok((good, bad))
}
