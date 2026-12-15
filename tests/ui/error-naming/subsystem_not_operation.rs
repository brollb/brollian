// Two words, and the first names a subsystem rather than the call that failed: which
// transport operation produced this?
#[derive(Debug, thiserror::Error)]
pub enum TransportError { //~ error-naming: name the operation that failed
    #[error("send failed")]
    SendFailed,
}
