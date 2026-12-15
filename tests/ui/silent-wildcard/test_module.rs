#[cfg(test)]
mod tests {
    fn label(state: &State) -> &'static str {
        match state {
            State::Idle => "idle",
            _ => "other",
        }
    }
}
