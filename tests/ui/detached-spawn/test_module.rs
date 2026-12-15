// A test detaches on purpose all the time; by default it is not asked.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawns_a_task() {
        tokio::spawn(setup());
    }
}
