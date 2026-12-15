// A private struct with a public field still hands `.0` to its whole module tree.
struct FrameFlags(pub u8); //~ newtype-privacy
