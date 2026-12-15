// A project's own spawn vocabulary, added through [detached-spawn]
// spawn-functions in the sibling toml: the same question applies to it.
fn schedule_local(job: Job) {
    spawn_local(process(job)); //~ detached-spawn
}
