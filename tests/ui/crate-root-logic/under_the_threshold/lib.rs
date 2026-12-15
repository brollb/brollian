//! A root may hold a little: three items is the default ceiling.
pub mod client;
pub use client::StoreClient;

pub type FileStoreClient = StoreClient<FileTransfer>;

pub struct Marker;

pub fn helper() {}
