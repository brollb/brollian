// A whole file of test support carries no `#[cfg(test)]`, so the path is what says so.
pub struct Harness {
    pub server: ServerHandle,
}
