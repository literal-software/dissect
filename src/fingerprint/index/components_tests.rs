use super::*;

fn sorted(edges: &Edges) -> Vec<Vec<usize>> {
  let mut found = components(edges);

  for component in &mut found {
    component.sort_unstable();
  }

  found
}

#[test]
fn a_chain_comes_out_from_the_end() {
  assert_eq!(
    sorted(&[vec![1], vec![2], vec![]]),
    [vec![2], vec![1], vec![0]]
  );
}

#[test]
fn a_cycle_is_one_component() {
  assert_eq!(
    sorted(&[vec![1], vec![2], vec![0, 3], vec![]]),
    [vec![3], vec![0, 1, 2]]
  );
}

#[test]
fn a_shared_node_comes_out_once() {
  let found = sorted(&[vec![2], vec![2], vec![]]);
  assert_eq!(found, [vec![2], vec![0], vec![1]]);
}

#[test]
fn a_node_that_refers_to_itself_is_a_component() {
  assert_eq!(sorted(&[vec![0]]), [vec![0]]);
}

#[test]
fn a_deep_chain_does_not_overflow_the_stack() {
  let length = 200_000;
  let edges: Vec<_> = (0..length)
    .map(|node| {
      if node + 1 < length {
        vec![node + 1]
      } else {
        vec![]
      }
    })
    .collect();

  assert_eq!(components(&edges).len(), length);
}
