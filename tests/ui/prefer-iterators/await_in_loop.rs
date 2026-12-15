// No combinator takes an async step: a closure passed to `filter` or `map` cannot
// await, so a loop that awaits is doing something a chain cannot.
async fn gather(client: &Client, inputs: &[Input]) -> Vec<Output> {
    let mut results = Vec::new();
    for input in inputs {
        if input.is_empty() {
            continue;
        }
        let output = client.generate(input).await;
        results.push(output);
    }
    results
}
