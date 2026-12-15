// Two required fields sharing a word is too common to ask about: `request_id` and
// `request_body` beside a third field are ordinary.
struct Envelope {
    request_id: u64,
    request_body: Bytes,
    received_at: Instant,
}
