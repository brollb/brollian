// Four setters are one design decision, so the type
// reports once, at the first of them.
impl AppState {
    pub fn new(org_id: String) -> Self {
        Self { org_id }
    }

    pub fn with_tracker_enabled(mut self, enabled: bool) -> Self { //~ pseudo-builder: and 2 others
        self
    }

    pub fn with_recovery_window(mut self, window: Duration) -> Self {
        self
    }

    pub fn with_auth(mut self, auth: VerifierBundle) -> Self {
        self
    }
}
