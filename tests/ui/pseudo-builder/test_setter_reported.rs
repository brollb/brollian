// A `#[cfg(test)]` fault knob on a production type is held to
// the rule unless the project sets skip-test-code.
impl SlotReclaimer {
    pub fn new(store: Store) -> Self {
        Self { store, fail_punch_after: None }
    }

    #[cfg(test)]
    pub fn fail_punch_after(self, n: usize) -> Self { //~ pseudo-builder: `SlotReclaimer::fail_punch_after`
        Self { fail_punch_after: Some(n), ..self }
    }
}
