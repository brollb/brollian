// A test spells its setup out inline; by default the question is not asked there.
#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Vec<i32> {
        let data = vec![1, 2, 3]
            .into_iter()
            .map(|x| x * 2)
            .filter(|x| x > 2)
            .inspect(|x| assert!(x > 0))
            .chain(vec![7].into_iter())
            .collect();
        data
    }
}
