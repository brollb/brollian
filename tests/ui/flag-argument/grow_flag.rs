// core/src/engine.rs:1249, reduced — the dispatch already knows the answer: every
// match arm is named Grow or Shrink, and the bool throws the name away at the
// call.
fn dispatch(&mut self, command: ResizeCommand) {
    match command {
        ResizeCommand::GrowColumn => self.cmd_resize_column(true),
        ResizeCommand::ShrinkColumn => self.cmd_resize_column(false),
    }
}

fn cmd_resize_column(&mut self, grow: bool) { //~ flag-argument: two-variant enum
    self.resize_active_column(grow);
}
