# ECE 522 Project 2 Readme

# Design questions

### 1. What does a red-black tree provide that cannot be accomplished with ordinary binary search trees?

A guaranteed height. An ordinary binary search tree's shape depends on the order of insertion: if the values arrive in increasing (or decreasing) order, every node gets only one child, the tree becomes a linked list of height *n*, and insert, delete and search all take O(*n*) time.

A red-black tree rebalances itself after every insert and delete, so its height is never more than 2·log₂(*n* + 1), whatever the order of the input. Insert, delete and search are therefore always O(log *n*).

For example, after inserting the values 1 to 1,000 in increasing order, an ordinary binary search tree has height 1,000. The red-black tree in this crate has height 17, within its limit of 2·log₂(1,001) ≈ 19.9 (the test `sorted_input_stays_balanced` checks this limit).

### 2. Do you need to apply any kind of error handling in your system?

Yes, in four places:

- **`Option<T>` for missing nodes.** A child, a parent or the root may not exist. They are stored as `Option`, so the compiler forces every use to handle the "nothing there" case. There are no null pointers.
- **`bool` results instead of panics.** Inserting a duplicate or deleting a missing value is not a bug in the caller's program, so `insert` and `delete` return `false` and leave the tree unchanged. A library should not crash its caller with `panic!` for an ordinary situation like this.
- **No `unwrap` in the library.** Cases that the tree rules make impossible (for example a missing sibling during delete) are handled with `let ... else` and simply stop the fix-up, instead of panicking.
- **Input checking in the command-line program.** Text that is not a number, unknown commands, missing arguments and the end of the input are all reported with a message.

`Option` is used to represent whether a node exists (`Some`) or not (`None`). This avoids the use of null pointers and allows empty subtrees to be handled explicitly.

For duplicate insertion and deletion of a nonexistent key, I use `contains()` and an `if` statement to check these special cases and return `false` directly without modifying the tree.

The internal `unwrap()` calls rely on the properties of the AVL tree. For example, when the balance factor is greater than one, the left child must exist. Error handling for user interaction through the shared CLI is explained in Part 1.

`Result<T, E>` was not needed, because each operation can fail for only one reason, which `bool` expresses. It would become the right choice if operations with several failure reasons were added, such as loading a tree from a file.

One more point: `RefCell` checks the borrowing rules while the program runs and panics if a node is borrowed mutably twice. The code keeps every borrow short (one statement) so that this cannot happen. The random test exercises this heavily.

### 3. What components do the red-black tree and AVL tree have in common? How does this relate to "Don't Repeat Yourself"?

Both are binary search trees, so they share the node shape (one key, a left and a right child), search, in-order traversal, height, leaf count, the empty check, printing, the first step of insert (walk down to find the position), the two-children case of delete, and rotations as the tool for rebalancing.

Following DRY, this project puts everything that does not depend on colours in `src/tree.rs`:

- The `Node` trait says how to read a node (its key, a child, its printed label). The `BinaryTree` trait says how to insert and delete.
- Search, height, leaf count, in-order traversal and printing are written once for any type that implements these traits.
- The command-line program is one generic function, `run<T: BinaryTree>`.

The AVL tree (Part 2) only has to implement `Node` and the `insert` and `delete` methods of `BinaryTree`. It then gets the other five operations and the command-line program without repeating any code.

What cannot be shared is the rebalancing itself: the red-black tree balances by colours and the AVL tree by heights.
The AVL implementation is based on the shared framework from Part 1. Specifically, `tree.rs` defines the `Link` type, the `Side` enum, and the `Node` and `BinaryTree` traits. `Rc` and `RefCell` allow nodes to be shared and modified.

Search, leaf counting, in-order traversal, empty checking and printing are functions required by both trees. Therefore, we reuse the same functions and logic instead of implementing them twice. The CLI and benchmark framework are also shared.

However, height calculation, insertion, deletion, rotation and rebalancing are implemented separately due to the specific properties of the AVL tree. Maintaining BST ordering, correct heights and the height balance between subtrees is the core logic of Part 2.

### 4. How do we construct our design to "allow it to be efficiently and effectively extended"? Could the code be reused to build a 2-3-4 tree or B tree?

