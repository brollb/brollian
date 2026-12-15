// A two-word type that also lacks the suffix is reported once, for the suffix: that is
// the concrete fix, and renaming it settles the shape too.
#[derive(Debug, thiserror::Error)]
pub struct PostFailure; //~ error-naming: not named `…Error`
