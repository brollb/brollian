// A project whose builders are not named `*Builder` says so.
impl RequestShaper {
    pub fn new() -> Self {
        Self {}
    }

    pub fn with_retries(mut self, retries: u8) -> Self {
        self
    }
}
