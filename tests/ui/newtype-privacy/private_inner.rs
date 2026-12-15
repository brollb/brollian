// The shape the rule is asking for.
pub struct WorkerId(uuid::Uuid);

impl WorkerId {
    pub fn into_inner(self) -> uuid::Uuid {
        self.0
    }
}
