// A trait impl takes its visibility from the trait, so there is no decision here.
pub struct FsStore; //~ visibility: `FsStore`

impl DurableStore for FsStore {
    fn fetch(&self, key: &ObjectKey) -> Result<Bytes, FetchError> {
        unimplemented!()
    }
}
