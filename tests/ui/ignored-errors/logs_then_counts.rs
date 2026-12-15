// A counter is an effect outside the process, so by
// default the body does work. `metrics_as_reporting.rs` is the same shape configured
// the other way.
fn persist(this: &Uploader, update: Update) {
    if let Err(error) = this.try_persist_record(update) {
        tracing::warn!(%error, "the record could not be rewritten");
        counter!("uploader.commit_record_failures_total").increment(1);
    }
}
