//! A red-black tree built with `Rc`, `RefCell` and `Weak` (no unsafe code).
//!
//! ```
//! use project2_red_black_tree::{BinaryTree, RBTree};
//!
//! let mut tree = RBTree::new();
//! tree.insert(2);
//! tree.insert(1);
//! tree.insert(3);
//! assert_eq!(tree.in_order(), vec![1, 2, 3]);
//! assert_eq!(tree.height(), 2);
//! assert!(tree.delete(2));
//! assert!(!tree.is_empty());
//! ```

#![forbid(unsafe_code)]

pub mod avl;
pub mod red_black;
pub mod tree;
pub use avl::AVLTree;

pub use red_black::RBTree;
pub use tree::BinaryTree;
