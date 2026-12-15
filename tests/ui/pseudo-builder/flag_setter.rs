// A `mut self` setter with no argument is still a setter:
// it turns something on.
impl BucketClient {
    pub fn new(bucket: String) -> Self {
        Self { bucket, origin_audit: false }
    }

    pub(super) fn with_origin_audit(mut self) -> Self { //~ pseudo-builder
        self.origin_audit = true;
        self
    }
}
