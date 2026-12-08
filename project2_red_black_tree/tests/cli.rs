use std::io::Write;
use std::process::{Command, Stdio};

/// Runs the program, types `input` into it, and returns everything it printed.
fn run(input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_project2_red_black_tree"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("could not start the program");
    child
        .stdin
        .take()
        .expect("no stdin")
        .write_all(input.as_bytes())
        .expect("could not type into the program");
    let output = child.wait_with_output().expect("program did not finish");
    assert!(output.status.success(), "program exited with an error");
    String::from_utf8(output.stdout).expect("output is not text")
}

#[test]
fn all_seven_operations() {
    let out = run("empty\ninsert 10 20 30 15 25 5 1\nprint\ninorder\nheight\nleaves\ndelete 10\nempty\nquit\n");
    assert!(out.contains("The tree is empty"));
    assert!(out.contains("Inserted 10"));
    assert!(out.contains("Inserted 1"));
    assert!(out.contains(
        "20 (Black)\n├── L: 10 (Red)\n│   ├── L: 5 (Black)\n│   │   └── L: 1 (Red)\n│   └── R: 15 (Black)\n└── R: 30 (Black)\n    └── L: 25 (Red)\n"
    ));
    assert!(out.contains("[1, 5, 10, 15, 20, 25, 30]"));
    assert!(out.contains("Height: 4"));
    assert!(out.contains("Number of leaves: 3"));
    assert!(out.contains("Deleted 10"));
    assert!(out.contains("The tree is not empty"));
}

#[test]
fn empty_tree_commands() {
    let out = run("print\nheight\nleaves\ninorder\nquit\n");
    assert!(out.contains("(empty tree)"));
    assert!(out.contains("Height: 0"));
    assert!(out.contains("Number of leaves: 0"));
    assert!(out.contains("[]"));
}

#[test]
fn duplicates_and_missing_values() {
    let out = run("insert 7\ninsert 7\ndelete 9\ndelete 7\ndelete 7\nquit\n");
    assert!(out.contains("7 is already in the tree, nothing added"));
    assert!(out.contains("9 is not in the tree, nothing deleted"));
    assert!(out.contains("Deleted 7"));
    assert!(out.contains("7 is not in the tree, nothing deleted"));
}

#[test]
fn search() {
    let out = run("insert 4 8\nsearch 4\nsearch 5\nsearch 4 5 8\nquit\n");
    assert!(out.contains("4 is in the tree"));
    assert!(out.contains("5 is not in the tree"));
    assert!(out.contains("8 is in the tree"));
}

#[test]
fn invalid_numbers_are_rejected() {
    let out = run("insert abc -1 1.5 4294967296 99999999999\ninorder\nquit\n");
    for word in ["abc", "-1", "1.5", "4294967296", "99999999999"] {
        assert!(
            out.contains(&format!("'{word}' is not a valid number")),
            "{word} was not rejected"
        );
    }
    assert!(out.contains("[]"), "an invalid number was inserted");
}

#[test]
fn valid_numbers_next_to_invalid_ones_still_work() {
    let out = run("insert 3 x 1\ninorder\nquit\n");
    assert!(out.contains("'x' is not a valid number"));
    assert!(out.contains("[1, 3]"));
}

#[test]
fn smallest_and_largest_numbers() {
    let out = run("insert 0 4294967295\ninorder\nquit\n");
    assert!(out.contains("[0, 4294967295]"));
}

#[test]
fn missing_arguments() {
    let out = run("insert\ndelete\nsearch\nquit\n");
    assert!(out.contains("Please give at least one number, e.g. insert 10"));
    assert!(out.contains("Please give at least one number, e.g. delete 10"));
    assert!(out.contains("Please give at least one number, e.g. search 10"));
}

#[test]
fn unknown_command() {
    let out = run("foo\nquit\n");
    assert!(out.contains("Unknown command 'foo'. Type 'help' to see the commands."));
}

#[test]
fn blank_lines_and_extra_spaces_are_fine() {
    let out = run("\n   \ninsert    2   1\t3\ninorder\nquit\n");
    assert!(out.contains("[1, 2, 3]"));
    assert!(!out.contains("Unknown command"));
}

#[test]
fn help_lists_the_commands() {
    let out = run("help\nquit\n");
    for command in [
        "insert", "delete", "search", "leaves", "height", "inorder", "empty", "print", "quit",
    ] {
        assert!(out.contains(command), "help does not mention {command}");
    }
}

#[test]
fn quit_and_exit_stop_the_program() {
    // commands after quit are not run
    let out = run("insert 1\nquit\ninsert 2\n");
    assert!(out.contains("Inserted 1"));
    assert!(!out.contains("Inserted 2"));

    let out = run("insert 1\nexit\ninsert 2\n");
    assert!(!out.contains("Inserted 2"));
}

#[test]
fn end_of_input_stops_the_program_without_quit() {
    let out = run("insert 5\n");
    assert!(out.contains("Inserted 5"));
}

#[test]
fn no_input_at_all() {
    let out = run("");
    assert!(out.contains("Red-black tree created."));
}