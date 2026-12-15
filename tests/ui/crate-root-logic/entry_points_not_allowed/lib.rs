//! A project that wants even its macro crates split turns the exemption off.
use proc_macro::TokenStream;

#[proc_macro_derive(StateKey)]
pub fn derive_state_key(input: TokenStream) -> TokenStream { //~ crate-root-logic
    TokenStream::new()
}

fn expand() {}

fn validate() {}

fn check() {}
