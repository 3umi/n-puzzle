mod goal;
mod heuristics;
mod neighbours;
mod parser;
mod puzzle;
mod solvability;
mod solver;

use crate::puzzle::Puzzle;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("usage: n-puzzle <file>");
        process::exit(1);
    }

    let puzzle: Puzzle = match parser::parse_file(&args[1]) {
        Ok(puzzle) => puzzle,
        Err(e) => {
            eprintln!("error: {}", e);
            process::exit(1);
        }
    };
    let goal = goal::snail_goal(puzzle.size);
    if !solvability::is_solvable(&puzzle.tiles, &goal, puzzle.size) {
        println!("This puzzle is unsolvable.");
        process::exit(1);
    }

    let path = solver::solve(&puzzle, &goal, heuristics::manhattan);
    for board in &path {
        println!("{:?}", board);
    }
}
