// The `any(test, ..)` spelling is still test-only.
#[cfg(any(test, feature = "testing"))]
mod fixtures {
    pub struct TestInputState(pub OpId);
}
