// A &str cannot be matched exhaustively, so the
// wildcard is mandatory and asking about it would be noise.
fn from_wire(code: &str) -> Option<Refusal> {
    match code {
        "MISSING_TOKEN" => Some(Refusal::Missing),
        "INVALID_TOKEN" => Some(Refusal::Invalid),
        "TOKEN_EXPIRED" => Some(Refusal::Expired),
        _ => None,
    }
}
