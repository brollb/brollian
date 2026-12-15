//! The same shape with the ceiling lowered, so the reported count is pinned: three
//! items, not the eight a per-method count would give.
use std::fmt;

pub struct CheckpointKey(ObjectKey); //~ crate-root-logic: defines 3 items

impl CheckpointKey {
    pub fn new() -> Self {
        Self(ObjectKey::new())
    }

    pub fn as_object_key(&self) -> &ObjectKey {
        &self.0
    }

    pub fn into_object_key(self) -> ObjectKey {
        self.0
    }
}

impl fmt::Display for CheckpointKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
