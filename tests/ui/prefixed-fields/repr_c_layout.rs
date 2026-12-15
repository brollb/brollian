// The kernel owns this layout and its names.
#[repr(C)]
pub struct FuseEntryOut {
    pub nodeid: u64,
    pub entry_valid: u64,
    pub attr_valid: u64,
    pub entry_valid_nsec: u32,
    pub attr_valid_nsec: u32,
    pub attr_ino: u64,
}
