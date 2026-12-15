// `next` is a storage tier taking an entry, not
// a list being built, and the receiver's name cannot say which. `insert` is off by
// default for exactly this.
fn demote(plan: Plan, displaced: &mut Vec<ObjectKey>, next: &mut Tier) {
    for (key, demoted) in plan {
        next.insert(key.clone(), demoted);
        displaced.push(key);
    }
}
