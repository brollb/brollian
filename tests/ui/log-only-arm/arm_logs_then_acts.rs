// Logging and then doing something is not a log-only arm.
fn finish(deferred: Option<u32>, worker: &Worker) {
    match deferred {
        Some(into) => {
            debug!(?into, "deferred");
            worker.record(into);
        }
        None => worker.persist(),
    }
}
