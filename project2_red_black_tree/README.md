# ECE 522 – Project 2: Trees, Trees, and More Trees

## Project Overview

This project implements self-balancing binary search trees in Rust, focusing on Red-Black Trees and AVL Trees. The objective is to maintain balanced tree structures to provide efficient insertion, deletion, and searching operations.

## Implementation

Both tree implementations use a shared `BinaryTree` interface defined in `tree.rs`. It provides common operations such as insertion, deletion, searching, height calculation, leaf counting, and in-order traversal.

The Red-Black Tree maintains balance using node colours, rotations, and recolouring. The AVL Tree maintains balance by ensuring that the height difference between the left and right subtrees of every node is at most one, applying rotations when needed.

The command-line interface allows users to insert, delete, and search for values, check the tree height, count leaves, display values in sorted order, and print the tree structure.

## Running the Project

Run the interactive program from the project directory:

```bash
cargo run
```

Use the `help` command to view the available operations.

Run the unit tests using:

```bash
cargo test
```

## Benchmarking

The benchmarking program compares the performance of the tree implementations using different input sizes:

- 10,000
- 40,000
- 70,000
- 100,000
- 130,000

Values are inserted in increasing order, followed by searches for the lowest 10% of the inserted values. Each test is repeated five times, and insertion and search times are measured separately.

Run the benchmark in release mode:

```bash
cargo run --release --bin benchmark
```

The results are saved as CSV files in the `benchmark_results` directory:

- `insertion_results.csv`
- `search_results.csv`

These files can be used to analyze and compare the performance of the tree implementations.