**Another binary tree** (AVL, an ordinary binary search tree, a splay tree) is easy to add, as described in question 3.

As mentioned in Q3, the shared traits, CLI and common operations provide a foundation for extending the project to other types of trees.

For example, 2-3-4 trees and B-trees allow multiple keys and children in each node, while the current `Node` trait supports one key and two child directions. We can express these differences by modifying the node structure, traits and shared traversal logic.

However, the core operations still need to follow the specific properties of each tree. This is similar to how I added height to the AVL node structure and implemented the corresponding insertion, deletion, rotation and rebalancing logic.

In our project, we also used separate Git branches to manage the development of different parts. This allowed us to work in parallel while reusing a common framework, making the final integration and consistency management easier. I think code reusability also helps improve team collaboration.

# Red_Black_Tree (Part 1)

A red-black tree library in Rust, with a command-line program to try it.

The tree is built with `Rc`, `RefCell` and `Weak`. The crate contains no `unsafe` code and no raw pointers (`#![forbid(unsafe_code)]` makes the compiler enforce this).

# Crates used
The red-black tree uses no external crates, only Rust's standard library: Rc and Weak for shared ownership and parent links, RefCell for changing nodes through shared pointers, and std::io for the command-line program. The tests also use the standard library's BTreeSet as a reference to compare against.

## Operations

| # | Requirement | Method | Command |
|---|---|---|---|
| 1 | Insert a node | `insert(key)` returns `false` if the key already exists | `insert 10 20 30` |
| 2 | Delete a node | `delete(key)` returns `false` if the key is not in the tree | `delete 10` |
| 3 | Count the leaves | `count_leaves()` | `leaves` |
| 4 | Height of the tree | `height()` | `height` |
| 5 | Print in-order traversal | `print_in_order()` (or `in_order()` to get a `Vec`) | `inorder` |
| 6 | Check if the tree is empty | `is_empty()` | `empty` |
| 7 | Print the tree's colours and structure | `print_tree()` | `print` |

There is also `contains(key)` (command `search`), which the Part 3 benchmarks need.

Definitions used:

- **Height** is the number of nodes on the longest path from the root to a leaf. An empty tree has height 0 and a single node has height 1.
- **A leaf** is a node with no children. (The empty "NIL" positions are not counted.)
- **Duplicates** are ignored: inserting a value that is already in the tree adds nothing.
- Keys are `u32`, following the type aliases given in the project description.

## How to run

