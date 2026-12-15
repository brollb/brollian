// The constructor and the setters need not share an impl block.
impl Agent {
    pub fn new() -> Self {
        Self {}
    }
}

impl Agent {
    pub fn with_clamshack(mut self, router: CacheRouter) -> Self { //~ pseudo-builder
        self
    }
}
