// A whole test module: the rule holds test code to a different standard by
// default, because a test builds lists this way on purpose and the question is not
// worth asking there.
#[cfg(test)]
mod tests {
    use super::*;

    fn positives(nums: &[i32]) -> Vec<i32> {
        let mut out = Vec::new();
        for n in nums {
            if *n < 0 {
                continue;
            }
            out.push(*n);
        }
        out
    }
}
