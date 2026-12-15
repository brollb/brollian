// `as_` says conversion, and the name is also wrong
// under C-CONV, since it returns an owned value.
impl CachedEntry {
    fn as_host_location(&self) -> HostLocation { //~ conversion-by-match: `as_host_location` is a conversion
        match self {
            Self::File(file) => HostLocation::File(file.location()),
            Self::Directory(directory) => HostLocation::Directory { root: directory.root() },
        }
    }
}
