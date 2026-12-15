// core/src/engine.rs:751 — the project's everyday shape: four links, quiet at the
// default `max-chain`.
fn station_name_of(&self, info: &ScreenInfo, default: &str) -> String {
    self.screens
        .iter()
        .find(|s| s.info.index == info.index)
        .map(|s| s.station_name.clone())
        .unwrap_or_else(|| default.to_string())
}
