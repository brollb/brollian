#[cfg(test)]
mod tests {
    fn split(items: Vec<Item>) -> (Vec<Item>, Vec<Item>) {
        let mut good = Vec::new();
        let mut bad = Vec::new();
        for item in items {
            if item.ok() { good.push(item) } else { bad.push(item) }
        }
        (good, bad)
    }
}
