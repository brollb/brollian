// wayland/src/sockets/mod.rs:68 — a *definition* named spawn, not a call.
pub(crate) fn spawn(handle: LoopHandle<'static, State>) -> Self {
    Self { handle }
}
