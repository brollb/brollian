// Following ignored-errors' remedy — making the discard visible — still leaves
// the child detached, so this rule keeps asking. Together the two findings point
// at the fix that answers both: keep the handle, report the failure visibly.
fn spawn_shell_command(&self, cmd: &str) {
    let _ = Command::new("sh") //~ detached-spawn
        .arg("-c")
        .arg(cmd)
        .envs(self.client_envs())
        .spawn()
        .inspect_err(|e| error!(cmd, err = %e, "failed to spawn shell command"));
}
