// Written by hand in review as "nit: move to inspect". The Some arm only logs; the None
// arm is the one that acts.
fn finish(deferred_into: Option<Into>, worker: &Worker, request: &Request) {
    match deferred_into {
        // Nothing was saved, so there are no milestones to report.
        Some(into) => { //~ log-only-arm: `.inspect(..)` covers it
            debug!(worker_id = ?worker.id, op_id = ?request.op_id, ?into, "deferred output state");
        }
        None => worker.spawn_output_state_persist(request.op_id, request.output_keys()),
    }
}
