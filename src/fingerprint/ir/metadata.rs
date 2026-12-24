//! The debug metadata that says where each function is.

use std::collections::HashMap;

use crate::fingerprint::SourceLine;

/// The files and the functions of the debug metadata.
#[derive(Default)]
pub(super) struct Metadata {
  files: HashMap<String, String>,
  functions: HashMap<String, (String, u32)>,
}

impl Metadata {
  /// Adds a line such as `!12 = !DIFile(...)`. Other metadata is ignored.
  pub fn add(&mut self, line: &str) {
    if line.contains("!DISubprogram(") {
      self.add_function(line);
    } else if line.contains(" = !DIFile(") {
      self.add_file(line);
    }
  }

  /// The line where the function starts.
  pub fn source_of(&self, symbol: &str) -> Option<SourceLine> {
    let (file, line) = self.functions.get(symbol)?;

    Some(SourceLine {
      file: self.files.get(file)?.clone(),
      line: *line,
    })
  }

  fn add_file(&mut self, line: &str) {
    let id = line.split(' ').next();

    if let (Some(id), Some(name)) = (id, quoted(line, "filename: \"")) {
      self.files.insert(id.to_owned(), name.to_owned());
    }
  }

  fn add_function(&mut self, line: &str) {
    let symbol = quoted(line, "linkageName: \"");
    let file = field(line, " file: ");
    let number = field(line, " line: ").and_then(|line| line.parse().ok());

    if let (Some(symbol), Some(file), Some(number)) = (symbol, file, number) {
      let place = (file.to_owned(), number);
      self.functions.insert(symbol.to_owned(), place);
    }
  }
}

fn quoted<'a>(line: &'a str, start: &str) -> Option<&'a str> {
  line.split_once(start)?.1.split('"').next()
}

fn field<'a>(line: &'a str, start: &str) -> Option<&'a str> {
  line.split_once(start)?.1.split([',', ')']).next()
}
