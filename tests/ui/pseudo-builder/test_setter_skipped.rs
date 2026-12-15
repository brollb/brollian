// With skip-test-code, a setter gated on itself is test code.
impl SlotReclaimer {
    pub fn new(store: Store) -> Self {
        Self { store, fail_punch_after: None }
    }

    #[cfg(test)]
    pub fn fail_punch_after(self, n: usize) -> Self {
        Self { fail_punch_after: Some(n), ..self }
    }
}
