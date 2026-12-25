use super::*;

#[test]
fn the_code_of_apple_has_aligned_sections() {
  let options = options_for(true);

  assert_eq!(options.len(), 3);
  assert!(options.iter().all(|it| it.contains("-sectalign,__DATA,")));
}

#[test]
fn the_code_of_another_platform_has_movable_counters() {
  assert_eq!(
    options_for(false),
    ["-Cllvm-args=-runtime-counter-relocation"]
  );
}
