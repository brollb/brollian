// Binding the success side keeps the handle; only the failure is reported.
fn start(&self, path: &str) {
    if let Ok(mut child) = Command::new(path).spawn() {
        let _ = child.wait();
    } else {
        warn!(path, "failed to spawn init script");
    }
}
