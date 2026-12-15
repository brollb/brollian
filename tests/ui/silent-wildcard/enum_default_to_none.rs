// Add a ReplayStatus variant that holds a worker
// and this returns None for it, with no test failing.
fn assigned_worker(status: &ReplayStatus) -> Option<WorkerId> {
    match status {
        ReplayStatus::Assigned { worker_id, .. } => Some(*worker_id),
        ReplayStatus::StatePending { worker_id, .. } => Some(*worker_id),
        _ => None, //~ silent-wildcard: a variant added later gets this answer silently
    }
}
