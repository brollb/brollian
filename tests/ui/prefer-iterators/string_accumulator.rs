// A String accumulator is the same shape: filter + map + collect.
fn sanitize(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() { //~ prefer-iterators
        if c.is_whitespace() {
            continue;
        }
        out.push(c.to_ascii_uppercase());
    }
    out
}
