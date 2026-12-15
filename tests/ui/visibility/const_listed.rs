pub const DEFAULT_CHUNK_BYTES: u64 = 8 * 1024 * 1024; //~ visibility: `DEFAULT_CHUNK_BYTES`

pub static REGISTRY: OnceLock<Registry> = OnceLock::new(); //~ visibility: `REGISTRY`
