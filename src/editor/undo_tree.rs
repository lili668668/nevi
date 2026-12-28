//! Vim's undo tree (`:h undo-tree`): `u` and `CTRL-R` follow the branch used
//! last, `g-` and `g+` go through the states in the order they were made.

use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone)]
struct Node<T> {
    parent: Option<u64>,
    /// The steps made from the state this one leads to, the one `CTRL-R`
    /// takes first.
    branches: Vec<u64>,
    step: T,
}

/// The way to a state: so many steps back, and then forward to the step with
/// the number `target`, when it lies on another side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Route {
    pub(super) back: usize,
    pub(super) target: Option<u64>,
}

/// Steps numbered in the order they were made. The state before all of them
/// has the number zero.
#[derive(Debug, Clone)]
pub(super) struct UndoTree<T> {
    nodes: BTreeMap<u64, Node<T>>,
    first_branches: Vec<u64>,
    /// The branch in use, from its first step to its tip.
    path: VecDeque<u64>,
    /// How many steps of `path` the text holds.
    applied: usize,
    last_number: u64,
}

impl<T> Default for UndoTree<T> {
    fn default() -> Self {
        Self {
            nodes: BTreeMap::new(),
            first_branches: Vec::new(),
            path: VecDeque::new(),
            applied: 0,
            last_number: 0,
        }
    }
}

impl<T> UndoTree<T> {
    /// Add a step made in the state shown, keeping at most `max_steps` in all.
    /// What could be redone from there stays as another branch.
    pub(super) fn add(&mut self, step: T, max_steps: usize) {
        self.last_number += 1;
        let number = self.last_number;
        let parent = self.current_number();
        self.branches_of(parent).insert(0, number);
        self.nodes.insert(
            number,
            Node {
                parent,
                branches: Vec::new(),
                step,
            },
        );
        self.path.truncate(self.applied);
        self.path.push_back(number);
        self.applied += 1;
        while self.nodes.len() > max_steps {
            self.drop_oldest();
        }
    }

    /// Vim's way of making room: the branch from the oldest state that was
    /// used longest ago goes as a whole, and when there is only the one in
    /// use, its first step.
    fn drop_oldest(&mut self) {
        if self.first_branches.len() > 1 {
            let mut doomed: Vec<u64> = self.first_branches.pop().into_iter().collect();
            while let Some(number) = doomed.pop() {
                if let Some(node) = self.nodes.remove(&number) {
                    doomed.extend(node.branches);
                }
            }
            return;
        }
        let Some(node) = self
            .path
            .pop_front()
            .and_then(|number| self.nodes.remove(&number))
        else {
            return;
        };
        self.applied = self.applied.saturating_sub(1);
        for number in &node.branches {
            if let Some(child) = self.nodes.get_mut(number) {
                child.parent = None;
            }
        }
        self.first_branches = node.branches;
    }

    fn branches_of(&mut self, parent: Option<u64>) -> &mut Vec<u64> {
        match parent.and_then(|number| self.nodes.get_mut(&number)) {
            Some(node) => &mut node.branches,
            None => &mut self.first_branches,
        }
    }

    fn current_number(&self) -> Option<u64> {
        self.applied
            .checked_sub(1)
            .and_then(|index| self.path.get(index))
            .copied()
    }

    /// The step to undo, which the text then no longer holds.
    pub(super) fn step_back(&mut self) -> Option<&T> {
        let number = self.current_number()?;
        self.applied -= 1;
        self.nodes.get(&number).map(|node| &node.step)
    }

    /// The step to redo, which the text then holds.
    pub(super) fn step_forward(&mut self) -> Option<&T> {
        let number = *self.path.get(self.applied)?;
        self.applied += 1;
        self.nodes.get(&number).map(|node| &node.step)
    }

    /// The last step the text holds.
    pub(super) fn current_mut(&mut self) -> Option<&mut T> {
        let number = self.current_number()?;
        self.nodes.get_mut(&number).map(|node| &mut node.step)
    }

    /// The step `CTRL-R` would take.
    pub(super) fn next_mut(&mut self) -> Option<&mut T> {
        let number = *self.path.get(self.applied)?;
        self.nodes.get_mut(&number).map(|node| &mut node.step)
    }

    pub(super) fn undo_len(&self) -> usize {
        self.applied
    }

    pub(super) fn redo_len(&self) -> usize {
        self.path.len() - self.applied
    }

    /// The way to the state `count` changes older or newer than the one
    /// shown, or to the oldest or newest one there is. `None` when the state
    /// shown is that one.
    pub(super) fn route(&self, newer: bool, count: usize) -> Option<Route> {
        let current = self.current_number().unwrap_or(0);
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        let target = if newer {
            let wanted = current.saturating_add(count);
            let found = self.nodes.range(wanted..).next();
            let newest = || self.nodes.range(current + 1..).next_back();
            Some(*found.or_else(newest)?.0)
        } else {
            if current == 0 {
                return None;
            }
            let wanted = current.saturating_sub(count);
            self.nodes
                .range(..=wanted)
                .next_back()
                .map(|(&number, _)| number)
        };
        let way = target.map_or_else(Vec::new, |number| self.way_to(number));
        let shared = way
            .iter()
            .zip(self.path.iter().take(self.applied))
            .take_while(|(a, b)| a == b)
            .count();
        Some(Route {
            back: self.applied - shared,
            target: target.filter(|_| way.len() > shared),
        })
    }

