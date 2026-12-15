// The impl may be written above the struct, so the file is scanned for extractors
// before any struct is judged.
impl<S> FromRequestParts<S> for ObjectClassHeader {
    type Rejection = Rejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Rejection> {
        Ok(Self(ObjectClass::Blob))
    }
}

pub struct ObjectClassHeader(pub ObjectClass);
