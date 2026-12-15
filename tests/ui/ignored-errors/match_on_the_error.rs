// Reporting differently per variant is still only reporting.
fn persist(store: &Store, row: Row) {
    if let Err(error) = store.write(row) { //~ ignored-errors
        match error {
            WriteError::Full => warn!("the store is full"),
            WriteError::Closed => info!("the store closed while writing"),
        }
    }
}
