// Five is the first question: five unnamed stages in one expression. Four — this
// shape without one of the filters — stays quiet.
fn active_labels(&self) -> Vec<String> {
    self.screens //~ combinator-chain
        .iter()
        .filter(|s| s.active)
        .flat_map(|s| s.views.iter())
        .map(|v| v.label.clone())
        .collect()
}
