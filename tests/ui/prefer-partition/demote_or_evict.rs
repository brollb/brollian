// Written by hand in review as "nit: use partition_map instead".
fn free(plan: Plan, displaced: &mut Vec<ObjectKey>) -> Freeing {
    let mut demotions = Vec::new();
    for (key, action) in plan { //~ prefer-partition: fills `demotions` and `displaced`
        match action {
            ReclaimAction::Evict => {
                tier.remove(&key).expect("planned keys were present");
                info!(key = %key, "evicted a durable entry to make room");
                displaced.push(key);
            }
            ReclaimAction::Demote(source) => match start_demotion(tier, key, source) {
                Ok(demotion) => demotions.push(demotion),
                Err(failed) => displaced.extend(failed.evicted()),
            },
        }
    }
    Freeing::Demoting(demotions)
}
