// wayland/src/keymap_remapper.rs:120 — keys_producing, reduced. The labeled break
// crosses two nested loops, and the body reads `names` back to avoid duplicates:
// two things no single-stream combinator expresses.
fn keys_producing(base: &Keymap, sym: u32) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for raw in base.min_keycode()..=base.max_keycode() {
        'layouts: for layout in 0..base.num_layouts() {
            for level in 0..base.num_levels() {
                if base.has_keysym(raw, layout, level, sym) {
                    if let Some(name) = base.key_name(raw) {
                        if !names.iter().any(|n| n == name) {
                            names.push(name.to_string());
                        }
                    }
                    break 'layouts;
                }
            }
        }
    }
    names
}
