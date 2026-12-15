// A project that wants to be asked about wider matches raises the ceiling. At the
// default of 2 this is silent; at 3 the middle arm is the question.
fn classify(result: Result<u32, WriteRowError>, worker: &Worker) {
    match result {
        Ok(0) => worker.skip(),
        Ok(n) => debug!(?n, "wrote rows"), //~ log-only-arm
        Err(e) => worker.fail(e),
    }
}
