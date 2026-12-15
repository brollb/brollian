// `&mut self` is an ordinary setter. It does not chain, so it is not this pattern.
impl Client {
    pub fn new() -> Self {
        Self {}
    }

    pub fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }
}
