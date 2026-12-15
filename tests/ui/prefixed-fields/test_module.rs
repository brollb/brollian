// A test's fixtures are flat on purpose.
#[cfg(test)]
mod tests {
    struct Pair {
        id: u64,
        holder_addr: SocketAddr,
        holder_session: Session,
        holder_target: Target,
    }
}
