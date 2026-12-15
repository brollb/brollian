fn finish(deferred: Option<u32>, worker: &Worker) {
    match deferred {
        Some(into) => worker.record(into),
        None => worker.persist(),
    }
}
