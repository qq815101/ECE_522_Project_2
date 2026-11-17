//! Red-black tree.
//!
//! Rules kept after every insert and delete:
//! 1. The root is black.
//! 2. Every node is red or black.
//! 3. Empty children (leaves) count as black.
//! 4. A red node only has black children.
//! 5. Every path from the root to a leaf has the same number of black nodes.

use crate::tree::{search, BinaryTree, Link, Node, Side};
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Clone, Debug, PartialEq)]
pub enum NodeColor {
    Red,
    Black,
}

type Tree = Rc<RefCell<TreeNode<u32>>>;
type RedBlackTree = Option<Tree>;

pub struct TreeNode<T> {
    pub color: NodeColor,
    pub key: T,
    // A parent owns its children through `Rc`. If a child also owned its parent
    // through `Rc`, the two would keep each other alive forever (a reference
    // cycle). `Weak` points back to the parent without owning it.
    pub parent: Option<Weak<RefCell<TreeNode<u32>>>>,
    left: RedBlackTree,
    right: RedBlackTree,
}

impl Node for TreeNode<u32> {
    fn key(&self) -> u32 {
        self.key
    }

    fn child(&self, side: Side) -> Link<Self> {
        match side {
            Side::Left => self.left.clone(),
            Side::Right => self.right.clone(),
        }
    }

    fn label(&self) -> String {
        format!("{} ({:?})", self.key, self.color)
    }
}

// ---- small helpers for reading and changing nodes ----

fn child(node: &Tree, side: Side) -> RedBlackTree {
    node.borrow().child(side)
}

/// Makes `new_child` the child of `node` on `side`, and updates its parent pointer.
fn set_child(node: &Tree, side: Side, new_child: RedBlackTree) {
    if let Some(c) = &new_child {
        c.borrow_mut().parent = Some(Rc::downgrade(node));
    }
    match side {
        Side::Left => node.borrow_mut().left = new_child,
        Side::Right => node.borrow_mut().right = new_child,
    }
}

fn parent_of(node: &Tree) -> RedBlackTree {
    node.borrow().parent.as_ref().and_then(|p| p.upgrade())
}

/// Which side of `parent` the node `node` is on.
fn side_of(node: &Tree, parent: &Tree) -> Side {
    match &parent.borrow().left {
        Some(left) if Rc::ptr_eq(left, node) => Side::Left,
        _ => Side::Right,
    }
}

/// An empty child counts as black (rule 3).
fn color(node: &RedBlackTree) -> NodeColor {
    match node {
        Some(n) => n.borrow().color.clone(),
        None => NodeColor::Black,
    }
}

fn set_color(node: &Tree, color: NodeColor) {
    node.borrow_mut().color = color;
}

#[derive(Default)]
pub struct RBTree {
    root: RedBlackTree,
}

impl RBTree {
    pub fn new() -> Self {
        RBTree { root: None }
    }

    /// Puts `new` in the place of `old` (under `old`'s parent, or as the root).
    fn replace(&mut self, old: &Tree, new: RedBlackTree) {
        match parent_of(old) {
            Some(p) => set_child(&p, side_of(old, &p), new),
            None => {
                if let Some(n) = &new {
                    n.borrow_mut().parent = None;
                }
                self.root = new;
            }
        }
    }

    /// Rotates `node` down towards `side`; its child on the other side moves up.
    /// `rotate(node, Side::Left)` is the usual "left rotation".
    fn rotate(&mut self, node: &Tree, side: Side) {
        let Some(top) = child(node, side.other()) else {
            return;
        };
        self.replace(node, Some(top.clone()));
        set_child(node, side.other(), child(&top, side));
        set_child(&top, side, Some(node.clone()));
    }

    /// Restores the rules after inserting the red node `node`.
    /// The only rule that can be broken is rule 4: a red node with a red parent.
    fn fix_insert(&mut self, mut node: Tree) {
        while let Some(parent) = parent_of(&node) {
            if parent.borrow().color == NodeColor::Black {
                break;
            }
            // A red parent is never the root, so there is a grandparent.
            let Some(grandparent) = parent_of(&parent) else {
                break;
            };
            let parent_side = side_of(&parent, &grandparent);
            let uncle = child(&grandparent, parent_side.other());

            if let (NodeColor::Red, Some(uncle)) = (color(&uncle), uncle) {
                // Case 1: the uncle is red. Recolour, then check the grandparent.
                set_color(&parent, NodeColor::Black);
                set_color(&uncle, NodeColor::Black);
                set_color(&grandparent, NodeColor::Red);
                node = grandparent;
            } else {
                // Case 2: the uncle is black and the node is an "inner" child.
                // Rotate it to the outside so that case 3 applies.
                if side_of(&node, &parent) != parent_side {
                    self.rotate(&parent, parent_side);
                    node = parent;
                }
                // Case 3: the node is an "outer" child. Recolour and rotate the grandparent.
                if let Some(parent) = parent_of(&node) {
                    set_color(&parent, NodeColor::Black);
                }
                set_color(&grandparent, NodeColor::Red);
                self.rotate(&grandparent, parent_side.other());
                break;
            }
        }
        if let Some(root) = &self.root {
            set_color(root, NodeColor::Black); // rule 1
        }
    }

