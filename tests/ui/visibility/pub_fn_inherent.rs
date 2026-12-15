// An inherent method is the common case: the type is API, but each method on it is a
// separate decision about what callers may do.
pub struct PeerTable { //~ visibility
    peers: Vec<Peer>,
}

impl PeerTable {
    pub fn len(&self) -> usize { //~ visibility: `len`
        self.peers.len()
    }

    fn evict_idle(&mut self) {}
}
