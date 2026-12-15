// Answering with a value is still answering for a
// variant nobody has written yet.
fn status(update: &OperationUpdate) -> OperationWorkerStatus {
    match update {
        OperationUpdate::Done { .. } => OperationWorkerStatus::Done,
        OperationUpdate::Running { .. } => OperationWorkerStatus::Running,
        _ => OperationWorkerStatus::Failed { reason: String::new() }, //~ silent-wildcard
    }
}
