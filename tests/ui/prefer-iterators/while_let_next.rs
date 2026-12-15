// `while let` with a manual `.next()`: the loop does the stepping a `for` loop
// would have done, and `continue` stands in for `filter`.
fn nonempty_tokens(text: &str) -> Vec<&str> {
    let mut tokens = text.split_whitespace();
    let mut words = Vec::new();
    while let Some(token) = tokens.next() { //~ prefer-iterators
        if token.is_empty() {
            continue;
        }
        words.push(token);
    }
    words
}
