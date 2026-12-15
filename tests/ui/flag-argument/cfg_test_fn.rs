// A test helper gated on the function itself, not on a module — the attribute is
// what says test-only, wherever it is written. core/src/event.rs:45 is the shape.
#[cfg(test)]
fn snapshot_opts(title: &str, minimized: bool) -> Snapshot {
    Snapshot { title, minimized }
}
