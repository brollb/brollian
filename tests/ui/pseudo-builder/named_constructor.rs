// `with_capacity` takes no receiver, so it is a second constructor rather than a link
// in a chain.
impl Buffer {
    pub fn new() -> Self {
        Self {}
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {}
    }
}
