// `max_` modifies; it names no thing. These are three limits, not a `Max` struct.
struct Limits {
    name: String,
    max_retries: u32,
    max_connections: u32,
    max_idle: Duration,
}
