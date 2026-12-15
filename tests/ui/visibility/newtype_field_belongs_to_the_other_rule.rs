// The type is a decision this rule asks about; the public inner field is one
// `newtype-privacy` answers outright, so only one of the two rules reports it.
pub struct WorkerId(pub uuid::Uuid); //~ visibility: `WorkerId`
//~^ newtype-privacy
