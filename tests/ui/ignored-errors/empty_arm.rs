// An empty arm is a deliberate silent drop. Rewriting it would claim a log that is
// not there, so it is left alone.
fn ignore(thing: &Thing) {
    if let Err(_) = thing.attempt() {}
}
