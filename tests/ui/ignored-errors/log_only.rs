async fn dispatch(transport: &Transport, worker_id: WorkerId, request: Request) {
    if let Err(e) = transport.send_request(worker_id, request).await { //~ ignored-errors
        warn!(?worker_id, error = ?e, "failed to dispatch operation");
    }
}
