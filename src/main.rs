mod solver;
use std::{env, time::Instant};

use solver::solve_fast;

use crate::solver::solve_slow;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <filename> [--slow, --fast]", args[0]);
        std::process::exit(1);
    }

    let filename = &args[1];
    let is_slow = args.len() > 2 && args[2] == "--slow";

    let solver = if is_slow {
        solve_slow::solve_slow
    } else {
        solve_fast::solve_fast
    };

    let start = Instant::now();

    match solver(filename.to_string()) {
        Ok(contents) => {
            let duration = start.elapsed();
            println!("File contents: {}", contents);
            println!("Fast solver execution time: {:?}", duration);
        }
        Err(e) => {
            println!("Error reading file: {}", e);
        }
    }
}
