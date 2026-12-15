// A project whose setters use another verb: `apply_` is added through
// [flag-argument] setter-prefixes in the sibling toml, and the bool becomes the
// value being applied rather than a flag.
fn apply_resize(&mut self, grow: bool) {
    self.resize(grow);
}
