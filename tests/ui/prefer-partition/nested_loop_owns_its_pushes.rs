// Both lists are declared outside, but `names` is filled by the inner loop over a
// different sequence. That is not one sequence split two ways, so attributing the
// inner loop's pushes to the outer one would report a partition neither performs.
fn gather(groups: Vec<Group>) -> (Vec<usize>, Vec<Name>) {
    let mut sizes = Vec::new();
    let mut names = Vec::new();
    for group in groups {
        for item in group.items() {
            names.push(item.name());
        }
        sizes.push(group.len());
    }
    (sizes, names)
}
