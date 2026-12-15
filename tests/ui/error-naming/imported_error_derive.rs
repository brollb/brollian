// The derive is matched on its last path segment, so the imported spelling counts too.
#[derive(Debug, Error)]
pub enum UnnameableKey { //~ error-naming: not named `…Error`
    #[error("no blob name the daemon accepts")]
    NoName,
}
