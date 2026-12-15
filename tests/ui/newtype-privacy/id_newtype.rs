// The shape a newtype is for is `pub struct ConnId(Uuid)`, with the field kept private.
pub struct WorkerId(pub uuid::Uuid); //~ newtype-privacy: make the field private
