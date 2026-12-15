// A discard inside a `tokio::select!` arm.
//
// `select!`'s `pat = fut => expr` arms are not statements, so re-parsing the whole
// macro body cannot reach them; the brace-delimited arm bodies are parsed in turn
// instead.
async fn cancel(call: Call, send_cancel: Cancel) {
    tokio::select! {
        result = call => return result,
        acknowledged = send_cancel => {
            if let Err(error) = acknowledged { //~ ignored-errors
                tracing::warn!(%error, "CANCEL for an abandoned call was not accepted");
            }
        }
    }
}
