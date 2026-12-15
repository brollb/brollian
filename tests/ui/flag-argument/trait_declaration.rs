// A trait declaration chose the signature its implementors and callers inherit,
// so the question is asked where the fix lives. The impl below cannot choose and
// is exempt — pseudo-builder exempts trait impls for the same reason.
trait SortOrder {
    fn sort(&mut self, descending: bool); //~ flag-argument
}

impl SortOrder for Windows {
    fn sort(&mut self, descending: bool) {
        self.order(descending);
    }
}
