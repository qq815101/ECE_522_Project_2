# Part 2 - AVL Tree

## Implementation

The AVL tree is implemented based on the shared framework defined in Part 1. I reused the shared link type and traits, and defined an AVL node structure with a key, height, left child and right child. I also reused the basic methods from Part 1 and focused on implementing the insertion and deletion logic.

For insertion, a new node is first inserted into its corresponding BST position. As the recursion returns, heights are updated and rotations are performed when needed to maintain the balance between the left and right subtrees. The updated subtree is then connected back to its parent.

Deletion follows the same rebalancing strategy as insertion. When deleting a node with two children, the `min_key()` function finds the smallest key in the right subtree. The key is first copied to the current node, and the original node containing that key is then deleted.

Both insertion and deletion use recursive implementations, based on the property that the left and right subtrees of an AVL tree must also be AVL trees.

## Design Questions

### Q1. What does a red-black tree provide that cannot be accomplished with ordinary binary search trees?

In the worst case, the height of an ordinary BST is n, where n is the number of nodes. Both red-black trees and AVL trees solve this problem by maintaining a balanced structure.

The core constraint of an AVL tree is that the height difference between the left and right subtrees of each node cannot exceed one. This keeps the tree height at O(log n) and reduces the worst-case time complexity of search, insertion and deletion from O(n) to O(log n). This is the main advantage of self-balancing trees over ordinary BSTs.

### Q2. Do you need to apply any kind of error handling in your system?

`Option` is used to represent whether a node exists (`Some`) or not (`None`). This avoids the use of null pointers and allows empty subtrees to be handled explicitly.

For duplicate insertion and deletion of a nonexistent key, I use `contains()` and an `if` statement to check these special cases and return `false` directly without modifying the tree.

The internal `unwrap()` calls rely on the properties of the AVL tree. For example, when the balance factor is greater than one, the left child must exist. Error handling for user interaction through the shared CLI is explained in Part 1.

### Q3. What components do the red-black tree and AVL tree have in common? How does this relate to "Don't Repeat Yourself"?

The AVL implementation is based on the shared framework from Part 1. Specifically, `tree.rs` defines the `Link` type, the `Side` enum, and the `Node` and `BinaryTree` traits. `Rc` and `RefCell` allow nodes to be shared and modified.

Search, leaf counting, in-order traversal, empty checking and printing are functions required by both trees. Therefore, we reuse the same functions and logic instead of implementing them twice. The CLI and benchmark framework are also shared.

However, height calculation, insertion, deletion, rotation and rebalancing are implemented separately due to the specific properties of the AVL tree. Maintaining BST ordering, correct heights and the height balance between subtrees is the core logic of Part 2.

### Q4. How do we construct our design to "allow it to be efficiently and effectively extended"? Could the code be reused to build a 2-3-4 tree or B-tree?

As mentioned in Q3, the shared traits, CLI and common operations provide a foundation for extending the project to other types of trees.

For example, 2-3-4 trees and B-trees allow multiple keys and children in each node, while the current `Node` trait supports one key and two child directions. We can express these differences by modifying the node structure, traits and shared traversal logic.

However, the core operations still need to follow the specific properties of each tree. This is similar to how I added height to the AVL node structure and implemented the corresponding insertion, deletion, rotation and rebalancing logic.

In our project, we also used separate Git branches to manage the development of different parts. This allowed us to work in parallel while reusing a common framework, making the final integration and consistency management easier. I think code reusability also helps improve team collaboration.

## Enhancement

I added height as a field in the AVL node structure and maintained it during insertion, deletion and rotation.

This allows the balance factor to be calculated directly from the stored subtree heights. It also reduces the time complexity of querying the tree height from O(n) to O(1), at the cost of additional storage for each node.

## Known Limitations

Insertion and deletion both use `contains()` before modifying the tree. This simplifies the implementation but introduces an additional traversal.

The existence check could be combined with the recursive insertion and deletion logic in a future implementation. However, the current worst-case time complexity remains O(log n).

## User Manual

### Project Setup

Install Rust and Cargo. From the project directory, build the project using:

```bash
cargo build
```

### Crates Used

No external crates are required for the AVL implementation. It uses `Rc` and `RefCell` from the Rust standard library for shared ownership and interior mutability, and `Option` to represent empty subtrees.

### Usage

Start the AVL tree CLI using:

```bash
cargo run --bin project2_red_black_tree -- avl
```

| Command | Description |
|---|---|
| `insert 10 20 30` | Insert nodes |
| `delete 20` | Delete a node |
| `search 10` | Search for a key |
| `leaves` | Count leaves |
| `height` | Get the tree height |
| `inorder` | Print in-order traversal |
| `empty` | Check whether the tree is empty |
| `print` | Print the tree structure |
| `help` | Display available commands |
| `quit` | Exit the program |

## Testing

Run the AVL unit tests using:

```bash
cargo test avl::tests
```

Four unit tests are implemented:

| Test | Purpose |
|---|---|
| `test_basic_operations` | Verify basic operations, empty tree properties and duplicate handling. |
| `test_insertion` | Verify all four insertion rotation cases and the resulting tree structure. |
| `test_deletion` | Verify deletion of nodes with zero, one or two children, and rebalancing after deletion. |
| `test_sorted_insertion` | Insert 1,000 keys in increasing and decreasing order using separate trees, and verify the keys, balance and stored heights. |

The `check_height()` helper function independently calculates the subtree heights and verifies that the stored heights are correct and the balance condition is maintained.

All four AVL unit tests passed. The integrated project also passed all 12 unit tests and one documentation test. Running `cargo clippy` reported no warnings.
