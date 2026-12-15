// `inspect` and `inspect_err` live on Option and Result; a domain enum has neither.
fn handle(outcome: &Outcome, worker: &Worker) {
    match outcome {
        Outcome::Kept(key) => worker.keep(key),
        Outcome::Dropped(key) => debug!(?key, "dropped"),
    }
}
