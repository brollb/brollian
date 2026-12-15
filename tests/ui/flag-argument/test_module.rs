// A test's helper signatures are not worth asking about by default.
#[cfg(test)]
mod tests {
    use super::*;

    fn configure(input: &Input, raw: bool) {
        let _ = (input, raw);
    }
}
