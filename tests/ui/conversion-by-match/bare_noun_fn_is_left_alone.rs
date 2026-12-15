// A getter named after its return type is still a getter. Only the conversion
// vocabulary counts.
impl Resident {
    fn memory_kind(&self) -> MemoryKind {
        match self {
            Self::Hot => MemoryKind::Dram,
            Self::Cold => MemoryKind::Disk,
        }
    }
}
