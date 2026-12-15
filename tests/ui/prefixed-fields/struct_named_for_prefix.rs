// The struct's own name starts with the prefix, so the fields are already home.
struct TlsSettings {
    tls_cert: PathBuf,
    tls_key: PathBuf,
    tls_ca: PathBuf,
    reload: bool,
}
