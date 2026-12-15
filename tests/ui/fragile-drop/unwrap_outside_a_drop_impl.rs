// The same calls anywhere else are this rule's business only inside `Drop`.
struct Store {
    inner: Mutex<Inner>,
}

impl Store {
    fn flush(&self) {
        let inner = self.inner.lock().unwrap();
        inner.flush();
    }
}
