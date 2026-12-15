// With skip-test-code, a test double built inside a test module is left alone.
#[cfg(test)]
mod tests {
    impl FakePeers {
        fn new() -> Self {
            Self { seal_wait: Duration::ZERO }
        }

        fn with_seal_wait(self, seal_wait: Duration) -> Self {
            Self { seal_wait, ..self }
        }
    }
}
