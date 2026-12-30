mod cli;
mod generator;
mod goal;
mod heuristics;
mod neighbours;
mod output;
mod parser;
mod puzzle;
mod solvability;
mod solver;

use crate::cli::{Command, Heuristic, Input};
use crate::puzzle::Puzzle;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let options = match cli::parse_args(&args) {
        Ok(Command::Run(options)) => options,
        Ok(Command::Help) => {
            println!("{}", cli::USAGE);
            return;
        }
        Err(e) => {
            eprintln!("error: {}", e);
            eprintln!("{}", cli::USAGE);
            process::exit(1);
        }
    };

    let puzzle: Puzzle = match options.input {
        Input::File(path) => match parser::parse_file(&path) {
            Ok(puzzle) => puzzle,
            Err(e) => {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        },
        Input::Random { size, moves } => {
            let mut rng = rand::rng();
            let tiles = match moves {
                Some(moves) => generator::scrambled_board(size, moves, &mut rng),
                None => generator::random_board(size, &mut rng),
            };
            Puzzle { size, tiles }
        }
    };
    let goal = goal::snail_goal(puzzle.size);
    if !solvability::is_solvable(&puzzle.tiles, &goal, puzzle.size) {
        println!(
            "Start:\n{}\n",
            output::format_board(&puzzle.tiles, puzzle.size)
        );
        println!("This puzzle is unsolvable.");
        process::exit(1);
    }

    let heuristic = match options.heuristic {
        Heuristic::Manhattan => heuristics::manhattan,
        Heuristic::Misplaced => heuristics::misplaced,
        Heuristic::LinearConflict => heuristics::linear_conflict,
    };
    let solution = solver::solve(&puzzle, &goal, heuristic);
    println!("{}", output::format_solution(&solution, puzzle.size));
}
