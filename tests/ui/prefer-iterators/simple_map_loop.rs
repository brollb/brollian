// No guards at all: every iteration is a map, which is all `collect` needs.
fn titles(windows: &[Window]) -> Vec<String> {
    let mut titles = Vec::new();
    for w in windows { //~ prefer-iterators
        titles.push(w.title.clone());
    }
    titles
}
