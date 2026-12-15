// A free function with the same blindness: `install(handler, true)` makes the
// reader open the definition to learn what true forgives.
fn install(handler: Handler, force: bool) { //~ flag-argument
    registry::add(handler, force);
}
