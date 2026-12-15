// `seq` is carried across iterations — a fold, not a map — so the loop is not a
// pipeline. (dialog-skia's fit_text is the same shape through the `out` string it
// reads back each iteration.)
fn label_stations(stations: &[Station]) -> Vec<String> {
    let mut seq: u64 = 0;
    let mut labels = Vec::new();
    for station in stations {
        seq += 1;
        labels.push(format!("{seq}: {}", station.name));
    }
    labels
}
