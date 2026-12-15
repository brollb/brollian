// A plain `self` setter that rebuilds the struct is the same chain as a
// `mut self` one.
impl ObservedMutationStore {
    pub(crate) fn new(inner: Arc<dyn MutationStore>, observers: Vec<Arc<dyn MutationObserver>>) -> Self {
        Self { inner, observers, backend_name: "unknown" }
    }

    pub(crate) fn with_backend_name(self, backend_name: &'static str) -> Self { //~ pseudo-builder: `ObservedMutationStore::with_backend_name` consumes `self`
        Self { backend_name, ..self }
    }
}
