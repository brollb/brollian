// A unit newtype exists so a bare `u64` cannot stand in for it.
pub struct ByteSize(pub u64); //~ newtype-privacy
