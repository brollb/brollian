// A project that only wants to be asked about types.
pub struct RouteTable { //~ visibility: `RouteTable`
    pub generation: u64,
}

pub fn lookup(key: &ObjectKey) -> Option<WorkerId> {
    None
}