    /// The numbers of the steps from the oldest state to the one after step
    /// `number`.
    fn way_to(&self, number: u64) -> Vec<u64> {
        let mut way = Vec::new();
        let mut at = Some(number);
        while let Some(number) = at {
            way.push(number);
            at = self.nodes.get(&number).and_then(|node| node.parent);
        }
        way.reverse();
        way
    }

    /// Make the branch through step `target` the one in use, once the steps
    /// that are not on it are undone. Returns how many steps forward reach
    /// the state after `target`.
    pub(super) fn turn_to(&mut self, target: u64) -> usize {
        let way = self.way_to(target);
        let mut parent = None;
        for &number in &way {
            let branches = self.branches_of(parent);
            if let Some(index) = branches.iter().position(|&branch| branch == number) {
                branches[..=index].rotate_right(1);
            }
            parent = Some(number);
        }
        self.path = way.iter().copied().collect();
        let mut tip = target;
        while let Some(&next) = self.nodes.get(&tip).and_then(|node| node.branches.first()) {
            self.path.push_back(next);
            tip = next;
        }
        way.len().saturating_sub(self.applied)
    }
}

#[cfg(test)]
mod tests {
    use super::{Route, UndoTree};

    const MANY: usize = 100;

    fn tree_of(steps: &[char], max_steps: usize) -> UndoTree<char> {
        let mut tree = UndoTree::default();
        for &step in steps {
            tree.add(step, max_steps);
        }
        tree
    }

    /// Travel as the editor does, and give the steps the text then holds.
    fn travel(tree: &mut UndoTree<char>, newer: bool, count: usize) {
        let Some(route) = tree.route(newer, count) else {
            return;
        };
        for _ in 0..route.back {
            tree.step_back();
        }
        if let Some(target) = route.target {
            for _ in 0..tree.turn_to(target) {
                tree.step_forward();
            }
        }
    }

    fn held(tree: &UndoTree<char>) -> String {
        tree.path
            .iter()
            .take(tree.applied)
            .map(|number| tree.nodes[number].step)
            .collect()
    }

    /// `a` and `b`, undo both, then `c`.
    fn two_branches() -> UndoTree<char> {
        let mut tree = tree_of(&['a', 'b'], MANY);
        tree.step_back();
        tree.step_back();
        tree.add('c', MANY);
        tree
    }

    #[test]
    fn a_step_after_undo_keeps_the_older_branch_in_time_order() {
        let mut tree = two_branches();
        assert_eq!(held(&tree), "c");
        travel(&mut tree, false, 1);
        assert_eq!(held(&tree), "ab");
        travel(&mut tree, false, 1);
        assert_eq!(held(&tree), "a");
        travel(&mut tree, false, 1);
        assert_eq!(held(&tree), "");
        assert_eq!(tree.route(false, 1), None);
        travel(&mut tree, true, 3);
        assert_eq!(held(&tree), "c");
        assert_eq!(tree.route(true, 1), None);
    }

    #[test]
    fn redo_follows_the_branch_used_last() {
        let mut tree = two_branches();
        travel(&mut tree, false, 1);
        tree.step_back();
        tree.step_back();
        assert_eq!(tree.redo_len(), 2);
        tree.step_forward();
        tree.step_forward();
        assert_eq!(held(&tree), "ab");
    }

    #[test]
    fn going_back_along_one_branch_needs_no_turn() {
        let tree = tree_of(&['a', 'b', 'c'], MANY);
        assert_eq!(
            tree.route(false, 2),
            Some(Route {
                back: 2,
                target: None
            })
        );
        assert_eq!(
            tree.route(false, 9),
            Some(Route {
                back: 3,
                target: None
            })
        );
    }

    #[test]
    fn the_bound_counts_all_branches_and_keeps_the_way_to_the_state_shown() {
        let mut tree = two_branches();
        tree.add('d', 3);
        assert_eq!(tree.nodes.len(), 2);
        assert_eq!(held(&tree), "cd");
        assert_eq!((tree.undo_len(), tree.redo_len()), (2, 0));

        tree.add('e', 3);
        tree.add('f', 3);
        assert_eq!(tree.nodes.len(), 3);
        assert_eq!(held(&tree), "def");
        travel(&mut tree, false, 9);
        assert_eq!(held(&tree), "");
        assert_eq!(tree.redo_len(), 3);
    }

    #[test]
    fn dropping_the_first_step_keeps_the_branches_made_after_it() {
        let mut tree = tree_of(&['a', 'b'], MANY);
        tree.step_back();
        tree.add('c', 2);
        assert_eq!(tree.nodes.len(), 2);
        assert_eq!(held(&tree), "c");
        travel(&mut tree, false, 1);
        assert_eq!(held(&tree), "b");
        travel(&mut tree, false, 1);
        assert_eq!(held(&tree), "");
    }
}
