// `S3` is one word, so this is four and clears the floor. Counting it as two would
// let a vaguer name through on a technicality.
#[derive(Debug, thiserror::Error)]
pub enum ParseS3EndpointError {
    #[error("bad endpoint")]
    Bad,
}
