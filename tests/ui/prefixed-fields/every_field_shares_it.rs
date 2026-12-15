// When every field shares the prefix the struct already is the group; the prefix is
// a stutter, which is a different question.
struct Retry {
    retry_limit: u32,
    retry_backoff: Duration,
    retry_jitter: f64,
}
