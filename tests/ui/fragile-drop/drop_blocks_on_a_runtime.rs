struct SaveAdmission {
    handle: Handle,
}

impl Drop for SaveAdmission {
    fn drop(&mut self) {
        self.handle.block_on(self.release()); //~ fragile-drop: may block
    }
}
