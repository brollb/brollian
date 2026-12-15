// A `let` means the body is building something.
fn record(outcome: Result<(), ConnError>) {
    if let Err(err) = outcome {
        let kind = connection_error_kind(&err);
        counter!("agent.connections.errors_total", "kind" => kind).increment(1);
    }
}
