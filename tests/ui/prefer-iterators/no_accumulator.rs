// wayland/src/sockets/io.rs:15 — accept_pending, reduced. A bare `loop` with break
// and continue, but it drains a fallible generator and builds nothing, so there is
// no pipeline to ask about.
fn accept_pending(listener: &UnixListener, mut f: impl FnMut(UnixStream)) {
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                let _ = stream.set_nonblocking(true);
                f(stream);
            }
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => break,
            Err(ref e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
}
