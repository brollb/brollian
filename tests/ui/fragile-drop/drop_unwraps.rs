// A panic here while already unwinding aborts.
struct UploadQueue {
    inner: Mutex<QueueInner>,
}

impl Drop for UploadQueue {
    fn drop(&mut self) {
        let inner = self.inner.lock().unwrap(); //~ fragile-drop: can panic
        //~^ fragile-drop: may block
        inner.notify_all();
    }
}
