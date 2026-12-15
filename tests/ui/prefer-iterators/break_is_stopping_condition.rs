// The loop stops mid-source at the `#` marker. A stopping condition is
// take_while's job.
fn words_before_marker(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    for word in line.split(' ') { //~ prefer-iterators: stopping condition
        if word == "#" {
            break;
        }
        words.push(word.to_string());
    }
    words
}
