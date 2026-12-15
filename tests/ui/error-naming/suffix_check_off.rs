// A project that does not want the suffix enforced turns it off, and the shape check
// is unaffected — this name clears the floor at three words.
#[derive(Debug, thiserror::Error)]
pub enum NothingToSeal {
    #[error("nothing to seal")]
    Empty,
}
