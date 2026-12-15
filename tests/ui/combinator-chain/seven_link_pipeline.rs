// The shape `prefer-iterators` suggests for core/src/engine.rs:2993 is itself
// this rule's subject: seven stages, none of them named. The fix names the stages
// that carry meaning and keeps the trivial ones inline.
fn entries_of(&self) -> Vec<InspectEntry> {
    let names = self //~ combinator-chain: unnamed stages
        .stations
        .iter()
        .filter(|s| s.is_visible())
        .flat_map(|s| s.screen_states.iter())
        .flat_map(|ss| ss.all_views())
        .map(|wv| wv.window_id())
        .filter(|id| self.current_wids.contains(id))
        .collect::<Vec<_>>();
    inspect(names)
}
