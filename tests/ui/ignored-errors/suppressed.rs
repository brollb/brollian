// An `allow` comment on the line, or the one above it, silences the finding.
fn unlink(path: &Path) {
    // brollian:allow(ignored-errors)
    if let Err(e) = std::fs::remove_file(path) {
        warn!(error = %e, "failed to unlink");
    }
}
