// The shape the convention asks for.
#[derive(Debug, thiserror::Error)]
pub enum RegionCreateError {
    #[error("the daemon refused")]
    Refused,
}
