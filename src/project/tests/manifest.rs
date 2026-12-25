use super::*;

const MANIFEST: &str = r#"
[package]
name = "app"
version = "0.1.0"

[package.metadata.dissect]
ignore = ["docs/**"]

[features]
fast = []

[dependencies]
serde = "1"

[target.'cfg(unix)'.dependencies]
libc = "0.2"

[lints.rust]
unused = "warn"

[profile.test]
opt-level = 1
"#;

fn settings_with(before: &str, after: &str) -> String {
  assert!(MANIFEST.contains(before));
  build_settings(&MANIFEST.replace(before, after)).unwrap()
}

#[test]
fn a_dependency_a_lint_and_a_comment_are_left_out() {
  let same = build_settings(MANIFEST).unwrap();

  assert_eq!(settings_with("serde = \"1\"", "serde = \"2\""), same);
  assert_eq!(settings_with("libc = \"0.2\"", "libc = \"0.3\""), same);
  assert_eq!(settings_with("\"warn\"", "\"deny\""), same);
  assert_eq!(settings_with("docs/**", "notes/**"), same);
  assert_eq!(settings_with("[features]", "# One\n[features]"), same);
}

#[test]
fn the_version_a_feature_and_a_profile_stay() {
  let same = build_settings(MANIFEST).unwrap();

  assert_ne!(settings_with("0.1.0", "0.2.0"), same);
  assert_ne!(settings_with("fast = []", "fast = [\"serde/rc\"]"), same);
  assert_ne!(settings_with("opt-level = 1", "opt-level = 2"), same);
}

#[test]
fn the_fields_for_a_registry_are_left_out() {
  let same = build_settings(MANIFEST).unwrap();
  let version = "version = \"0.1.0\"";

  for field in [
    "keywords = [\"shop\"]",
    "categories = [\"finance\"]",
    "documentation = \"https://example.com\"",
    "publish = false",
  ] {
    let with_field = format!("{version}\n{field}");
    assert_eq!(settings_with(version, &with_field), same, "{field}");
  }

  let badges = "[badges]\nmaintenance = { status = \"none\" }\n\n[features]";
  assert_eq!(settings_with("[features]", badges), same);
}

#[test]
fn the_shared_fields_for_a_registry_are_left_out() {
  let shared = "[workspace.package]\nedition = \"2024\"\n";
  let same = build_settings(shared).unwrap();
  let listed = format!("{shared}keywords = [\"shop\"]\npublish = false\n");

  assert_eq!(build_settings(&listed).unwrap(), same);
}

#[test]
fn a_field_that_a_build_can_read_stays() {
  let same = build_settings(MANIFEST).unwrap();
  let version = "version = \"0.1.0\"";

  for field in ["description = \"A shop\"", "repository = \"https://x.y\""] {
    let with_field = format!("{version}\n{field}");
    assert_ne!(settings_with(version, &with_field), same, "{field}");
  }
}

#[test]
fn a_syntax_error_is_an_error() {
  assert!(build_settings("[package").is_err());
}
