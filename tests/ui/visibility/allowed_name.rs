// A deliberate entry point, settled once rather than asked about on every diff.
pub struct Client {
    inner: Arc<Inner>,
}

pub struct Session { //~ visibility: `Session`
    inner: Arc<Inner>,
}
