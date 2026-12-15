// The rule is about discarded errors, not about `if let` generally.
fn on_success(thing: &Thing) {
    if let Ok(value) = thing.attempt() {
        warn!(?value, "got one");
    }
}
