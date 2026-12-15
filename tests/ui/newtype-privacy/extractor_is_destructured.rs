// A handler writes `BearerToken(token): BearerToken`,
// so the framework needs the field. The impl is the evidence, not a config entry.
pub struct BearerToken(pub String);

impl<S> FromRequestParts<S> for BearerToken {
    type Rejection = Rejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Rejection> {
        Ok(Self(String::new()))
    }
}
