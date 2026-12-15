// brine/store/src/bin/brine-member.rs:48, reduced — two optional fields that only
// make sense together. Optional groups are asked about at two, not three: a config
// with `listen_addr` but no `config` is a state nothing means.
struct Cli {
    data_dir: PathBuf,
    replication_config: Option<PathBuf>, //~ prefixed-fields: `replication: Option<Replication>`
    replication_listen_addr: Option<SocketAddr>,
}
