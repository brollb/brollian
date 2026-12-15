// A stricter project lowers the dial: at max-chain = 2 this four-link chain
// becomes a question. (Sibling `low_max_chain.toml` sets it.)
fn labels(bindings: &[Binding]) -> Vec<String> {
    bindings.iter().filter(|b| b.active).map(|b| b.label.clone()).collect() //~ combinator-chain
}
