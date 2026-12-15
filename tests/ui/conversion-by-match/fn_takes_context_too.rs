// A second parameter means it needs context, and `From` takes none.
fn to_status(raw: Raw, clock: &Clock) -> Status {
    match raw {
        Raw::Small => Status::Small,
        Raw::Large => Status::Large,
    }
}
