// Logs, re-queues, then continues.
async fn persist_loop(durable: &Durable, queue: &Queue, key: Key, location: Location) {
    loop {
        if let Err(e) = durable.upload(&key, &location).await {
            warn!(key = %key, error = %e, "durable upload failed");
            queue.yield_turn(&key);
            continue;
        }
    }
}
