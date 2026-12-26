//! Changes one thing in a project and compares the selected tests with the
//! tests that use it.

use std::fs;

use crate::support::{Project, names};

const CART: &str = "shop/src/cart.rs";
const RECEIPT: &str = "shop/src/receipt.rs";
const SHIPPING: &str = "shop/src/shipping.rs";

/// Records the project, makes one edit and checks the selection.
#[track_caller]
fn check(file: &str, before: &str, after: &str, expected: &[&str]) {
  let project = Project::recorded();
  project.edit(file, before, after);
  assert_eq!(project.selected(), names(expected));
}

#[test]
fn a_comment_selects_nothing() {
  check(
    CART,
    "/// The highest",
    "// One line.\n\n/// The highest",
    &[],
  );
}

#[test]
fn a_function_selects_its_tests() {
  check(
    CART,
    "price).sum()",
    "price).sum::<u32>() + 1",
    &["cart total"],
  );
}

#[test]
fn a_constant_selects_the_tests_of_its_users() {
  let users = ["cart total", "cart limit"];
  check(CART, "LIMIT: usize = 3", "LIMIT: usize = 2", &users);
}

#[test]
fn a_static_selects_the_tests_of_its_users() {
  check(CART, "[0, 0, 5, 10]", "[1, 0, 5, 10]", &["cart discount"]);
}

#[test]
fn a_static_with_a_file_name_selects_the_tests_of_its_users() {
  let page = "pub struct Page {\n  file: &'static str,\n  lines: u32,\n  \
              columns: u32,\n}\n\npub static PAGE: Page =\n  \
              Page { file: \"src/main.rs\", lines: 700, columns: 80 };\n\n";
  let discounts = "/// The discount for";

  let project = Project::new();
  project.edit(CART, discounts, &format!("{page}{discounts}"));
  project.edit(
    CART,
    "DISCOUNTS[self.items.len()]",
    "DISCOUNTS[self.items.len()].min(PAGE.lines + PAGE.columns)",
  );
  project.succeed(&["run"]);

  project.edit(CART, "lines: 700", "lines: 600");
  assert_eq!(project.selected(), names(&["cart discount"]));
}

#[test]
fn a_lazy_static_selects_the_tests_of_its_users() {
  check(CART, "\"Hello\"", "\"Hi\"", &["cart greets"]);
}

#[test]
fn a_generic_function_selects_the_tests_that_use_it() {
  check(
    CART,
    "*value > found",
    "*value >= found",
    &["cart largest_number"],
  );
}

#[test]
fn a_method_behind_a_trait_object_selects_its_tests() {
  check(SHIPPING, "9 + weight", "8 + weight", &["shipping courier"]);
}

#[test]
fn a_default_method_selects_the_tests_of_each_type() {
  let users = ["shipping post_days", "shipping courier_days"];
  check(SHIPPING, "    3\n", "    4\n", &users);
}

#[test]
fn a_method_that_replaces_a_default_selects_the_tests_of_its_type() {
  // The other test calls through the method table, which changed too.
  let users = ["shipping courier", "shipping courier_days"];
  let method = "9 + weight\n  }\n\n  fn days(&self) -> u32 {\n    1";
  check(SHIPPING, "9 + weight", method, &users);
}

#[test]
fn a_macro_selects_the_tests_of_its_users() {
  let users = ["receipt row", "receipt row_in_a_thread"];
  check(RECEIPT, "\"{}: {}\"", "\"{} = {}\"", &users);
}

#[test]
fn a_procedural_macro_selects_the_tests_of_its_users() {
  let users = [
    "receipt heading",
    "receipt heading_in_a_process",
    "receipt heading_in_a_stopped_process",
  ];
  check("labels/src/lib.rs", "RECEIPT", "BILL", &users);
}

#[test]
fn a_program_that_a_signal_stops_selects_the_test_that_started_it() {
  let user = ["receipt heading_in_a_stopped_process"];
  check("shop/src/main.rs", "\"open\"", "\"shut\"", &user);
}

