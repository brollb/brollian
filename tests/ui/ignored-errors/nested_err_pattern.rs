// `Err(Err(_payload))`. A regex for `Err(<ident>)` misses
// this; the pattern is read from the AST instead.
fn run(result_tx: Sender<Outcome>, outcome: Outcome) {
    if let Err(Err(_payload)) = result_tx.send(outcome) { //~ ignored-errors
        tracing::error!("thread pool task panicked after its awaiter went away");
    }
}
