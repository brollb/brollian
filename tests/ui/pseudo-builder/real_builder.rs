// A type whose name ends in `Builder` is the whole answer, not half of one.
impl SlabBuilder {
    pub fn new() -> Self {
        Self {}
    }

    pub fn with_capacity_hint(mut self, hint: usize) -> Self {
        self
    }

    pub fn build(self) -> Slab {
        Slab {}
    }
}
