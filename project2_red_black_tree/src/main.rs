//! Command-line interface for trying out the red-black tree.
//! Run with `cargo run`.

use project2_red_black_tree::{AVLTree, BinaryTree, RBTree};
use std::io::{self, Write};

const HELP: &str = "Commands:
  insert <numbers>   insert one or more values, e.g. insert 10 20 30
  delete <numbers>   delete one or more values
  search <number>    check if a value is in the tree
  leaves             count the leaves
  height             show the height of the tree
  inorder            print the values in increasing order
  empty              check if the tree is empty
  print              print the tree's colours and structure
  help               show this list
  quit               exit the program";

/// Prints a prompt and reads one line. Returns None when the input ends.
fn read_line(prompt: &str) -> Option<String> {
    print!("{}", prompt);
    io::stdout().flush().ok()?;
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

/// Reads commands and runs them on `tree` until the user quits.
/// It works with any tree that implements `BinaryTree`, so the AVL tree can reuse it.
fn run<T: BinaryTree>(mut tree: T, name: &str) {
    println!("{} tree created.\n{}", name, HELP);

    while let Some(line) = read_line("> ") {
        let mut words = line.split_whitespace();
        let Some(command) = words.next() else {
            continue;
        };
        let arguments: Vec<&str> = words.collect();

        match command {
            "insert" | "delete" | "search" => {
                if arguments.is_empty() {
                    println!("Please give at least one number, e.g. {} 10", command);
                }
                for word in arguments {
                    let Ok(key) = word.parse::<u32>() else {
                        println!(
                            "'{}' is not a valid number (use whole numbers from 0 to {})",
                            word,
                            u32::MAX
                        );
                        continue;
                    };
                    match command {
                        "insert" if tree.insert(key) => println!("Inserted {}", key),
                        "insert" => println!("{} is already in the tree, nothing added", key),
                        "delete" if tree.delete(key) => println!("Deleted {}", key),
                        "delete" => println!("{} is not in the tree, nothing deleted", key),
                        _ if tree.contains(key) => println!("{} is in the tree", key),
                        _ => println!("{} is not in the tree", key),
                    }
                }
            }
            "leaves" => println!("Number of leaves: {}", tree.count_leaves()),
            "height" => println!("Height: {}", tree.height()),
            "inorder" => tree.print_in_order(),
            "empty" => println!(
                "The tree is {}",
                if tree.is_empty() {
                    "empty"
                } else {
                    "not empty"
                }
            ),
            "print" => tree.print_tree(),
            "help" => println!("{}", HELP),
            "quit" | "exit" => break,
            other => println!(
                "Unknown command '{}'. Type 'help' to see the commands.",
                other
            ),
        }
    }
}

// fn main() {
//     run(RBTree::new(), "Red-black");
// }

fn main() {
    let tree_type = std::env::args().nth(1);

    if tree_type == Some(String::from("avl")) {
        run(AVLTree::new(), "AVL");
    } else {
        run(RBTree::new(), "Red-black");
    }
}
