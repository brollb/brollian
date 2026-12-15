// One of the error types renamed by hand in review.
#[derive(Debug, thiserror::Error)]
#[error("the daemon refused the {what}: {code}: {message}")]
pub(crate) struct DaemonRefusal { //~ error-naming: not named `…Error`
    what: &'static str,
    code: u16,
    message: String,
}
