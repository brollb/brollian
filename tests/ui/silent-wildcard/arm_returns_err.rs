fn parse(kind: &Kind) -> Result<Parsed, ParseKindError> {
    match kind {
        Kind::Blob => Ok(Parsed::Blob),
        Kind::State => Ok(Parsed::State),
        _ => Err(ParseKindError::Unsupported),
    }
}
