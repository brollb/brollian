// The arm returns, so it handles.
fn derive(input: DeriveInput) -> TokenStream {
    if let Err(e) = ensure_single_field_tuple_struct(&input) {
        return e.to_compile_error().into();
    }
    TokenStream::new()
}
