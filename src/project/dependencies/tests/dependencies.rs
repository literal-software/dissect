use super::*;

fn package(id: &str) -> PackageId {
  PackageId {
    repr: id.to_owned(),
  }
}

/// `app` uses `middle`, which uses `lowest`. `other` stands alone.
fn resolve(features: &[&str]) -> cargo_metadata::Resolve {
  let node = |id: &str, dependencies: &[&str], features: &[&str]| {
    serde_json::json!({
      "id": id,
      "dependencies": dependencies,
      "deps": [],
      "features": features,
    })
  };

  serde_json::from_value(serde_json::json!({
    "root": null,
    "nodes": [
      node("app", &["middle", "other"], &[]),
      node("middle", &["lowest"], &[]),
      node("lowest", &[], features),
      node("other", &[], &[]),
    ],
  }))
  .unwrap()
}

/// The digest of a package when `lowest` has this version and features.
fn digest_of(name: &str, version: &str, features: &[&str]) -> Digest {
  let names = ["middle", "lowest", "other"].map(package);
  let own = names
    .iter()
    .map(|id| {
      (
        id,
        Digest::of(if id.repr == "lowest" { version } else { "1" }),
      )
    })
    .collect();

  Graph::new(&resolve(features), own).reach(&package(name))
}

#[test]
fn a_new_version_changes_every_crate_above_it() {
  for name in ["lowest", "middle"] {
    assert_ne!(
      digest_of(name, "1", &[]),
      digest_of(name, "2", &[]),
      "{name}"
    );
  }

  assert_eq!(digest_of("other", "1", &[]), digest_of("other", "2", &[]));
}

#[test]
fn a_new_feature_changes_every_crate_above_it() {
  let (before, after) = (&[], &["std"]);
  assert_ne!(
    digest_of("middle", "1", before),
    digest_of("middle", "1", after)
  );
}
