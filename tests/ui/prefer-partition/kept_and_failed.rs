// Two lists filled in one pass, split on the outcome.
fn retire(outcomes: Vec<Outcome>) -> (Vec<Record>, Vec<Record>) {
    let mut kept = Vec::new();
    let mut failed = Vec::new();
    for (record, handed_off) in outcomes { //~ prefer-partition
        match handed_off {
            Ok(()) => kept.push(record),
            Err(_) => failed.push(record),
        }
    }
    (kept, failed)
}
