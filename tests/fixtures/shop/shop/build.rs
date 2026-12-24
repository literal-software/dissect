use std::{env, fs, path::Path};

fn main() {
  let folder = env::var("OUT_DIR").unwrap();
  let code = "pub fn currency() -> &'static str { \"EUR\" }";
  fs::write(Path::new(&folder).join("currency.rs"), code).unwrap();
  println!("cargo::rerun-if-changed=build.rs");
}
