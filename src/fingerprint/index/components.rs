//! Strongly connected components of the call graph.

/// Edges by node: `graph[n]` lists the nodes that `n` refers to.
pub(super) type Edges = [Vec<usize>];

/// Groups the nodes that can reach each other. A group comes after every
/// group that it refers to, so one pass can fold values upwards.
pub(super) fn components(edges: &Edges) -> Vec<Vec<usize>> {
  let mut search = Search::new(edges);

  for node in 0..edges.len() {
    if search.order[node] == UNSEEN {
      search.visit(node);
    }
  }

  search.components
}

const UNSEEN: usize = usize::MAX;

/// Tarjan's algorithm with an explicit stack: a call graph is deep enough to
/// overflow the stack of a thread.
struct Search<'a> {
  edges: &'a Edges,
  order: Vec<usize>,
  lowest: Vec<usize>,
  waiting: Vec<bool>,
  path: Vec<usize>,
  seen: usize,
  components: Vec<Vec<usize>>,
}

impl<'a> Search<'a> {
  fn new(edges: &'a Edges) -> Self {
    Self {
      edges,
      order: vec![UNSEEN; edges.len()],
      lowest: vec![UNSEEN; edges.len()],
      waiting: vec![false; edges.len()],
      path: Vec::new(),
      seen: 0,
      components: Vec::new(),
    }
  }

  fn visit(&mut self, root: usize) {
    let mut calls = vec![(root, 0)];
    self.enter(root);

    while let Some((node, next)) = calls.last_mut() {
      let node = *node;

      let Some(&target) = self.edges[node].get(*next) else {
        calls.pop();
        self.leave(node, calls.last().map(|call| call.0));
        continue;
      };

      *next += 1;

      if self.order[target] == UNSEEN {
        self.enter(target);
        calls.push((target, 0));
      } else if self.waiting[target] {
        self.lowest[node] = self.lowest[node].min(self.order[target]);
      }
    }
  }

  fn enter(&mut self, node: usize) {
    self.order[node] = self.seen;
    self.lowest[node] = self.seen;
    self.seen += 1;

    self.path.push(node);
    self.waiting[node] = true;
  }

  fn leave(&mut self, node: usize, caller: Option<usize>) {
    if self.lowest[node] == self.order[node] {
      self.close(node);
    }

    if let Some(caller) = caller {
      self.lowest[caller] = self.lowest[caller].min(self.lowest[node]);
    }
  }

  /// Takes the component whose first visited node is `root` off the path.
  fn close(&mut self, root: usize) {
    let start = self.path.iter().rposition(|node| *node == root);
    let component = self.path.split_off(start.unwrap_or_default());

    for node in &component {
      self.waiting[*node] = false;
    }

    self.components.push(component);
  }
}

#[cfg(test)]
#[path = "components_tests.rs"]
mod tests;
