// wayland/src/input_handler.rs:225 — spawn_shell_command, reduced. The Err arm
// reports; the Ok arm holds the Child and is unreachable, so nothing ever reaps
// it. Both rules fire here: the failure is only logged (ignored-errors), the
// success only dropped (this one).
fn spawn_shell_command(&self, cmd: &str) {
    if let Err(e) = Command::new("sh") //~ ignored-errors
        .arg("-c")                    //~^ detached-spawn
        .arg(cmd)
        .envs(self.client_envs())
        .spawn()
    {
        error!(cmd, err = %e, "failed to spawn shell command");
    }
}
