// A catch-all arm is still a conversion.
fn load(key: &ObjectKey) -> Result<Bytes, LoadToError> {
    fetch(key).map_err(|e| match e { //~ conversion-by-match: builds `LoadToError`
        DownloadError::NotFound(_) => LoadToError::NotFound(key.clone()),
        other => LoadToError::Io(display_chain(&other)),
    })
}
