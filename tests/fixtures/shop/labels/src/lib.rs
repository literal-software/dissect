use proc_macro::TokenStream;

/// The label that every receipt starts with.
#[proc_macro]
pub fn heading(_: TokenStream) -> TokenStream {
  "\"RECEIPT\"".parse().unwrap()
}
