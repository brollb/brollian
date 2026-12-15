// The conversion already has the name.
impl From<&LoadFromRemoteError> for PeerFallbackReason {
    fn from(error: &LoadFromRemoteError) -> Self {
        match error {
            LoadFromRemoteError::NotFound(_) => Self::NotFound,
            LoadFromRemoteError::Remote(_) => Self::Remote,
        }
    }
}
