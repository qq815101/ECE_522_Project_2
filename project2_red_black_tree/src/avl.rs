// After receiving input through the CLI, the tree is initialized
// and maintained as a BST structure. For the two operations,
// insertion and deletion, the tree is recursively adjusted to
// maintain the BST ordering, correct node heights, and a height
// difference of at most one between the left and right subtrees
// of each node.
//
// For insertion, a new node is inserted at the bottom. The height
// and height difference are checked at each level as the recursion
// returns. Rotations are performed if necessary to maintain the AVL
// properties. After each rotation, the heights are updated, and
// the new subtree root is connected as a child of its parent.
// This process continues until the root of the entire tree is updated.
//
// For deletion, if the node has two children, the smallest key
// in its right subtree is found and copied to the current node,
// and the original successor is then deleted. If the node has zero
// or one child, it is directly replaced by the remaining subtree.
// The AVL properties are maintained through the same recursive
// process, with rotations performed if necessary.
//
// The stored node heights also allow the height of the entire
// tree to be obtained in O(1) time.

use crate::tree::{BinaryTree, Link, Node, Side};
use std::cell::RefCell;
use std::rc::Rc;

type Tree = Rc<RefCell<AVLNode>>;
type AVLLink = Link<AVLNode>;

pub struct AVLNode {
    key: u32,
    height: usize,
    left: AVLLink,
    right: AVLLink,
}

impl AVLNode {
    fn new(key: u32) -> Self {
        Self {
            key,
            height: 1,
            left: None,
            right: None,
        }
    }
}

impl Node for AVLNode {
    fn key(&self) -> u32 {
        self.key
    }

    fn child(&self, side: Side) -> Link<Self> {
        match side {
            Side::Left => self.left.clone(),
            Side::Right => self.right.clone(),
        }
    }
}

fn child(node: &Tree, side: Side) -> AVLLink {
    node.borrow().child(side)
}

fn set_child(node: &Tree, side: Side, new_child: AVLLink) {
    match side {
        Side::Left => node.borrow_mut().left = new_child,
        Side::Right => node.borrow_mut().right = new_child,
    }
}

fn node_height(node: &AVLLink) -> usize {
    match node {
        Some(n) => n.borrow().height,
        None => 0,
    }
}

fn update_height(node: &Tree) {
    let left = child(node, Side::Left);
    let right = child(node, Side::Right);
    let left_height = node_height(&left);
    let right_height = node_height(&right);

    let height = 1 + left_height.max(right_height);
    node.borrow_mut().height = height;
}

fn balance_factor(node: &Tree) -> isize {
    let left = child(node, Side::Left);
    let right = child(node, Side::Right);
    let left_height = node_height(&left) as isize;
    let right_height = node_height(&right) as isize;

    left_height - right_height
}

fn rotate(node: Tree, side: Side) -> Tree {
    let opposite = side.other();
    let top = child(&node, opposite).unwrap();
    let middle = child(&top, side);

    set_child(&node, opposite, middle);
    set_child(&top, side, Some(node.clone()));

    update_height(&node);
    update_height(&top);
    top
}

fn rebalance(node: Tree) -> Tree {
    update_height(&node);
    let balance = balance_factor(&node);

    if balance > 1 {
        let left = child(&node, Side::Left).unwrap();
        let left_balance = balance_factor(&left);

        if left_balance < 0 {
            let new_left = rotate(left, Side::Left);
            set_child(&node, Side::Left, Some(new_left));
        }
        return rotate(node, Side::Right);
    }

    if balance < -1 {
        let right = child(&node, Side::Right).unwrap();
        let right_balance = balance_factor(&right);

        if right_balance > 0 {
            let new_right = rotate(right, Side::Right);
            set_child(&node, Side::Right, Some(new_right));
        }
        return rotate(node, Side::Left);
    }

    node
}

fn insert_node(root: AVLLink, key: u32) -> AVLLink {
    let node = match root {
        Some(node) => node,
        None => {
            let new_node = AVLNode::new(key);
            let new_node = Rc::new(RefCell::new(new_node));
            return Some(new_node);
        }
    };

    let current_key = node.borrow().key;
    let side = if key < current_key {
        Side::Left
    } else {
        Side::Right
    };

    let old_child = child(&node, side);
    let new_child = insert_node(old_child, key);
    set_child(&node, side, new_child);

    let new_root = rebalance(node);
    Some(new_root)
}

fn min_key(node: &Tree) -> u32 {
    let mut current = node.clone();
    while let Some(left) = child(&current, Side::Left) {
        current = left;
    }
    current.borrow().key
}

