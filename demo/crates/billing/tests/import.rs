use std::path::{Path, PathBuf};

use billing::import::{ImportError, parse, read};

fn data(name: &str) -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("data")
    .join(name)
}

/// Makes one test of each line.
macro_rules! cases {
  ($($name:ident: $actual:expr => $expected:expr;)*) => {
    $(
      #[test]
      fn $name() {
        assert_eq!($actual, $expected);
      }
    )*
  };
}

cases! {
  drinks_have_two_lines: read(&data("drinks.csv")).unwrap().len() => 2;
  first_drink: read(&data("drinks.csv")).unwrap()[0].label => "Tea";
  first_price: read(&data("drinks.csv")).unwrap()[0].total().units => 700;
  second_drink: read(&data("drinks.csv")).unwrap()[1].label => "Coffee";
  empty_file: read(&data("empty.csv")).unwrap().len() => 0;
  broken_row: matches!(read(&data("broken.csv")), Err(ImportError::Row(1)))
    => true;
  missing_file: matches!(read(&data("none.csv")), Err(ImportError::File(_)))
    => true;
  skips_comments: parse("# a\n\nTea;1;1 EUR").unwrap().len() => 1;
  needs_a_price: matches!(parse("Tea;1"), Err(ImportError::Row(1))) => true;
  names_the_row: matches!(parse("Tea;1;1 EUR\nx"), Err(ImportError::Row(2)))
    => true;
}
