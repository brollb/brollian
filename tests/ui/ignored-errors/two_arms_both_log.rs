// debug! on one branch, warn! on the other.
async fn unpublish(engine: &Engine, target_path: &Path) {
    if let Err(e) = engine.unmount(target_path).await { //~ ignored-errors
        if e.code() == tonic::Code::NotFound {
            tracing::debug!(target = %target_path.display(), "already torn down");
        } else {
            tracing::warn!(target = %target_path.display(), "unmount failed");
        }
    }
}
