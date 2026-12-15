// When the Err arm does real work, ignored-errors has nothing to say — and the
// child is still dropped. This rule stands alone here.
fn start_service(&self, cmd: &str) {
    if let Err(e) = Command::new(cmd).arg("start").spawn() { //~ detached-spawn
        self.failed.push((cmd, e));
    }
}
