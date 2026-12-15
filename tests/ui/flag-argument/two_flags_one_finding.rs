// Two bare bools on one signature is one design decision, not two findings —
// pseudo-builder counts a type once for the same reason. The finding sits at the
// first one.
fn snap(window: &Window, to_grid: bool, show_guides: bool) { //~ flag-argument
    window.snap_to_grid(to_grid, show_guides);
}
