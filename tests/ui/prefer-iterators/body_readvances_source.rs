// fuzzy/src/lib.rs:25 — parse, reduced. The body steps the same iterator the head
// does (`tokens.next()` inside the arm), consuming a variable number of elements
// per iteration, so no filter_map closure can replace it.
fn parse(text: &str) -> Vec<Atom> {
    let mut tokens = text.split_whitespace();
    let mut atoms = Vec::new();
    while let Some(token) = tokens.next() {
        let atom = match token.strip_prefix('%') {
            Some(col) => match tokens.next() {
                Some(pattern) => parse_pattern(pattern, Some(col)),
                None => continue,
            },
            None => parse_pattern(token, None),
        };
        atoms.push(atom);
    }
    atoms
}
