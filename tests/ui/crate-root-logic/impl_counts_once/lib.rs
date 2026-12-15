//! One newtype and its two impls is three items, not
//! eight. An impl block is one thing to move, so this sits at the ceiling and is left
//! alone; counting its methods separately would flag a crate that is already fine.
use std::fmt;

pub struct CheckpointKey(ObjectKey);

impl CheckpointKey {
    pub fn new(org: OrgId, run_id: &RunId, name: Tag) -> Result<Self, ParseSegmentError> {
        Ok(Self(ObjectKey::new()))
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
