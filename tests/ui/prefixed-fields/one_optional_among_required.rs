// Mixed optionality is a mixed group: the lower floor is for all-optional groups
// only, so two fields here are not enough.
struct Upload {
    target: Url,
    retry_limit: u32,
    retry_backoff: Option<Duration>,
}
