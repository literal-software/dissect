use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::thread;

use shop::cart::Item;
use shop::receipt::{self, CLOSED, Printer};

fn tea() -> Item {
  Item { label: "tea".to_owned(), price: 3 }
}

#[test]
fn heading() {
  assert_eq!(receipt::heading(), "RECEIPT");
}

#[test]
fn footer() {
  assert_eq!(receipt::footer(), "Thank you");
}

#[test]
fn currency() {
  assert_eq!(receipt::currency(), "EUR");
}

#[test]
fn row() {
  assert_eq!(receipt::row(&tea()), "tea: 3");
}

#[test]
fn describe() {
  let text = receipt::describe(&tea());
  assert_eq!(text, "Item { label: \"tea\", price: 3 }");
}

#[test]
fn closes() {
  drop(Printer);
  assert_eq!(CLOSED.get(), 1);
}

#[test]
fn row_in_a_thread() {
  let row = thread::spawn(|| receipt::row(&tea())).join().unwrap();
  assert_eq!(row, "tea: 3");
}

#[test]
fn heading_in_a_process() {
  let output = Command::new(env!("CARGO_BIN_EXE_shop")).output().unwrap();
  assert_eq!(output.stdout, b"RECEIPT\n");
}

#[test]
fn heading_in_a_stopped_process() {
  let mut program = Command::new(env!("CARGO_BIN_EXE_shop"))
    .arg("wait")
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();
  let output = BufReader::new(program.stdout.take().unwrap());
  let lines: Vec<_> = output.lines().take(2).map(Result::unwrap).collect();

  // The program ends without its exit handlers.
  program.kill().unwrap();
  program.wait().unwrap();
  assert_eq!(lines, ["RECEIPT", "open"]);
}
