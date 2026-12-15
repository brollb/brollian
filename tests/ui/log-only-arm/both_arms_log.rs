// Nothing is left for the `match` to do, which is a different smell: there is no
// "case you care about" to keep.
fn report(result: Result<u32, WriteRowError>) {
    match result {
        Ok(v) => debug!(?v, "wrote"),
        Err(e) => warn!(%e, "write failed"),
    }
}
