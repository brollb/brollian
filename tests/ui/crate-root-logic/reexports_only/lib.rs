//! The shape the rule is asking for: what the crate holds and
//! where to find it.
pub mod client;
pub mod durable;
pub mod local;

pub use client::{StoreClient, StoreConfig};
pub use durable::ContainsKeyError;

pub type FileStoreClient = StoreClient<FileTransfer>;
pub type FileStoreService = StoreService<FileTransfer>;

pub const DEFAULT_TIMEOUT_SEC: u64 = 30;
