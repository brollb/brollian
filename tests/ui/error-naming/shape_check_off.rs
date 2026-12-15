// `min-words = 0` leaves the shape check off; the suffix check still applies.
#[derive(Debug, thiserror::Error)]
pub enum UploadError {
    #[error("upload failed")]
    Failed,
}