    /// Restores the rules after a black node was removed.
    /// The path through `parent`'s child on `side` is now one black node short.
    fn fix_delete(&mut self, mut parent: Tree, mut side: Side) {
        // The other side has at least one black node, so the sibling exists.
        while let Some(mut sibling) = child(&parent, side.other()) {
            if sibling.borrow().color == NodeColor::Red {
                // Case 1: red sibling. Rotate so that the sibling becomes black.
                set_color(&sibling, NodeColor::Black);
                set_color(&parent, NodeColor::Red);
                self.rotate(&parent, side);
                match child(&parent, side.other()) {
                    Some(s) => sibling = s,
                    None => break,
                }
            }

            let near = child(&sibling, side);
            let far = child(&sibling, side.other());

            if color(&near) == NodeColor::Black && color(&far) == NodeColor::Black {
                // Case 2: black sibling with two black children.
                // Make the sibling red, so both sides of `parent` are now equally short.
                set_color(&sibling, NodeColor::Red);
                if parent.borrow().color == NodeColor::Red {
                    set_color(&parent, NodeColor::Black); // a red parent absorbs the missing black
                    break;
                }
                // Otherwise the problem moves one level up.
                let Some(grandparent) = parent_of(&parent) else {
                    break;
                };
                side = side_of(&parent, &grandparent);
                parent = grandparent;
            } else {
                if color(&far) == NodeColor::Black {
                    // Case 3: only the near child is red. Rotate it to the far side.
                    if let Some(near) = &near {
                        set_color(near, NodeColor::Black);
                    }
                    set_color(&sibling, NodeColor::Red);
                    self.rotate(&sibling, side.other());
                    match child(&parent, side.other()) {
                        Some(s) => sibling = s,
                        None => break,
                    }
                }
                // Case 4: the far child is red. One rotation adds the missing black node.
                set_color(&sibling, parent.borrow().color.clone());
                set_color(&parent, NodeColor::Black);
                if let Some(far) = child(&sibling, side.other()) {
                    set_color(&far, NodeColor::Black);
                }
                self.rotate(&parent, side);
                break;
            }
        }
    }
}

impl BinaryTree for RBTree {
    type N = TreeNode<u32>;

    fn root(&self) -> &Link<Self::N> {
        &self.root
    }

    fn insert(&mut self, key: u32) -> bool {
        // 1. Walk down like a normal binary search tree to find the parent.
        let mut parent: RedBlackTree = None;
        let mut current = self.root.clone();
        while let Some(node) = current {
            let node_key = node.borrow().key;
            if key == node_key {
                return false; // duplicate: do not add anything
            }
            let side = if key < node_key {
                Side::Left
            } else {
                Side::Right
            };
            current = child(&node, side);
            parent = Some(node);
        }

        // 2. Attach the new node. New nodes are always red.
        let node = Rc::new(RefCell::new(TreeNode {
            color: NodeColor::Red,
            key,
            parent: None,
            left: None,
            right: None,
        }));
        match &parent {
            Some(p) => {
                let side = if key < p.borrow().key {
                    Side::Left
                } else {
                    Side::Right
                };
                set_child(p, side, Some(node.clone()));
            }
            None => self.root = Some(node.clone()),
        }

        // 3. Rotate and recolour until the rules hold again.
        self.fix_insert(node);
        true
    }

