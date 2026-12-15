// wayland/src/keymap_remapper.rs:101 — resolve_patches, reduced. The `continue` is
// a filter written by hand (with the report that explains it), and the inner `for`
// is a flat_map.
fn resolve_patches(base: &Keymap, unique: Vec<&RemapEntry>) -> Vec<KeyPatch> {
    let mut patches = Vec::new();
    for entry in unique { //~ prefer-iterators: `continue` is a filter
        let keys = keys_producing(base, entry.from);
        if keys.is_empty() {
            warn!(from = ?entry.from, "keysym is not produced by the keymap; skipping remap");
            continue;
        }
        for key_name in keys {
            patches.push(KeyPatch {
                key_name,
                from: entry.from,
                to: entry.to,
            });
        }
    }
    patches
}
