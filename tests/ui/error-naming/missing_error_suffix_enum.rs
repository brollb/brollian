// `Result<_, Transport>` does not read as a
// failure at the call site.
#[derive(Debug, thiserror::Error)]
pub enum Transport { //~ error-naming: not named `…Error`
    #[error("unreachable")]
    Unreachable,
}
