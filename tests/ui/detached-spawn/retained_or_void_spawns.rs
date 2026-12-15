// Not every method named spawn hands back a leash. A JoinSet keeps the task
// itself, so dropping its return is the design; calloop's handle.spawn returns
// nothing to drop. Neither is Command- or Builder-rooted, so neither is asked.
fn dispatch(&mut self, fut: Fut, token: Token) {
    self.tasks.spawn(fut);
    self.handle.spawn(token);
}
