// Neither derives `Error` nor is named `…Error`, so the rule has no opinion.
pub struct Region {
    id: u64,
}

pub enum Tier {
    Dram,
    File,
}
