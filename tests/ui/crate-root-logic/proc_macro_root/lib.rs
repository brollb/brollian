//! A derive macro is only legal in the crate root, so
//! the code beside it has nowhere else to go.
use proc_macro::TokenStream;

#[proc_macro_derive(StateKey, attributes(state_key))]
pub fn derive_state_key(input: TokenStream) -> TokenStream {
    TokenStream::new()
}

#[proc_macro_derive(ExpensiveStateKey)]
pub fn derive_expensive(input: TokenStream) -> TokenStream {
    TokenStream::new()
}

fn expand() {}

fn validate() {}
