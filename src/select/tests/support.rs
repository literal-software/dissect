//! A small project and its record, for the tests of this module.

use std::collections::{BTreeSet, HashSet};

use crate::fingerprint::{
  Definition, Digest, Index, Role, Summary, reference_of,
};
use crate::project::{Dependencies, Environment, Files, Named, Settings};
use crate::record::{Record, Snapshot, TestId, Trace};

/// A project with counted functions, each given as a name and its code.
pub(super) struct Project {
  pub index: Index,
  pub environment: Environment,
  files: Files,
  sources: HashSet<String>,
  named: Named,
  settings: Settings,
}

impl Project {
  pub fn new(functions: &[(&str, &str)]) -> Self {
    let definitions = functions
      .iter()
      .map(|(name, code)| Definition {
        symbol: (*name).to_owned(),
        digest: Digest::of(code),
        references: Vec::new(),
        role: Role::Counted,
        source: None,
      })
      .collect();
    let summary = Summary {
      definitions,
      unit: String::new(),
      sources: Vec::new(),
      millis: 0,
    };

    Self {
      index: Index::new(vec![summary], &Dependencies::default()),
      environment: Environment::default(),
      files: Files::default(),
      sources: HashSet::new(),
      named: Named::default(),
      settings: Settings::default(),
    }
  }

  pub fn snapshot(&self) -> Snapshot<'_> {
    Snapshot {
      environment: &self.environment,
      index: &self.index,
      compile_millis: 0,
      files: &self.files,
      dependencies: Digest::of(""),
      compiled: &self.sources,
      sources: &self.sources,
      named: &self.named,
      settings: &self.settings,
    }
  }
}

pub(super) fn tests(names: &[&str]) -> BTreeSet<TestId> {
  names.iter().map(|name| TestId::new("app", name)).collect()
}

pub(super) fn trace(test: &str, passed: bool, functions: &[&str]) -> Trace {
  Trace {
    test: TestId::new("app", test),
    passed,
    millis: 5,
    functions: functions.iter().map(|it| reference_of(it)).collect(),
  }
}

/// `one` ran `f`, `two` ran `f` and `g`, and `red` failed.
pub(super) fn record(project: &Project) -> Record {
  let mut record = Record::default();
  let traces = vec![
    trace("one", true, &["f"]),
    trace("two", true, &["f", "g"]),
    trace("red", false, &["f"]),
  ];

  record.update(project.snapshot(), &tests(&["one", "two", "red"]), traces);
  record
}

/// The functions of the first state.
pub(super) const BEFORE: [(&str, &str); 2] = [("f", "1"), ("g", "1")];
