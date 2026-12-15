// The error propagates and the child is kept: the leash is never dropped.
fn start_init(&self, path: &Path) -> std::io::Result<()> {
    let mut child = Command::new(&path).envs(self.client_envs()).spawn()?;
    child.wait()?;
    Ok(())
}
