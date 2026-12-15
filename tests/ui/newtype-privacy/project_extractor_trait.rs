// A project with its own extraction trait names it.
pub struct OrgHeader(pub String);

impl FromHeaders for OrgHeader {
    fn from_headers(headers: &HeaderMap) -> Option<Self> {
        None
    }
}
