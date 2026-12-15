fn apply(event: &Event) {
    match event {
        Event::Started { .. } => begin(),
        Event::Finished { .. } => end(),
        _ => {} //~ silent-wildcard
    }
}
