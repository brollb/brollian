// A project that wants test code held to the rule sets skip-test-code = false;
// then the same module is asked about like any other code.
#[cfg(test)]
mod tests {
    use super::*;

    fn positives(nums: &[i32]) -> Vec<i32> {
        let mut out = Vec::new();
        for n in nums { //~ prefer-iterators
            if *n < 0 {
                continue;
            }
            out.push(*n);
        }
        out
    }
}
