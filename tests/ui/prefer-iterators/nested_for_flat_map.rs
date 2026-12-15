// core/src/engine.rs:2992 — inspect_entries, reduced. Three levels of `for`, two
// `continue` guards, one push: the whole shape is a filter/flat_map/filter_map
// chain over the stations.
fn inspect_entries(
    &self,
    stations: &[Station],
    active_station: &str,
    current_wids: &Set<WindowId>,
    filter: &str,
) -> Vec<InspectEntry> {
    let mut entries = Vec::new();
    for station in stations { //~ prefer-iterators
        if station.name == active_station {
            continue;
        }
        for (screen_idx, ss) in station.screen_states.iter().enumerate() {
            for wv in ss.all_views() {
                let wid = wv.window_id();
                if current_wids.contains(&wid) {
                    continue;
                }
                if let Some(w) = self.windows.get(wid) {
                    entries.push(InspectEntry {
                        window_id: wid.to_owned(),
                        app_name: w.app_name.clone(),
                        title: w.title.clone(),
                        station: station.name.clone(),
                        screen_index: screen_idx as u32,
                    });
                }
            }
        }
    }
    if filter.is_empty() {
        return entries;
    }
    apply_filter(entries, filter)
}
