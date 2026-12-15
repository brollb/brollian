// `let _ =` says "I know" — and knowing does not watch anything. It stays a
// finding because `let _ = …inspect_err(..)` is ignored-errors' own remedy, and
// following that advice must not silence a still-detached spawn.
fn schedule_retry(job: Job) {
    let _ = tokio::spawn(retry(job)); //~ detached-spawn
}
