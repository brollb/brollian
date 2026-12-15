// Field accesses are not links: however deep the receiver reaches, the chain here
// is three calls long.
fn active_count(engine: &Engine) -> usize {
    engine.state.config.bindings.iter().filter(|b| b.active).count()
}
