// Not named `with_*`, same shape, and the
// failure is real: `start()` later recovers with
// `.ok_or_else(|| "ControlHandler::start without agent")`.
impl ControlHandler {
    pub fn new() -> Self {
        Self { agent: None, connection: None }
    }

    pub fn with_agent(agent: Arc<Agent>) -> Self {
        Self { agent: Some(agent), connection: None }
    }

    pub fn on_connection(mut self, connection: ConnectionId) -> Self { //~ pseudo-builder
        self.connection = Some(connection);
        self
    }
}
