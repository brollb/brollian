// Built and never read: the accumulation is not the point of this code, and there
// is no pipeline to ask about — rustc itself flags the dead binding.
fn remember(ids: &[Id], cache: &mut Cache) {
    let mut seen = Vec::new();
    for id in ids {
        if validate(id) {
            seen.push(id.clone());
        }
        cache.insert(id);
    }
    cache.flush();
}
