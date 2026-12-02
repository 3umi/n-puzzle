mod goal;
mod heuristics;
mod parser;
mod puzzle;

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

    println!("Size: {}", puzzle.size);
    println!("Tiles: {:?}", puzzle.tiles);
    for n in 2..=5 {
        println!("{}: {:?}", n, goal::snail_goal(n));
    }
    println!(
        "count is: {}",
        heuristics::misplaced(&puzzle.tiles, &goal::snail_goal(puzzle.size), puzzle.size)
    )
}
