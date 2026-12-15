// A bare constant parses as a binding rather than a path, so it does not count towards
// the threshold: nothing can add a third integer, and the wildcard is mandatory.
fn classify(n: u32) -> Class {
    match n {
        MAX => Class::Ceiling,
        MIN => Class::Floor,
        _ => Class::Between,
    }
}
