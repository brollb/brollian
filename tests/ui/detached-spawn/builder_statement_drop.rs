// A Builder-rooted spawn dropped as a statement: the thread runs detached, and
// a panic in it goes unobserved.
fn start_reaper() {
    thread::Builder::new().name("reaper".into()).spawn(reap_loop()); //~ detached-spawn
}
