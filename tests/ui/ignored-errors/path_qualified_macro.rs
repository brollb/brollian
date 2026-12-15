// The macro is matched on its last path segment, so `tracing::warn` counts.
fn refresh(signer: &Signer, address: Address) {
    if let Err(error) = signer.set_address(address) { //~ ignored-errors
        tracing::warn!(error = %error, "failed to refresh the signer address");
    }
}
