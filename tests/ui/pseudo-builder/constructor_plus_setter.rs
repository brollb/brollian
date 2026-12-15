impl DaemonClient {
    pub fn new(socket: impl Into<PathBuf>) -> Self {
        Self { socket: socket.into(), response_timeout: RESPONSE_TIMEOUT }
    }

    pub fn with_response_timeout(mut self, timeout: Duration) -> Self { //~ pseudo-builder: commit to a dedicated `DaemonClientBuilder`
        self.response_timeout = timeout;
        self
    }
}
