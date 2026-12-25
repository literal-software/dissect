use clap::CommandFactory;

use super::*;

fn parse(line: &str) -> Result<Command, clap::Error> {
  let words = ["cargo", "dissect"].into_iter().chain(line.split(' '));
  Cargo::try_parse_from(words).map(|Cargo::Dissect(it)| it.command)
}

#[test]
fn the_command_line_is_consistent() {
  Cargo::command().debug_assert();
}

#[test]
fn arguments_after_two_dashes_go_to_the_runner() {
  let Command::Run(options) = parse("run --no-record -- -j 4").unwrap() else {
    panic!("this is a run");
  };

  assert!(options.no_record);
  assert_eq!(options.arguments, ["-j", "4"]);
}

#[test]
fn a_chunk_needs_a_plan() {
  assert!(parse("run --chunk 1").is_err());
  assert!(parse("run --chunk 1 --plan p").is_ok());
}

#[test]
fn a_report_shows_ten_lines_or_the_requested_number() {
  let top = |line| match parse(line).unwrap() {
    Command::Report(options) => options.top.get(),
    _ => panic!("this is a report"),
  };

  assert_eq!(top("report"), 10);
  assert_eq!(top("report --json"), 10);
  assert_eq!(top("report --top 3"), 3);
  assert!(parse("report --top 0").is_err());
  assert!(parse("report --top 3 --json").is_err());
}
