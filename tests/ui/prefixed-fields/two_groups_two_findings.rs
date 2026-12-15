// Each prefix is its own thing, so each is its own finding.
struct AgentArgs {
    name: String,
    fetch_workers: Option<usize>, //~ prefixed-fields: `fetch: Option<Fetch>`
    fetch_min_concurrency: Option<usize>,
    resident_host_root: Option<PathBuf>, //~ prefixed-fields: `resident: Option<Resident>`
    resident_cap_bytes: Option<u64>,
}
