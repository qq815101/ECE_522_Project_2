
use project2_red_black_tree::{BinaryTree, RBTree};
use std::fs::{create_dir_all, File};
use std::hint::black_box;
use std::io::{BufWriter, Write};
use std::time::Instant;

const TREE_SIZES: [usize; 5] = [10_000, 40_000, 70_000, 100_000, 130_000];
const TRIALS: usize = 5;

struct Measurement {
    tree_name: &'static str,
    tree_size: usize,
    trial: usize,
    insertion_ns: u128,
    search_count: usize,
    search_ns: u128,
}

fn benchmark_tree<T, F>(tree_name: &'static str, make_tree: F) -> Vec<Measurement>
where
    T: BinaryTree,
    F: Fn() -> T,
{
    let mut results = Vec::new();

    for &tree_size in &TREE_SIZES {
        for trial in 1..=TRIALS {
            let mut tree = make_tree();

            let insertion_start = Instant::now();

            for key in 1..=tree_size as u32 {
                black_box(tree.insert(black_box(key)));
            }

            let insertion_ns = insertion_start.elapsed().as_nanos();

            let search_count = tree_size / 10;
            let search_start = Instant::now();

            for key in 1..=search_count as u32 {
                black_box(tree.contains(black_box(key)));
            }

            let search_ns = search_start.elapsed().as_nanos();

            results.push(Measurement {
                tree_name,
                tree_size,
                trial,
                insertion_ns,
                search_count,
                search_ns,
            });

            println!(
                "{} | Size: {} | Trial: {}/{} | Insertion: {} ns | Search: {} ns",
                tree_name, tree_size, trial, TRIALS, insertion_ns, search_ns
            );
        }
    }

    results
}

fn save_results(results: &[Measurement]) -> std::io::Result<()> {
    create_dir_all("benchmark_results")?;

    let insertion_file = File::create("benchmark_results/insertion_results.csv")?;
    let search_file = File::create("benchmark_results/search_results.csv")?;

    let mut insertion_writer = BufWriter::new(insertion_file);
    let mut search_writer = BufWriter::new(search_file);

    writeln!(
        insertion_writer,
        "tree,tree_size,trial,insertion_time_ns"
    )?;

    writeln!(
        search_writer,
        "tree,tree_size,trial,search_count,search_time_ns"
    )?;

    for result in results {
        writeln!(
            insertion_writer,
            "{},{},{},{}",
            result.tree_name,
            result.tree_size,
            result.trial,
            result.insertion_ns
        )?;

        writeln!(
            search_writer,
            "{},{},{},{},{}",
            result.tree_name,
            result.tree_size,
            result.trial,
            result.search_count,
            result.search_ns
        )?;
    }

    println!("\nBenchmark results saved successfully.");
    println!("Insertion: benchmark_results/insertion_results.csv");
    println!("Search: benchmark_results/search_results.csv");

    Ok(())
}

fn main() -> std::io::Result<()> {
    println!("Starting Red-Black Tree benchmark...\n");

    let results = benchmark_tree("red_black", RBTree::new);

    save_results(&results)?;

    println!("\nRed-Black Tree benchmark completed.");

    Ok(())
}
