struct Reservation {
    outstanding: usize,
}

impl Drop for Reservation {
    fn drop(&mut self) {
        assert_eq!(self.outstanding, 0, "reservation dropped while in use"); //~ fragile-drop: can panic
    }
}
