fn finish(deferred: Option<u32>, worker: &Worker) {
    match deferred {
        Some(into) => debug!(?into, "deferred"), //~ log-only-arm
        None => worker.persist(),
    }
}
