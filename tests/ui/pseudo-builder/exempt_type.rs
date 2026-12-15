// A shape that is deliberate can be exempted outright.
impl ApiError {
    pub fn new(code: Code) -> Self {
        Self { code }
    }

    pub fn message(mut self, message: impl Into<String>) -> Self {
        self
    }
}
