// A project whose locks are never contended in Drop narrows the set.
struct Cache {
    inner: Mutex<Inner>,
}

impl Drop for Cache {
    fn drop(&mut self) {
        self.inner.lock().unwrap().clear(); //~ fragile-drop: can panic
    }
}
