// A trait impl cannot choose its signatures, so the shape is not the author's doing.
impl Chainable for Thing {
    fn new() -> Self {
        Self {}
    }

    fn with_x(mut self, x: u8) -> Self {
        self
    }
}
