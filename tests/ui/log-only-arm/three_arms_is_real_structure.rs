// The same shape at the default ceiling of 2: past two arms the `match` is carrying
// structure, and a combinator plus a check stops being a simplification.
fn classify(result: Result<u32, WriteRowError>, worker: &Worker) {
    match result {
        Ok(0) => worker.skip(),
        Ok(n) => debug!(?n, "wrote rows"),
        Err(e) => worker.fail(e),
    }
}
