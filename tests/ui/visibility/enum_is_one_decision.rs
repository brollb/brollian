// A variant's fields are exactly as public as the enum, with no `pub` to write, so the
// enum itself is the only question.
pub enum BatchTransferError { //~ visibility: `BatchTransferError`
    NotHeld { key: ObjectKey },
    TooSmall(u64, u64),
}
