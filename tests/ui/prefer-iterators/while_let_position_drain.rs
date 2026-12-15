// wayland/src/sockets/io.rs:52 — LineReader::push, reduced. The while-let steps a
// `position(..)` search rather than an iterator's `next()`, and the body drains the
// very buffer it scans: the source shrinks as the loop runs.
fn push(&mut self, bytes: &[u8]) -> Vec<String> {
    self.buf.extend_from_slice(bytes);
    let mut lines = Vec::new();
    while let Some(pos) = self.buf.iter().position(|b| *b == b'\n') {
        let line: Vec<u8> = self.buf.drain(..=pos).collect();
        let line = String::from_utf8_lossy(&line).trim().to_string();
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}
