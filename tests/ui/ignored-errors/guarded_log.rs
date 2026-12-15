// The log sits under a guard, which is a question
// about the error rather than an effect, so the body is still only reporting.
fn unlink(path: &Path, key: &ObjectKey) {
    if let Err(e) = std::fs::remove_file(path) { //~ ignored-errors
        if e.kind() != std::io::ErrorKind::NotFound {
            warn!(key = %key, error = %e, "failed to unlink cache file");
        }
    }
}
