// Written by hand in review as "nit: impl From instead". With the impl, `?` applies it
// and the whole map_err goes away.
async fn submit_op(shell: &Shell, op: Op) -> Result<OpId, ApiError> {
    shell
        .submit(op)
        .await
        .map_err(|e| match e { //~ conversion-by-match: builds `ApiError`
            SubmitError::Persist(_) => ApiError::unavailable(e.to_string()),
            SubmitError::Input(_) | SubmitError::ShellStopped => {
                ApiError::bad_request(e.to_string())
            }
        })
}
