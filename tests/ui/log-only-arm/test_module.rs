#[cfg(test)]
mod tests {
    fn finish(deferred: Option<u32>, worker: &Worker) {
        match deferred {
            Some(into) => debug!(?into, "deferred"),
            None => worker.persist(),
        }
    }
}
