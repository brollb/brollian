// An `else` is a real two-way decision, not a discard.
fn attempt_or_proceed(thing: &Thing) {
    if let Err(e) = thing.attempt() {
        warn!(error = %e, "failed");
    } else {
        thing.proceed();
    }
}
