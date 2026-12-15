// dialog-skia/src/font.rs:36 — fit_text, reduced. The loop reads what it has
// already built — `format!("{out}{c}")` is a running total — and a map closure
// cannot see the thing it is building.
fn fit_text(&self, text: &str, size: f32, max_width: f32) -> String {
    let ell_w = self.text_width("…", size);
    let mut out = String::new();
    for c in text.chars() {
        let next = self.text_width(&format!("{out}{c}"), size);
        if next + ell_w > max_width {
            break;
        }
        out.push(c);
    }
    out.push('…');
    out
}
