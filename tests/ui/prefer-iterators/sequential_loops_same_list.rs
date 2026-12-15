// core/src/engine.rs:2742 — unified entries, reduced. Two loops in a row fill one
// list; each is one stage of the same pipeline, so each is asked about.
fn unified_entries(&self) -> Vec<UnifiedEntry> {
    let mut entries = Vec::new();
    for station in &self.stations { //~ prefer-iterators
        for ss in &station.screen_states {
            for wv in ss.all_views() {
                let wid = wv.window_id();
                if let Some(w) = self.windows.get(wid) {
                    entries.push(UnifiedEntry::Window {
                        window_id: wid.to_owned(),
                        app_name: w.app_name.clone(),
                    });
                }
            }
        }
    }
    for station in &self.stations { //~ prefer-iterators
        let window_count = station
            .screen_states
            .iter()
            .flat_map(|ss| ss.all_views())
            .count() as u32;
        entries.push(UnifiedEntry::Station {
            station: station.name.clone(),
            window_count,
        });
    }
    entries
}
