// The trait is a decision. Its items are not — they have no visibility of their own.
pub trait DurableStore { //~ visibility: trait `DurableStore`
    fn fetch(&self, key: &ObjectKey) -> Result<Bytes, FetchError>;
    fn seal(&self, key: &ObjectKey) -> Result<(), SealError>;
}
