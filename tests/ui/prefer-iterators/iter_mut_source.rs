// wayland/src/sockets/state.rs:124 — broadcast, reduced. The loop iterates
// `iter_mut()` and writes to each client as it goes, so it is not a pure mapping:
// the push is a side note, not the loop's effect.
fn broadcast(&mut self, line: &[u8]) {
    let mut dead = Vec::new();
    for (i, client) in self.clients.iter_mut().enumerate() {
        if try_write(client, line) != WriteOutcome::Written {
            dead.push(i);
        }
    }
    for i in dead.into_iter().rev() {
        self.clients.swap_remove(i);
    }
}
