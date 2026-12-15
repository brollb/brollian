#[derive(Debug, thiserror::Error)]
pub enum LoadFromRemoteError {
    #[error("unreachable")]
    Unreachable,
}
