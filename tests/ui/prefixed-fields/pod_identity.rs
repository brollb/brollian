// Three fields that are one pod's identity, and the same three recur in other structs.
pub struct MountMarker {
    pub version: u32,
    pub pod_uid: String, //~ prefixed-fields: a `Pod` struct holding them
    pub pod_name: String,
    pub pod_namespace: String,
}
