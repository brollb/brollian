// Without a constructor there is no hybrid: the type is built some other way.
impl Settings {
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self
    }
}
