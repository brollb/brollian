// `syn` holds a macro body as tokens, so the visitor re-parses it as statements. A
// macro whose body is ordinary code is therefore still covered.
fn flush_in_place(pool: &Pool) {
    block_in_place! {
        if let Err(e) = pool.flush() { //~ ignored-errors
            warn!(error = %e, "flush failed");
        }
    }
}