#[test]
fn a_destructor_selects_the_tests_that_drop_the_value() {
  check(
    RECEIPT,
    "CLOSED.get() + 1",
    "CLOSED.get() + 2",
    &["receipt closes"],
  );
}

#[test]
fn an_included_file_selects_the_tests_of_its_users() {
  check(
    "shop/src/footer.txt",
    "Thank you",
    "Bye",
    &["receipt footer"],
  );
}

#[test]
fn generated_code_selects_the_tests_of_its_users() {
  check("shop/build.rs", "EUR", "USD", &["receipt currency"]);
}

#[test]
fn a_data_file_selects_the_tests_of_its_rule() {
  check("shop/data/prices.txt", "tea 3", "tea 4", &["files prices"]);
}

/// Removes the settings of the sample and records every test.
fn recorded_with(settings: &str) -> Project {
  let project = Project::new();
  let path = project.path("Cargo.toml");
  let text = fs::read_to_string(&path).unwrap();
  let (workspace, _) = text.split_once("[workspace.metadata").unwrap();

  fs::write(&path, format!("{workspace}{settings}")).unwrap();
  fs::write(project.path("notes.txt"), "one").unwrap();
  project.succeed(&["run"]);
  project
}

#[test]
fn a_file_that_no_code_names_selects_nothing() {
  let project = recorded_with("");

  project.edit("notes.txt", "one", "two");
  assert_eq!(project.selected(), names(&[]));
}

#[test]
fn a_file_that_the_code_names_selects_without_a_rule() {
  let project = recorded_with("");

  project.edit("shop/data/prices.txt", "tea 3", "tea 4");
  assert!(project.selected().contains("files prices"));
}

#[test]
fn a_deleted_file_that_the_code_names_selects_its_tests() {
  let project = recorded_with("");

  fs::remove_file(project.path("shop/data/prices.txt")).unwrap();
  assert!(project.selected().contains("files prices"));
}

#[test]
fn a_file_that_the_code_names_anew_selects_only_the_changed_test() {
  let project = recorded_with("");

  let read = "std::fs::read(\"../notes.txt\").unwrap();\n  let text =";
  project.edit("shop/tests/files.rs", "let text =", read);
  assert_eq!(project.selected(), names(&["files prices"]));
}

#[test]
fn a_watched_file_selects_every_test() {
  let settings = "[workspace.metadata.dissect]\nwatch = [\"*.txt\"]\n";
  let project = recorded_with(settings);

  project.edit("notes.txt", "one", "two");
  assert!(project.selected().contains("cart total"));
}

/// Excludes a function of the sample and records every test.
fn recorded_with_mark() -> Project {
  let project = Project::new();
  add_mark(&project);
  project.succeed(&["run"]);
  project
}

fn add_mark(project: &Project) {
  project.edit(RECEIPT, ROW, &format!("{MARK}{ROW}"));
}

fn remove_debug_information(project: &Project) {
  let profile = "[profile.dev]\ndebug = false\n\n[workspace]\n";
  project.edit("Cargo.toml", "[workspace]\n", profile);
}

const MARK: &str = "// dissect: ignore\n";
const ROW: &str = "pub fn row(";
const ROW_BODY: &str = "line!(item.label, item.price)";

#[test]
fn a_marked_function_selects_nothing() {
  let project = recorded_with_mark();

  let closure = "Some(item).map(|it| line!(it.label, 9)).unwrap()";
  project.edit(RECEIPT, ROW_BODY, closure);
  assert_eq!(project.selected(), names(&[]));

  // The function beside it has no mark.
  project.edit(RECEIPT, "{item:?}", "{item:#?}");
  assert_eq!(project.selected(), names(&["receipt describe"]));
}

#[test]
fn a_mark_counts_without_debug_information() {
  let project = Project::new();
  remove_debug_information(&project);
  add_mark(&project);
  project.succeed(&["run"]);

  project.edit(RECEIPT, ROW_BODY, "line!(item.label, 9)");
  assert_eq!(project.selected(), names(&[]));

  // The function beside it has no mark.
  project.edit(RECEIPT, "{item:?}", "{item:#?}");
  assert_eq!(project.selected(), names(&["receipt describe"]));
}

