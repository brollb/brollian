// A project that reports through a call rather than a macro names those methods.
fn persist(this: &Uploader) {
    if let Err(error) = this.attempt() { //~ ignored-errors
        this.metrics.record_failure(&error);
    }
}
