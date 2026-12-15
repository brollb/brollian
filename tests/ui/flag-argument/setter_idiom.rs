// wayland/src/shell/ssd.rs:306 and wayland/src/logind.rs:77 — the setter idiom:
// the name ends in the thing, the bool is its value. `set_ssd(false)` reads.
fn set_ssd(&self, ssd: bool) {
    self.ssd = ssd;
}

fn set_idle_hint(&mut self, idle: bool) {
    logind::set_idle_hint(self, idle);
}
