// `Option<bool>` is a three-way choice with its own spelling at the call site —
// Some(true) says; a bare true does not. Only the bare bool is a flag.
fn set_override(&mut self, value: Option<bool>) {
    self.flag_override = value;
}