#[test]
fn the_first_mark_counts_without_debug_information() {
  let project = Project::new();
  remove_debug_information(&project);
  project.succeed(&["run"]);

  add_mark(&project);
  assert_eq!(project.selected(), names(&[]));

  project.edit(RECEIPT, ROW_BODY, "line!(item.label, 9)");
  assert_eq!(project.selected(), names(&[]));
}

#[test]
fn a_change_counts_again_without_its_mark() {
  let project = recorded_with_mark();
  project.edit(RECEIPT, ROW_BODY, "line!(item.label, 9)");
  project.succeed(&["run"]);

  project.edit(RECEIPT, MARK, "");
  let expected = names(&["receipt row", "receipt row_in_a_thread"]);
  assert_eq!(project.selected(), expected);
}

#[test]
fn a_field_in_derived_code_selects_the_tests_that_print_it() {
  let project = Project::recorded();
  project.edit(CART, "label: String", "name: String");
  project.edit(RECEIPT, "item.label", "item.name");
  project.edit("shop/tests/cart.rs", "label:", "name:");
  project.edit("shop/tests/receipt.rs", "label:", "name:");

  let selected = project.selected();
  assert!(selected.contains("receipt describe"), "{selected:?}");
}

#[test]
fn a_module_that_is_left_out_selects_nothing() {
  // On Windows, the module is compiled, and no function uses it.
  check("shop/src/windows.rs", "\\r\\n", "\\n", &[]);
}

#[test]
fn a_dependency_selects_the_tests_that_call_it() {
  check(
    "units/src/lib.rs",
    "next_multiple_of(1)",
    "next_multiple_of(2)",
    &["shipping post"],
  );
}

#[test]
fn a_feature_of_a_dependency_selects_the_tests_that_call_it() {
  let project = Project::recorded();
  project.edit(
    "units/Cargo.toml",
    "[package]",
    "[features]\nfast = []\n\n[package]",
  );
  project.succeed(&["run"]);
  project.edit(
    "shop/Cargo.toml",
    "path = \"../units\"",
    "path = \"../units\", features = [\"fast\"]",
  );

  assert_eq!(project.selected(), names(&["shipping post"]));
}

#[test]
fn a_lint_and_a_comment_in_a_manifest_select_nothing() {
  let lint = "# A note.\n[lints.rust]\nunused = \"warn\"\n\n[dependencies]";
  check("shop/Cargo.toml", "[dependencies]", lint, &[]);
}

#[test]
fn a_field_for_a_registry_in_a_manifest_selects_nothing() {
  let listing = "keywords = [\"shop\"]\npublish = false\n\n[dependencies]";
  check("shop/Cargo.toml", "[dependencies]", listing, &[]);
}

#[test]
fn a_package_version_selects_everything() {
  let project = Project::recorded();
  project.edit("shop/Cargo.toml", "0.1.0", "0.1.1");
  assert_eq!(project.selected().len(), 19);
}

#[test]
fn a_new_test_is_selected() {
  let test = "#[test]\nfn new() {}\n\n#[test]\nfn total()";
  check(
    "shop/tests/cart.rs",
    "#[test]\nfn total()",
    test,
    &["cart new"],
  );
}

#[test]
fn a_package_outside_the_build_selects_nothing() {
  let project = Project::new();
  project.edit("Cargo.toml", "\"shop\"]", "\"shop\", \"tools\"]");
  fs::create_dir_all(project.path("tools/src")).unwrap();
  fs::write(
    project.path("tools/Cargo.toml"),
    "[package]\nname = \"tools\"\nedition = \"2024\"\n",
  )
  .unwrap();
  fs::write(project.path("tools/src/lib.rs"), "mod hammer;\n").unwrap();
  fs::write(project.path("tools/src/hammer.rs"), "// One\n").unwrap();

  let options = ["--package", "shop"];
  project.succeed(&[&["run"], &options[..]].concat());
  project.edit("tools/src/hammer.rs", "One", "Two");
  assert_eq!(project.selected_by(&options), names(&[]));
}
