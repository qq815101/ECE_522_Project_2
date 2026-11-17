//! Code that any binary search tree can share.
//!
//! A tree only has to say how to read a node (`Node`) and how to insert and
//! delete (`BinaryTree`). Searching, height, leaf count, in-order traversal
//! and printing are written once here. The AVL tree (Part 2) can implement
//! the same two traits and reuse all of it.

use std::cell::RefCell;
use std::rc::Rc;

/// A link to a child node: either a shared node or nothing.
pub type Link<N> = Option<Rc<RefCell<N>>>;

/// The two sides of a node. Writing code in terms of a `Side` means the
/// mirrored "left" and "right" cases only have to be written once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

/// What the shared code needs to know about a node.
pub trait Node: Sized {
    fn key(&self) -> u32;
    fn child(&self, side: Side) -> Link<Self>;
    /// The text shown for this node when the tree is printed.
    fn label(&self) -> String {
        self.key().to_string()
    }
}

/// The operations every tree offers.
pub trait BinaryTree {
    type N: Node;

    fn root(&self) -> &Link<Self::N>;
    /// Inserts `key`. Returns false (and changes nothing) if it is already in the tree.
    fn insert(&mut self, key: u32) -> bool;
    /// Deletes `key`. Returns false (and changes nothing) if it is not in the tree.
    fn delete(&mut self, key: u32) -> bool;

    fn is_empty(&self) -> bool {
        self.root().is_none()
    }

    fn contains(&self, key: u32) -> bool {
        search(self.root(), key).is_some()
    }

    /// Number of nodes on the longest path from the root down to a leaf.
    /// An empty tree has height 0 and a single node has height 1.
    fn height(&self) -> usize {
        height(self.root())
    }

    /// Number of nodes that have no children.
    fn count_leaves(&self) -> usize {
        count_leaves(self.root())
    }

    /// The keys in increasing order.
    fn in_order(&self) -> Vec<u32> {
        let mut keys = Vec::new();
        in_order(self.root(), &mut keys);
        keys
    }

    fn print_in_order(&self) {
        println!("{:?}", self.in_order());
    }

    /// Prints the tree's structure, one node per line.
    fn print_tree(&self) {
        print!("{}", draw(self.root()));
    }
}

/// Finds the node holding `key`, walking down from `root`.
pub fn search<N: Node>(root: &Link<N>, key: u32) -> Link<N> {
    let mut current = root.clone();
    while let Some(node) = current {
        let node_key = node.borrow().key();
        if key == node_key {
            return Some(node);
        }
        let side = if key < node_key {
            Side::Left
        } else {
            Side::Right
        };
        current = node.borrow().child(side);
    }
    None
}

pub fn height<N: Node>(node: &Link<N>) -> usize {
    match node {
        None => 0,
        Some(n) => {
            let n = n.borrow();
            1 + height(&n.child(Side::Left)).max(height(&n.child(Side::Right)))
        }
    }
}

pub fn count_leaves<N: Node>(node: &Link<N>) -> usize {
    match node {
        None => 0,
        Some(n) => {
            let (left, right) = (n.borrow().child(Side::Left), n.borrow().child(Side::Right));
            if left.is_none() && right.is_none() {
                1
            } else {
                count_leaves(&left) + count_leaves(&right)
            }
        }
    }
}

pub fn in_order<N: Node>(node: &Link<N>, keys: &mut Vec<u32>) {
    if let Some(n) = node {
        in_order(&n.borrow().child(Side::Left), keys);
        keys.push(n.borrow().key());
        in_order(&n.borrow().child(Side::Right), keys);
    }
}

/// Draws the tree as text, for example:
///
/// ```text
/// 20 (Black)
/// ├── L: 10 (Red)
/// └── R: 30 (Red)
/// ```
pub fn draw<N: Node>(root: &Link<N>) -> String {
    let mut out = String::new();
    match root {
        None => out.push_str("(empty tree)\n"),
        Some(node) => {
            out.push_str(&format!("{}\n", node.borrow().label()));
            draw_children(node, "", &mut out);
        }
    }
    out
}

fn draw_children<N: Node>(node: &Rc<RefCell<N>>, prefix: &str, out: &mut String) {
    let children: Vec<(&str, Rc<RefCell<N>>)> = [("L", Side::Left), ("R", Side::Right)]
        .into_iter()
        .filter_map(|(name, side)| node.borrow().child(side).map(|c| (name, c)))
        .collect();

    for (i, (name, child)) in children.iter().enumerate() {
        let is_last = i == children.len() - 1;
        let branch = if is_last { "└──" } else { "├──" };
        out.push_str(&format!(
            "{}{} {}: {}\n",
            prefix,
            branch,
            name,
            child.borrow().label()
        ));
        let next_prefix = format!("{}{}", prefix, if is_last { "    " } else { "│   " });
        draw_children(child, &next_prefix, out);
    }
}
