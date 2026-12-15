// A whole file of test fixtures carries no `#[cfg(test)]` to read, so the name is what
// says so.
pub struct TestExpensiveState(pub String);

pub struct TestInputState(pub OpId);
