pub use crate::store::ObjectKey;

pub const DEFAULT_CHUNK_BYTES: u64 = 8 * 1024 * 1024;

pub static REGISTRY: OnceLock<Registry> = OnceLock::new();
