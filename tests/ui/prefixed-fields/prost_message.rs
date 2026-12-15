// gpu-snapshot/src/criu_rpc.rs:53 — a prost message mirrors CRIU's schema.
#[derive(Clone, PartialEq, Message)]
struct Options {
    #[prost(int32, optional, tag = "9")]
    log_level: Option<i32>,
    #[prost(string, optional, tag = "10")]
    log_file: Option<String>,
    #[prost(bool, optional, tag = "12")]
    shell_job: Option<bool>,
}
