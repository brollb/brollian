// A `cfg` that is not about tests does not exempt anything.
#[cfg(unix)]
mod platform {
    pub struct RawHandle(pub i32); //~ newtype-privacy
}
