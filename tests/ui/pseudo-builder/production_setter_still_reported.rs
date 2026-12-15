// skip-test-code leaves production setters alone only when they are test code: an ungated
// setter beside a gated one is still a finding.
impl ProtocolHandler {
    pub fn new(root: PathBuf) -> Self {
        Self { root, templates: None, fault: None }
    }

    pub fn with_pack_path_templates(self, templates: Templates) -> Self { //~ pseudo-builder: `ProtocolHandler::with_pack_path_templates`
        Self { templates: Some(templates), ..self }
    }

    #[cfg(test)]
    pub fn with_fault(self, fault: Fault) -> Self {
        Self { fault: Some(fault), ..self }
    }
}
