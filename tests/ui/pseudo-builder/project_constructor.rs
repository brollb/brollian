// `create` is not a built-in constructor name, so the project names it and the pair
// is recognized.
impl Thing {
    pub fn create() -> Self {
        Self {}
    }

    pub fn with_x(mut self, x: u8) -> Self { //~ pseudo-builder
        self
    }
}
