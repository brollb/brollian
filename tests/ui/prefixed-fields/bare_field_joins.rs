// A field named for the prefix alone belongs to the group — `tls` is the switch for
// the rest — and is listed with it, anchored at the first.
struct Server {
    port: u16,
    tls: bool, //~ prefixed-fields: (`tls`, `tls_cert`, `tls_key`, `tls_ca`)
    tls_cert: PathBuf,
    tls_key: PathBuf,
    tls_ca: PathBuf,
}
