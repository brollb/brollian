// A chain inside a closure argument is that closure's chain: counted on its own,
// and asked about where it starts. The outer chain here is three links and stays
// quiet.
fn normalized_titles(windows: &[Window]) -> Vec<String> {
    windows
        .iter()
        .map(|w| w.title.trim().to_lowercase().split(' ').map(str::to_string).collect()) //~ combinator-chain
        .collect()
}
