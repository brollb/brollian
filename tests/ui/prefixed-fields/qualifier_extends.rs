// A project's own qualifier, added through [prefixed-fields] qualifiers in the
// sibling toml: `per_` reads as a rate here, not a thing.
struct Budget {
    name: String,
    per_node: u64,
    per_pod: u64,
    per_request: u64,
}