fn delete_node(root: AVLLink, key: u32) -> AVLLink {
    let node = root?;

    let current_key = node.borrow().key;
    if key != current_key {
        let side = if key < current_key {
            Side::Left
        } else {
            Side::Right
        };

        let old_child = child(&node, side);
        let new_child = delete_node(old_child, key);
        set_child(&node, side, new_child);
    } else {
        let left = child(&node, Side::Left);
        let right = child(&node, Side::Right);

        if left.is_none() {
            return right;
        }
        if right.is_none() {
            return left;
        }

        let right_node = right.as_ref().unwrap();
        let successor = min_key(right_node);
        node.borrow_mut().key = successor;

        let new_right = delete_node(right, successor);
        set_child(&node, Side::Right, new_right);
    }

    let new_root = rebalance(node);
    Some(new_root)
}

#[derive(Default)]
pub struct AVLTree {
    root: AVLLink,
}

impl AVLTree {
    pub fn new() -> Self {
        AVLTree { root: None }
    }
}

impl BinaryTree for AVLTree {
    type N = AVLNode;

    fn root(&self) -> &Link<Self::N> {
        &self.root
    }

    fn insert(&mut self, key: u32) -> bool {
        if self.contains(key) {
            return false;
        }

        let root = self.root.take();
        let new_root = insert_node(root, key);
        self.root = new_root;
        true
    }

    fn delete(&mut self, key: u32) -> bool {
        if !self.contains(key) {
            return false;
        }

        let root = self.root.take();
        let new_root = delete_node(root, key);
        self.root = new_root;
        true
    }

    fn height(&self) -> usize {
        node_height(&self.root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::draw;

    fn check_height(root: &AVLLink) -> usize {
        let node = match root {
            Some(node) => node.borrow(),
            None => return 0,
        };

        let left = check_height(&node.left);
        let right = check_height(&node.right);

        let balance = left as isize - right as isize;
        assert!(balance.abs() <= 1);

        let height = 1 + left.max(right);
        assert_eq!(node.height, height);
        height
    }

    #[test]
    fn test_basic_operations() {
        let mut tree = AVLTree::new();

        assert!(tree.is_empty());
        assert_eq!(tree.height(), 0);
        assert_eq!(tree.count_leaves(), 0);
        assert!(!tree.delete(1));

        for key in [1, 2, 3] {
            assert!(tree.insert(key));
        }

        assert!(!tree.is_empty());
        assert!(!tree.insert(2));
        assert!(tree.contains(2));
        assert!(!tree.contains(4));

        assert_eq!(tree.height(), 2);
        assert_eq!(tree.count_leaves(), 2);
        assert_eq!(tree.in_order(), vec![1, 2, 3]);
        assert_eq!(draw(tree.root()), "2\n├── L: 1\n└── R: 3\n");
    }

    #[test]
    fn test_insertion() {
        for keys in [[30, 20, 10], [10, 20, 30], [30, 10, 20], [10, 30, 20]] {
            let mut tree = AVLTree::new();

            for key in keys {
                assert!(tree.insert(key));
                check_height(tree.root());
            }

            assert_eq!(tree.in_order(), vec![10, 20, 30]);
            assert_eq!(tree.height(), 2);
            assert_eq!(draw(tree.root()), "20\n├── L: 10\n└── R: 30\n");
        }
    }

    #[test]
    fn test_deletion() {
        let mut tree = AVLTree::new();

        for key in [40, 20, 60, 10, 30, 50, 70] {
            assert!(tree.insert(key));
        }

        assert!(tree.delete(40));
        assert_eq!(tree.in_order(), vec![10, 20, 30, 50, 60, 70]);
        check_height(tree.root());

        assert!(tree.delete(10));
        assert_eq!(tree.in_order(), vec![20, 30, 50, 60, 70]);
        check_height(tree.root());

        assert!(tree.delete(20));
        assert_eq!(tree.in_order(), vec![30, 50, 60, 70]);
        check_height(tree.root());

        assert!(!tree.delete(40));

        for keys in [[30, 20, 40, 10], [30, 10, 40, 20]] {
            let mut tree = AVLTree::new();

            for key in keys {
                assert!(tree.insert(key));
            }

            assert!(tree.delete(40));
            assert_eq!(tree.in_order(), vec![10, 20, 30]);
            assert_eq!(draw(tree.root()), "20\n├── L: 10\n└── R: 30\n");
            check_height(tree.root());
        }
    }

    #[test]
    fn test_sorted_insertion() {
        let expected: Vec<u32> = (1..=1000).collect();

        let mut tree = AVLTree::new();

        for key in 1..=1000 {
            assert!(tree.insert(key));
        }

        assert_eq!(tree.in_order(), expected);
        assert_eq!(tree.height(), check_height(tree.root()));

        let mut tree = AVLTree::new();

        for key in (1..=1000).rev() {
            assert!(tree.insert(key));
        }

        assert_eq!(tree.in_order(), expected);
        assert_eq!(tree.height(), check_height(tree.root()));
    }
}
