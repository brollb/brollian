// The same shape as `logs_then_counts.rs`, with `counter` named as reporting. A macro
// at the bottom of a call chain counts, so `counter!(..).increment(1)` is one emission.
fn persist(this: &Uploader, update: Update) {
    if let Err(error) = this.try_persist_record(update) { //~ ignored-errors
        tracing::warn!(%error, "the record could not be rewritten");
        counter!("uploader.commit_record_failures_total").increment(1);
    }
}
