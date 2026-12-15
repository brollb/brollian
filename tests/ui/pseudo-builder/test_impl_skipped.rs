// With skip-test-code, a setter in a `#[cfg(test)]` impl block is
// test code, while the constructor stays in production.
impl SignerClient {
    pub fn new(url: Url) -> Self {
        Self { url, retry_backoff: DEFAULT_BACKOFF }
    }
}

#[cfg(test)]
impl SignerClient {
    pub fn with_retry_backoff(self, retry_backoff: Duration) -> Self {
        Self { retry_backoff, ..self }
    }
}
