use super::*;

fn groups(count: usize) -> Vec<Group> {
  let mut groups: Vec<_> = (1..count)
    .map(|number| Group {
      flags: vec!["--test".to_owned(), format!("test-{number}")],
      effort: 1,
    })
    .collect();

  groups.push(Group {
    flags: vec!["--lib".to_owned()],
    effort: 5,
  });
  groups
}

fn loads(shards: &[Vec<Group>]) -> Vec<u64> {
  let shards = shards.iter();
  shards
    .map(|it| it.iter().map(|group| group.effort).sum())
    .collect()
}

#[test]
fn a_shard_reads_its_number_and_the_total() {
  let shard: Shard = "2/3".parse().unwrap();
  assert_eq!(shard.to_string(), "2/3");

  for text in ["", "2", "0/3", "4/3", "a/3", "1/0"] {
    assert!(text.parse::<Shard>().is_err(), "{text}");
  }
}

#[test]
fn each_group_is_in_exactly_one_shard() {
  for total in 1..=7 {
    let picked = (1..=total).flat_map(|number| {
      let shard = Shard { number, total };
      shard.pick(groups(20)).unwrap()
    });
    let mut flags: Vec<_> = picked.map(|it| it.flags).collect();
    flags.sort();

    let mut all: Vec<_> = groups(20).into_iter().map(|it| it.flags).collect();
    all.sort();
    assert_eq!(flags, all);
  }
}

#[test]
fn the_shards_have_about_the_same_amount_of_work() {
  assert_eq!(loads(&divide(groups(20), 3)), [8, 8, 8]);
}

#[test]
fn a_new_program_moves_few_others() {
  for count in 10..40 {
    let before = divide(groups(count), 3);
    let after = divide(groups(count + 1), 3);

    let stayed: usize = before
      .iter()
      .zip(&after)
      .map(|(old, new)| old.iter().filter(|it| new.contains(it)).count())
      .sum();
    assert!(count - stayed <= 4, "{} of {count} moved", count - stayed);
  }
}

#[test]
fn no_shard_is_empty() {
  for count in 3..12 {
    let shards = divide(groups(count), 3);
    assert!(shards.iter().all(|it| !it.is_empty()), "{count}");
  }

  let shard = Shard {
    number: 1,
    total: 3,
  };
  assert!(shard.pick(groups(2)).is_err());
}
