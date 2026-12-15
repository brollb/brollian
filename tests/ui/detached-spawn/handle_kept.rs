// Keeping the handle is the whole fix: a collection shutdown can reach, then
// join or abort on the way out.
fn track(state: State, tasks: &mut TaskList) {
    let persist = tokio::spawn(persist(state));
    tasks.push(persist);
    tasks.push(tokio::spawn(watchdog()));
}
