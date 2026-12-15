fn classify(status: u16) -> Class {
    match status {
        200 => Class::Ok,
        404 => Class::Missing,
        _ => Class::Other,
    }
}
