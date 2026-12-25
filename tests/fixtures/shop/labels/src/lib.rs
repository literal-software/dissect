use std::path::Path;
use std::{env, fs};

use proc_macro::TokenStream;

/// The label that every receipt starts with.
#[proc_macro]
pub fn heading(_: TokenStream) -> TokenStream {
  "\"RECEIPT\"".parse().unwrap()
}

/// The names of the files in a folder of the package that calls the macro,
/// in the order of the alphabet. Without a name, the folder is `offers`.
#[proc_macro]
pub fn file_names(folder: TokenStream) -> TokenStream {
  let folder = folder.to_string();
  let folder = match folder.trim_matches('"') {
    "" => "offers",
    name => name,
  };

  let package = env::var("CARGO_MANIFEST_DIR").unwrap();
  let entries = fs::read_dir(Path::new(&package).join(folder)).unwrap();
  let names = entries.map(|it| it.unwrap().file_name().into_string().unwrap());
  let mut names: Vec<_> = names.collect();
  names.sort();

  format!("&{names:?}").parse().unwrap()
}
