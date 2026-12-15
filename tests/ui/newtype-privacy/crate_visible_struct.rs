// The leak is within the crate rather than out of it, which is still a leak: every
// module in the crate can take the value back out.
pub(crate) struct RequestOrg(pub String); //~ newtype-privacy
