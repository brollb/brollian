//! A large inline test module: tests in the root are a
//! separate question from logic in the root, so they do not count.
pub mod policy;
pub use policy::RetryPolicy;

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture;

    impl Fixture {
        fn new() -> Self {
            Self
        }
    }

    #[test]
    fn a() {}

    #[test]
    fn b() {}

    #[test]
    fn c() {}

    #[test]
    fn d() {}
}
