// A typestate transition returns another type, which is the opposite of this pattern:
// it makes the illegal order fail to compile.
impl Connection<Handshaking> {
    pub fn new() -> Self {
        Self {}
    }

    pub fn finish(mut self) -> Connection<Ready> {
        Connection::ready()
    }
}
