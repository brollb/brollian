// `ApiError` at an HTTP boundary is idiomatic even though it is two words.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("bad request")]
    BadRequest,
}
