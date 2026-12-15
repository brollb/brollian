// No combinator replaces a log-only `None`: `inspect` runs on the value. Left alone
// rather than suggesting something that does not exist.
fn finish(deferred: Option<u32>, worker: &Worker) {
    match deferred {
        Some(into) => worker.persist(into),
        None => debug!("nothing deferred"),
    }
}
