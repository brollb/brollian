// A braced struct whose fields are the wire format.
// Three decisions, not one: the type can be `pub` while its fields are not.
pub struct PeerAddress { //~ visibility: confirm it is called from outside this crate
    pub host: String,   //~ visibility: `PeerAddress::host`
    pub port: u16,      //~ visibility
    scheme: Scheme,
}
