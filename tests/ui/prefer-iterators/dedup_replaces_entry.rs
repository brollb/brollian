// wayland/src/keymap_remapper.rs:86 — last-wins dedup, reduced. The loop reads the
// list to decide (`unique.iter().position`) and overwrites an entry (`unique[i]`),
// so it is a fold, and no combinator chain says it.
fn dedup(remaps: &[RemapEntry]) -> Vec<&RemapEntry> {
    let mut unique: Vec<&RemapEntry> = Vec::new();
    for entry in remaps {
        if entry.from == entry.to {
            warn!(from = ?entry.from, "remap maps a keysym to itself; skipping");
            continue;
        }
        match unique.iter().position(|e| e.from == entry.from) {
            Some(i) => unique[i] = entry,
            None => unique.push(entry),
        }
    }
    unique
}
