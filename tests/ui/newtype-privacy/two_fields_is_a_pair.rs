// Two unnamed fields is a pair, not a newtype — there is no single wrapped value whose
// identity the wrapper is protecting.
pub struct Span(pub usize, pub usize);
