use std::env;
use std::thread;

fn main() {
  println!("{}", shop::receipt::heading());

  if env::args().nth(1).as_deref() == Some("wait") {
    wait();
  }
}

/// Stays open until a signal stops the program.
fn wait() {
  println!("open");

  loop {
    thread::park();
  }
}
