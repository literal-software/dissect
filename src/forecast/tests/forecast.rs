use std::rc::Rc;

use super::*;
use crate::project::{Named, Settings};
use crate::record::{Passed, Version};

/// A record of two tests: `total` ran a function of the cart, and `count`
/// one of the stock.
struct Example {
  record: Record,
  other: Record,
  environment: Environment,
  settings: Settings,
  named: Named,
  sources: HashSet<String>,
}

impl Example {
  fn new() -> Self {
    let mut record = Record::default();
    record.compiled = files("one", "one");
    record.dependencies = Some(Digest::of("packages"));

    for (test, function) in [
      ("total", "shop::cart::total"),
      ("count", "shop::stock::count"),
    ] {
      let version = record.versions.insert(Version {
        name: function.to_owned(),
        readable: function.to_owned(),
        own: Digest::of(function),
        digest: Digest::of(function),
      });
      let passed = Passed {
        functions: vec![version],
        files: Rc::default(),
        startup: Digest::of(""),
      };
      let entry = Entry {
        millis: 20,
        passed: Some(passed),
      };
      record.insert(TestId::new("shop", test), entry);
    }

    Self {
      record,
      other: Record::default(),
      environment: Environment::default(),
      settings: Settings::default(),
      named: Named::default(),
      sources: files("", "").paths().map(str::to_owned).collect(),
    }
  }

  /// The number of affected tests with these files and packages.
  fn tests(&self, files: &Files, packages: &str) -> usize {
    let (settings, sources) = (&self.settings, &self.sources);
    let present = Present {
      environment: &self.environment,
      dependencies: Digest::of(packages),
      files,
      readable: Readable::new(files, settings, sources, &self.named),
      crates: &[("src/lib.rs".to_owned(), "shop".to_owned())],
    };
    Forecast::between(&self.record, &self.other, &present).tests
  }
}

/// The two source files with this content.
fn files(cart: &str, stock: &str) -> Files {
  let files = [("src/cart.rs", cart), ("src/stock.rs", stock)];
  let files = files.into_iter();
  files
    .map(|(path, text)| (path.to_owned(), Digest::of(text)))
    .collect()
}

#[test]
fn a_changed_file_concerns_the_tests_that_ran_it() {
  let example = Example::new();
  assert_eq!(example.tests(&files("one", "one"), "packages"), 0);
  assert_eq!(example.tests(&files("two", "one"), "packages"), 1);
  assert_eq!(example.tests(&files("two", "two"), "packages"), 2);
}

#[test]
fn another_package_concerns_every_test() {
  let example = Example::new();
  assert_eq!(example.tests(&files("one", "one"), "newer"), 2);
}

#[test]
fn a_failed_test_counts() {
  let mut example = Example::new();
  example
    .record
    .insert(TestId::new("shop", "total"), Entry::failed(20));
  assert_eq!(example.tests(&files("one", "one"), "packages"), 1);
}

#[test]
fn a_test_that_the_other_record_matches_does_not_count() {
  let mut example = Example::new();
  let now = files("two", "one");
  assert_eq!(example.tests(&now, "packages"), 1);

  example.other = Example::new().record;
  assert_eq!(example.tests(&now, "packages"), 1);

  // The other branch ran its tests after the change.
  example.other.compiled = files("two", "one");
  assert_eq!(example.tests(&now, "packages"), 0);
  assert_eq!(example.tests(&now, "newer"), 2);

  // A failure counts, also when the test passed on the other branch.
  let total = TestId::new("shop", "total");
  example.record.insert(total, Entry::failed(20));
  assert_eq!(example.tests(&now, "packages"), 1);
}

#[test]
fn the_time_contains_the_recorded_compile() {
  let mut example = Example::new();
  assert_eq!(Forecast::everything(&example.record).millis, 30_040);

  example.record.compile_millis = 1_000;
  assert_eq!(Forecast::everything(&example.record).millis, 1_040);
}
