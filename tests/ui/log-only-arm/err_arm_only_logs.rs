// The error side names the other combinator.
fn persist(store: &Store, row: Row) -> Option<Receipt> {
    match store.write(row) {
        Ok(receipt) => Some(receipt),
        Err(error) => { //~ log-only-arm: `.inspect_err(..)` covers it
            warn!(%error, "write failed");
        }
    }
}
