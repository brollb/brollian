// Two unnamed fields is a pair rather than a newtype, so each is its own question and
// each is pointed at where it is declared.
pub struct ByteRange( //~ visibility: `ByteRange`
    pub u64,          //~ visibility: `ByteRange.0`
    u64,
);
