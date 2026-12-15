// wayland/src/shell/mod.rs:481 — placing orphaned windows, reduced. The
// `None => continue` arm is a hand-written filter_map; the `if !..any(..)` guard is
// a filter.
fn place_orphans(space: &Space, outputs: &[Rect], pointer: (i32, i32)) {
    let mut orphaned_windows = Vec::new();
    for window in space.elements() { //~ prefer-iterators
        let window_location = match space.element_location(window) {
            Some(loc) => loc,
            None => continue,
        };
        let geo_loc = window.bbox().loc + window_location;
        if !outputs.iter().any(|o_geo| o_geo.contains(geo_loc)) {
            orphaned_windows.push(window.clone());
        }
    }
    for window in orphaned_windows {
        place_new_window(space, pointer, &window, false);
    }
}