    fn delete(&mut self, key: u32) -> bool {
        let Some(mut node) = search(&self.root, key) else {
            return false;
        };

        // A node with two children is not removed itself. Instead it takes the next
        // larger key, and the node that held that key (which has no left child) is removed.
        if let (Some(_), Some(right)) = (child(&node, Side::Left), child(&node, Side::Right)) {
            let mut next = right;
            while let Some(left) = child(&next, Side::Left) {
                next = left;
            }
            let next_key = next.borrow().key;
            node.borrow_mut().key = next_key;
            node = next;
        }

        // Now `node` has at most one child. Put that child in its place.
        let only_child = child(&node, Side::Left).or(child(&node, Side::Right));
        let parent = parent_of(&node);
        let side = parent.as_ref().map(|p| side_of(&node, p));
        self.replace(&node, only_child.clone());

        // Removing a red node breaks no rule. Removing a black node does.
        if node.borrow().color == NodeColor::Black {
            match (only_child, parent, side) {
                // The only child of a black node is always red: paint it black.
                (Some(c), _, _) => set_color(&c, NodeColor::Black),
                // No child: this path is one black node short.
                (None, Some(p), Some(s)) => self.fix_delete(p, s),
                // The root was the last node: the tree is now empty.
                _ => {}
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Checks the binary-search order, the parent pointers and rules 4 and 5.
    /// Returns the number of black nodes on every path below `node`.
    fn check(
        node: &RedBlackTree,
        parent: Option<&Tree>,
        min: Option<u32>,
        max: Option<u32>,
    ) -> usize {
        let Some(n) = node else { return 1 };
        let key = n.borrow().key;
        assert!(
            min.map_or(true, |m| key > m) && max.map_or(true, |m| key < m),
            "order broken at {key}"
        );

        match (parent_of(n), parent) {
            (Some(p), Some(expected)) => assert!(Rc::ptr_eq(&p, expected), "wrong parent at {key}"),
            (None, None) => {}
            _ => panic!("wrong parent at {key}"),
        }

        let (left, right) = (child(n, Side::Left), child(n, Side::Right));
        if n.borrow().color == NodeColor::Red {
            assert_eq!(
                color(&left),
                NodeColor::Black,
                "red node {key} has a red child"
            );
            assert_eq!(
                color(&right),
                NodeColor::Black,
                "red node {key} has a red child"
            );
        }
        let left_blacks = check(&left, Some(n), min, Some(key));
        let right_blacks = check(&right, Some(n), Some(key), max);
        assert_eq!(left_blacks, right_blacks, "black heights differ at {key}");
        left_blacks + (n.borrow().color == NodeColor::Black) as usize
    }

    fn assert_valid(tree: &RBTree) {
        assert_eq!(color(&tree.root), NodeColor::Black, "root must be black");
        check(&tree.root, None, None, None);
    }

    #[test]
    fn empty_tree() {
        let mut tree = RBTree::new();
        assert!(tree.is_empty());
        assert_eq!(tree.height(), 0);
        assert_eq!(tree.count_leaves(), 0);
        assert!(tree.in_order().is_empty());
        assert!(!tree.delete(5));
    }

    #[test]
    fn insert_keeps_rules_and_order() {
        let mut tree = RBTree::new();
        for key in [10, 20, 30, 15, 25, 5, 1, 12, 18, 40] {
            assert!(tree.insert(key));
            assert_valid(&tree);
        }
        assert!(!tree.is_empty());
        assert_eq!(tree.in_order(), vec![1, 5, 10, 12, 15, 18, 20, 25, 30, 40]);
    }

    #[test]
    fn duplicate_is_not_added() {
        let mut tree = RBTree::new();
        assert!(tree.insert(7));
        assert!(!tree.insert(7));
        assert_eq!(tree.in_order(), vec![7]);
    }

    #[test]
    fn height_and_leaves() {
        // Inserting 1, 2, 3 rotates into a root 2 with children 1 and 3.
        let mut tree = RBTree::new();
        for key in [1, 2, 3] {
            tree.insert(key);
        }
        assert_eq!(tree.height(), 2);
        assert_eq!(tree.count_leaves(), 2);
        assert_eq!(
            crate::tree::draw(tree.root()),
            "2 (Black)\n├── L: 1 (Red)\n└── R: 3 (Red)\n"
        );
    }

    #[test]
    fn sorted_input_stays_balanced() {
        let mut tree = RBTree::new();
        for key in 1..=1000 {
            tree.insert(key);
        }
        assert_valid(&tree);
        // A red-black tree with n nodes is at most 2 * log2(n + 1) high: 2 * log2(1001) < 20.
        assert!(tree.height() <= 20, "height {}", tree.height());
    }

    #[test]
    fn delete_keeps_rules() {
        let mut tree = RBTree::new();
        for key in 1..=50 {
            tree.insert(key);
        }
        for key in [25, 1, 50, 13, 37, 26, 2, 49] {
            assert!(tree.delete(key));
            assert!(!tree.contains(key));
            assert_valid(&tree);
        }
        assert!(!tree.delete(25)); // already gone
        assert_eq!(tree.in_order().len(), 42);
    }

    #[test]
    fn random_inserts_and_deletes_match_std() {
        let mut tree = RBTree::new();
        let mut expected = BTreeSet::new();
        let mut seed: u64 = 12345;
        for _ in 0..5000 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let key = ((seed >> 33) % 300) as u32;
            if (seed >> 20) % 3 == 0 {
                assert_eq!(tree.delete(key), expected.remove(&key));
            } else {
                assert_eq!(tree.insert(key), expected.insert(key));
            }
            assert_valid(&tree);
        }
        assert_eq!(
            tree.in_order(),
            expected.iter().copied().collect::<Vec<_>>()
        );

        for key in expected {
            assert!(tree.delete(key));
            assert_valid(&tree);
        }
        assert!(tree.is_empty());
    }

    #[test]
    fn no_reference_cycle() {
        // With a Weak parent pointer, dropping the tree frees every node.
        let mut tree = RBTree::new();
        for key in 1..=10 {
            tree.insert(key);
        }
        let Some(root) = tree.root.clone() else {
            panic!("tree is empty")
        };
        let watcher = Rc::downgrade(&root);
        drop(root);
        drop(tree);
        assert!(watcher.upgrade().is_none(), "root was not freed");
    }
}
