// The async review comment this rule was written from: a task spawned and
// forgotten. The JoinHandle is the only thing that ever observes its panic.
fn start_persist(state: State) {
    tokio::spawn(persist(state)); //~ detached-spawn
}