You need Rust (install it from <https://rustup.rs>). From the project folder:

```bash
cargo run     # start the command-line program
cargo test    # run the tests
```

### Command-line program

```
insert <numbers>   insert one or more values, e.g. insert 10 20 30
delete <numbers>   delete one or more values
search <number>    check if a value is in the tree
leaves             count the leaves
height             show the height of the tree
inorder            print the values in increasing order
empty              check if the tree is empty
print              print the tree's colours and structure
help               show this list
quit               exit the program
```

## Playing with the tree

This section is a hands-on tour. Each experiment shows what to type, what you will see, and what the tree did. All the output below is copied from real runs of the program.

### Starting and stopping

```bash
cargo run
```

The program prints the command list and waits at a `>` prompt. Type a command and press Enter.

To stop, type `quit` (or `exit`), or press **Ctrl + D**. To start again with an empty tree, quit and run `cargo run` again.

`insert` and `delete` accept several numbers at once, separated by spaces: `insert 10 20 30` does three inserts, in that order.

### Reading the printed tree

```
2 (Black)
├── L: 1 (Red)
└── R: 3 (Red)
```

- The **first line is the root**.
- Each line below is a child of the line it hangs from. `L:` is a **left** child (smaller value) and `R:` is a **right** child (larger value).
- Each node shows its **colour** in brackets.
- Lines further to the right are deeper in the tree.

### Experiment 1: watch a rotation

Insert three values in increasing order:

```
> insert 1 2 3
> print
2 (Black)
├── L: 1 (Red)
└── R: 3 (Red)
> height
Height: 2
> leaves
Number of leaves: 2
```

An ordinary binary search tree would make a straight line, `1 → 2 → 3`, of height 3. Here, inserting 3 gave red 2 a red child, which breaks the rule that a red node only has black children. The tree **rotated left** around 1, so **2 moved up and became the root**, and then it fixed the colours.

Try the mirror image, `insert 3 2 1` (in a new session). It rotates the other way and ends in the same shape.

### Experiment 2: a zig-zag needs two rotations

In a new session:

```
> insert 30 10 20
> print
20 (Black)
├── L: 10 (Red)
└── R: 30 (Red)
```

After `30` and `10`, the value `20` goes *left* of 30 and then *right* of 10, making a zig-zag. One rotation can't fix a zig-zag, so the tree did two:

1. It **rotated 10 left**, turning the zig-zag into a straight line (30 → 20 → 10).
2. It **rotated 30 right**, lifting **20 to the root**.

The mirror image, `insert 10 30 20`, gives the same shape.

### Experiment 3: fixing by recolouring only

In a new session, build a small tree and look at it:

```
> insert 20 10 30
> print
20 (Black)
├── L: 10 (Red)
└── R: 30 (Red)
```

Now add 15 and print again:

```
> insert 15
> print
20 (Black)
├── L: 10 (Black)
│   └── R: 15 (Red)
└── R: 30 (Black)
```

15 went right of 10, giving red 10 a red child. This time its "uncle" (30, the other child of 20) was also red, so **no rotation was needed**. The tree only changed colours: 10 and 30 turned black, and 20 turned red and then back to black because it's the root. Notice the shape didn't change at all; **20 is still the root**.

### Experiment 4: sorted input stays balanced

This is the worst case for an ordinary binary search tree. In a new session:

```
> insert 1 2 3 4 5 6 7 8 9 10
> print
4 (Black)
├── L: 2 (Black)
│   ├── L: 1 (Black)
│   └── R: 3 (Black)
└── R: 6 (Black)
    ├── L: 5 (Black)
    └── R: 8 (Red)
        ├── L: 7 (Black)
        └── R: 9 (Black)
            └── R: 10 (Red)
> height
Height: 5
> leaves
Number of leaves: 5
> inorder
[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
```

An ordinary binary search tree would be a straight line of **height 10**. The red-black tree has **height 5**. The root moved from 1 to 2 to 4 as rotations happened. `inorder` still prints the values sorted, because rotations never change the order of the values.

Try the reverse too, `insert 10 9 8 7 6 5 4 3 2 1`: the tree also ends with height 5.

### Experiment 5: deleting

Continue in the same session as Experiment 4 (the tree of 1–10), and try three different kinds of delete.

**Deleting a red leaf.** Nothing needs fixing:

```
> delete 10
Deleted 10
> print
4 (Black)
├── L: 2 (Black)
│   ├── L: 1 (Black)
│   └── R: 3 (Black)
└── R: 6 (Black)
    ├── L: 5 (Black)
    └── R: 8 (Red)
        ├── L: 7 (Black)
        └── R: 9 (Black)
```

10 simply disappeared. Removing a red node never breaks a rule.

**Deleting a black leaf.** The tree must rebalance:

```
> delete 1
Deleted 1
> print
6 (Black)
├── L: 4 (Black)
│   ├── L: 2 (Black)
│   │   └── R: 3 (Red)
│   └── R: 5 (Black)
└── R: 8 (Black)
    ├── L: 7 (Black)
    └── R: 9 (Black)
```

Removing black 1 left the path through it one black node short, which breaks rule 5. To fix it, the tree recoloured and **rotated at the top**, so the **root changed from 4 to 6**.

**Deleting a node with two children:**

```
> delete 4
Deleted 4
> print
6 (Black)
├── L: 3 (Black)
│   ├── L: 2 (Black)
│   └── R: 5 (Black)
└── R: 8 (Black)
    ├── L: 7 (Black)
    └── R: 9 (Black)
```

4 had two children, so its node took the **next larger value, 5**, and the old node of 5 was removed instead. That node was a black leaf, so the tree rebalanced again, rotating 3 up into the left subtree.

### Experiment 6: things that don't change the tree

Try these in any session. None of them crashes the program:

| Type this | You see |
|---|---|
| `empty` in a new tree | `The tree is empty` |
| `print` in a new tree | `(empty tree)` |
| `height` / `leaves` in a new tree | `Height: 0` / `Number of leaves: 0` |
| `insert 7` twice | second time: `7 is already in the tree, nothing added` |
| `search 7` / `search 8` | `7 is in the tree` / `8 is not in the tree` |
| `delete 9` when 9 isn't there | `9 is not in the tree, nothing deleted` |
| `insert abc`, `insert -1` or `insert 99999999999` | `'abc' is not a valid number (use whole numbers from 0 to 4294967295)` |
| `insert` with no number | `Please give at least one number, e.g. insert 10` |
| `foo` | `Unknown command 'foo'. Type 'help' to see the commands.` |

### Check the rules yourself

After any `print`, you can check that the tree is a valid red-black tree:

1. The **first line** (the root) says **Black**.
2. No **Red** node has a **Red** child directly under it.
3. Count the **Black** nodes from the root down to every node that has a missing child. **Every such path has the same count.** In Experiment 4, every path has 3 black nodes, for example 4 → 2 → 1 and 4 → 6 → 8 → 9 → 10 (8 and 10 are red, so they don't count).
4. `inorder` prints the values **sorted**, with **no duplicates**.

### More things to try

- Insert values in a random order, such as `insert 50 20 80 10 30 70 90 25 35`, then `print` after each insert to watch the root change.
- Delete the root value and see which value replaces it.
- Delete every value one by one until `empty` says the tree is empty.
- Insert 1 to 20 and compare `height` with 20, the height an ordinary binary search tree would have.

### Running commands from a script

Instead of typing, you can send commands to the program, which is handy for repeating an experiment or for a report:

```bash
printf 'insert 1 2 3\nprint\nheight\n' | cargo run -q
```

Each `\n` ends one command. The program stops by itself when the commands run out.

### Using the library

```rust
use red_black_tree::{BinaryTree, RBTree};

let mut tree = RBTree::new();
tree.insert(10);
tree.insert(20);
tree.delete(10);
println!("{}", tree.height());
tree.print_tree();
```

## Code layout

```
src/red_black.rs   the red-black tree: node, insert, delete, rotations, recolouring, tests
src/tree.rs        code any binary search tree can share: the Node and BinaryTree
                   traits, search, height, leaf count, in-order traversal, printing
src/main.rs        command-line program
src/lib.rs         the library's public names
```

## The reference cycle in the given node

The given `TreeNode` stores `parent: RedBlackTree`, which is an `Rc`. A parent already owns its children through `Rc`, so if a child also owned its parent, each would keep the other's reference count above zero and the nodes would never be freed (a memory leak).

The fix is to store the parent as a `Weak` pointer:

```rust
pub parent: Option<Weak<RefCell<TreeNode<u32>>>>,
```

A `Weak` pointer refers to the parent without owning it. Ownership now only runs downwards (parent to child), so dropping the root frees the whole tree. The test `no_reference_cycle` checks this.

## How it works

The tree keeps these five rules after every insert and delete:

1. The root is black.
2. Every node is red or black.
3. Empty children (leaves) count as black.
4. A red node only has black children.
5. Every path from the root to a leaf has the same number of black nodes.

**Insert** walks down like an ordinary binary search tree, attaches the new node as a **red** node, then repairs rule 4 (a red node with a red parent) in `fix_insert`:

| Case | Situation | Action |
|---|---|---|
| 1 | The uncle is red | Recolour parent and uncle black, grandparent red; continue from the grandparent |
| 2 | The uncle is black, node is an "inner" child | Rotate the parent so the node becomes an "outer" child, then case 3 |
| 3 | The uncle is black, node is an "outer" child | Recolour parent black and grandparent red, rotate the grandparent; done |

**Delete** finds the node. If it has two children, it takes the next larger key and that key's node is removed instead, so the removed node always has at most one child. Removing a red node breaks no rule. Removing a black node leaves one path a black node short, which is repaired by painting its red child black, or in `fix_delete`:

| Case | Situation | Action |
|---|---|---|
| 1 | The sibling is red | Recolour and rotate the parent so the sibling becomes black; continue |
| 2 | The sibling and both its children are black | Paint the sibling red; a red parent turns black and ends it, otherwise continue one level up |
| 3 | Only the sibling's near child is red | Recolour and rotate the sibling so the far child becomes red, then case 4 |
| 4 | The sibling's far child is red | Recolour and rotate the parent; done |

Two things keep the code short:

- **`Side` (`Left` / `Right`).** Every case above has a mirror image. The code is written once in terms of "this side" and "the other side" instead of once for left and again for right. `rotate(node, Side::Left)` is a left rotation and `rotate(node, Side::Right)` is a right rotation.
- **`set_child`.** It attaches a child and updates the child's parent pointer in one step, so parent pointers cannot be forgotten during rotations.

## Tests

`cargo test` runs 9 tests. A checker verifies after each step that:

- the root is black,
- no red node has a red child,
- every path has the same number of black nodes,
- the keys are in search-tree order,
- every parent pointer is correct.

The main test does 5,000 random inserts and deletes, runs the checker after every single operation and compares the contents with Rust's `BTreeSet`. Other tests cover the empty tree, duplicates, height and leaf count, sorted input (1,000 increasing values must stay within the height limit) and the reference-cycle fix.

# Extensions and extra features
- search / contains(key): checks if a value is in the tree (also needed by the Part 3 benchmarks).
- Several values per command: insert 10 20 30 and delete 1 2 handle many values at once.
- A help command, and clear messages for duplicates, missing values, invalid numbers, unknown commands and missing arguments; no input crashes the program.
- Script input: commands can be piped into the program (printf 'insert 1 2 3\nprint\n' | cargo run -q).
- Shared design: search, height, leaf count, in-order traversal, printing and the command-line program are written once in src/tree.rs and main.rs, through the Node and BinaryTree traits, so the AVL tree can reuse them.
- Mirrored cases written once: the Side type (Left/Right) lets each rotation and repair case be written once instead of twice. No unsafe code, enforced by the compiler with #![forbid(unsafe_code)].
- 49 automated tests, including every insert order of six keys, command-line tests and memory-leak checks.

# Known limitations
- Keys are fixed to u32, as in the given type aliases. The tree is not generic, so it can't store other types such as strings or negative numbers.
- Keys only, no values. The project description mentions key-value pairs, but nodes store only a key.
- Not thread-safe. Rc and RefCell can't be shared between threads; that would need Arc and Mutex/RwLock.
- Runtime borrow checks. RefCell checks borrowing while the program runs. The code keeps every borrow short so this can't fail, but a future change that held a borrow too long would panic instead of failing to compile.
- Pointer overhead. Each node is a separate heap allocation with reference counts. That's slower and uses more memory than a design that stores nodes in a Vec (an arena). in_order() builds a whole Vec instead of providing an iterator, so it uses memory proportional to the tree's size.
- Printing large trees is hard to read. print draws one line per node, so a tree with thousands of values produces thousands of lines.
- Command-line program: one tree per session, with no saving or loading. Commands are case-sensitive (INSERT is unknown), and only whole numbers from 0 to 4,294,967,295 are accepted.
- Definitions: height counts nodes (an empty tree is 0, a single node is 1), and a leaf is a node with no children. The empty "NIL" positions aren't counted as leaves.

---

# Part 2 - AVL Tree

## Implementation

The AVL tree is implemented based on the shared framework defined in Part 1. I reused the shared link type and traits, and defined an AVL node structure with a key, height, left child and right child. I also reused the basic methods from Part 1 and focused on implementing the insertion and deletion logic.

For insertion, a new node is first inserted into its corresponding BST position. As the recursion returns, heights are updated and rotations are performed when needed to maintain the balance between the left and right subtrees. The updated subtree is then connected back to its parent.

Deletion follows the same rebalancing strategy as insertion. When deleting a node with two children, the `min_key()` function finds the smallest key in the right subtree. The key is first copied to the current node, and the original node containing that key is then deleted.

Both insertion and deletion use recursive implementations, based on the property that the left and right subtrees of an AVL tree must also be AVL trees.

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
---

# Part 3 – Benchmarking and Results

## Benchmark Command

The benchmark executable compares the Red-Black Tree and AVL Tree using the same input sizes and search workload. Run it from the `project2_red_black_tree` directory:

```bash
cargo bench --bin benchmark
```

The command uses Cargo's optimized benchmark profile. The benchmark writes the raw trial measurements to:

- `benchmark_results/insertion_results.csv`
- `benchmark_results/search_results.csv`

## Benchmark Methodology

The benchmark follows the required test sizes: 10,000, 40,000, 70,000, 100,000 and 130,000 elements. For each size, the program creates an empty tree, inserts the values in increasing order, and then searches for the lowest 10% of the inserted values.

Insertion and searching are timed separately. Each tree-size case is repeated five times for each tree. The tables and graphs below report the median of those five trials. The median is used to reduce the influence of unusually high or low individual timings.

## Benchmark Results

### Insertion Performance

![Insertion performance comparison](graphs/part3_insertion_comparison.png)

| Tree size | Red-Black median (ms) | AVL median (ms) |
|---:|---:|---:|
| 10,000 | 1.7959 | 2.7873 |
| 40,000 | 5.4020 | 12.4936 |
| 70,000 | 9.3907 | 21.7446 |
| 100,000 | 13.3570 | 31.7511 |
| 130,000 | 18.9398 | 41.7087 |

For the increasing-order insertion workload, the Red-Black Tree had a lower median insertion time at every tested size. At 130,000 elements, its median was 18.9398 ms, compared with 41.7087 ms for the AVL Tree.

### Search Performance

![Search performance comparison](graphs/part3_search_comparison.png)

| Tree size | Red-Black median (ms) | AVL median (ms) |
|---:|---:|---:|
| 10,000 | 0.0406 | 0.0439 |
| 40,000 | 0.1924 | 0.1910 |
| 70,000 | 0.3733 | 0.3771 |
| 100,000 | 0.5141 | 0.5134 |
| 130,000 | 0.7231 | 0.6655 |

Search performance was much closer. The Red-Black Tree had a lower median at 10,000 and 70,000 elements, while the AVL Tree had a slightly lower median at 40,000, 100,000 and 130,000 elements. The differences are small, so these measurements do not show a consistent search-time winner.

## Benchmarking Discussion

### 1. Which data structure is more efficient?

For the tested increasing-order workload, the Red-Black Tree was more efficient for insertion because it had a lower median insertion time at all five tree sizes. The difference became more noticeable as the tree size increased. Search performance was almost the same for both structures: the AVL Tree was slightly faster at three sizes and the Red-Black Tree was slightly faster at two sizes. Based on these results, the Red-Black Tree performed better for insertion in this experiment, while neither implementation showed a consistent advantage for search.

These results describe the implementations and test conditions used in this project. They do not mean that a Red-Black Tree will always be faster than an AVL Tree on every machine or workload.

### 2. Should other test cases be accommodated?

Yes. The current benchmark uses increasing-order insertion and searches for the lowest 10% of the values. Other test cases would provide a more complete comparison. Two useful examples are:

- **Decreasing-order insertion:** Insert values from largest to smallest. This tests the reverse sorted input order and checks how each self-balancing tree responds to it.
- **Randomized insertion:** Insert the same number of unique values in a shuffled order. This represents input that is not already sorted and helps show how the trees perform under a different insertion pattern.

It would also be useful to search for the highest 10% of the values and to search for randomly selected existing keys. Those searches would complement the current lowest-key search workload.

### 3. Should an additional data structure be included as a baseline?

Yes. An ordinary, unbalanced binary search tree would be a useful baseline. It would show the performance benefit of the balancing operations in Red-Black and AVL Trees. With increasing- or decreasing-order input, an ordinary binary search tree can become a chain with height proportional to the number of nodes, making insertion and search take O(n) time in the worst case. Comparing all three structures with the same input sequences would make the effect of self-balancing easier to see.

The ordinary binary search tree baseline was not included in the current measurements, so no baseline performance result is claimed here.

## Part 3 Benchmark Limitations and Possible Extensions

The current benchmark covers the five required tree sizes, increasing-order insertion, and searches for the lowest 10% of the inserted values. It does not yet measure decreasing-order insertion, randomized insertion, highest-key searches, or random searches. It also does not include an ordinary binary search tree baseline.

Each case is repeated five times and the median is reported, but execution times can still vary with the computer, operating-system activity, compiler version and other running processes. The results should therefore be interpreted as measurements of these implementations under the tested environment, rather than universal performance guarantees.


