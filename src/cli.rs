use crate::heuristics;
use crate::parser::MAX_SIZE;

pub const USAGE: &str = "\
usage: n-puzzle [options] <file>
       n-puzzle [options] --random <size> [--moves <n>]

options:
  -a, --algo <name>       ida (default) or astar (same number of moves, but
                          keeps every board it has seen in memory)
  -H, --heuristic <name>  linear-conflict (default), manhattan or misplaced
  -r, --random <size>     solve a random solvable board of this size
  -m, --moves <n>         with --random: start from the goal and make n random
                          moves instead (easier boards, good for big sizes)
  -h, --help              show this message";

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Algorithm {
    AStar,
    Ida,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Heuristic {
    Manhattan,
    Misplaced,
    LinearConflict,
}

impl Heuristic {
    pub fn function(self) -> fn(&[u16], &[usize], usize) -> u32 {
        match self {
            Heuristic::Manhattan => heuristics::manhattan,
            Heuristic::Misplaced => heuristics::misplaced,
            Heuristic::LinearConflict => heuristics::linear_conflict,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Input {
    File(String),
    Random { size: usize, moves: Option<usize> },
}

#[derive(Debug, PartialEq)]
pub struct Options {
    pub input: Input,
    pub algorithm: Algorithm,
    pub heuristic: Heuristic,
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Run(Options),
    Help,
}

fn parse_heuristic(name: &str) -> Result<Heuristic, String> {
    match name {
        "manhattan" => Ok(Heuristic::Manhattan),
        "misplaced" => Ok(Heuristic::Misplaced),
        "linear-conflict" => Ok(Heuristic::LinearConflict),
        _ => Err(format!(
            "unknown heuristic '{}': use manhattan, misplaced or linear-conflict",
            name
        )),
    }
}

fn parse_algorithm(name: &str) -> Result<Algorithm, String> {
    match name {
        "astar" => Ok(Algorithm::AStar),
        "ida" => Ok(Algorithm::Ida),
        _ => Err(format!("unknown algorithm '{}': use astar or ida", name)),
    }
}

fn parse_number(option: &str, value: &str) -> Result<usize, String> {
    if !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{}: '{}' is not a number", option, value));
    }
    value
        .parse::<usize>()
        .map_err(|e| format!("{}: '{}': {}", option, value, e))
}

// args does not include the program name.
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut algorithm: Option<Algorithm> = None;
    let mut heuristic: Option<Heuristic> = None;
    let mut file: Option<String> = None;
    let mut size: Option<usize> = None;
    let mut moves: Option<usize> = None;
    let mut i = 0;

    while i < args.len() {
        let arg = args[i].as_str();
        let takes_value = matches!(
            arg,
            "-a" | "--algo" | "-H" | "--heuristic" | "-r" | "--random" | "-m" | "--moves"
        );
        let value = if takes_value {
            i += 1;
            match args.get(i) {
                Some(value) => Some(value.as_str()),
                None => return Err(format!("{} needs a value", arg)),
            }
        } else {
            None
        };

        match (arg, value) {
            ("-h" | "--help", _) => return Ok(Command::Help),
            ("-a" | "--algo", Some(v)) => {
                if algorithm.is_some() {
                    return Err(String::from("algorithm given more than once"));
                }
                algorithm = Some(parse_algorithm(v)?);
            }
            ("-H" | "--heuristic", Some(v)) => {
                if heuristic.is_some() {
                    return Err(String::from("heuristic given more than once"));
                }
                heuristic = Some(parse_heuristic(v)?);
            }
            ("-r" | "--random", Some(v)) => {
                if size.is_some() {
                    return Err(String::from("--random given more than once"));
                }
                let n = parse_number(arg, v)?;
                if !(2..=MAX_SIZE).contains(&n) {
                    return Err(format!(
                        "invalid size {}: must be between 2 and {}",
                        n, MAX_SIZE
                    ));
                }
                size = Some(n);
            }
            ("-m" | "--moves", Some(v)) => {
                if moves.is_some() {
                    return Err(String::from("--moves given more than once"));
                }
                moves = Some(parse_number(arg, v)?);
            }
            _ if arg.starts_with('-') && arg != "-" => {
                return Err(format!("unknown option '{}'", arg));
            }
            _ => {
                if file.is_some() {
                    return Err(String::from("more than one file given"));
                }
                file = Some(arg.to_string());
            }
        }
        i += 1;
    }

    let input = match (file, size) {
        (Some(_), Some(_)) => {
            return Err(String::from("give either a file or --random, not both"));
        }
        (None, None) => return Err(String::from("no file or --random given")),
        (Some(path), None) => {
            if moves.is_some() {
                return Err(String::from("--moves only works with --random"));
            }
            Input::File(path)
        }
        (None, Some(size)) => Input::Random { size, moves },
    };

    Ok(Command::Run(Options {
        input,
        algorithm: algorithm.unwrap_or(Algorithm::Ida),
        heuristic: heuristic.unwrap_or(Heuristic::LinearConflict),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        parse_args(&args)
    }

    fn run(input: Input, heuristic: Heuristic) -> Result<Command, String> {
        Ok(Command::Run(Options {
            input,
            algorithm: Algorithm::Ida,
            heuristic,
        }))
    }

    #[test]
    fn file_with_default_heuristic() {
        let file = Input::File(String::from("board.txt"));
        assert_eq!(parse(&["board.txt"]), run(file, Heuristic::LinearConflict));
    }

    #[test]
    fn every_heuristic_name() {
        for (name, heuristic) in [
            ("manhattan", Heuristic::Manhattan),
            ("misplaced", Heuristic::Misplaced),
            ("linear-conflict", Heuristic::LinearConflict),
        ] {
            let file = Input::File(String::from("b.txt"));
            assert_eq!(parse(&["-H", name, "b.txt"]), run(file, heuristic));
        }
    }

    #[test]
    fn every_algorithm_name() {
        for (name, algorithm) in [("ida", Algorithm::Ida), ("astar", Algorithm::AStar)] {
            let expected = Options {
                input: Input::File(String::from("b.txt")),
                algorithm,
                heuristic: Heuristic::LinearConflict,
            };
            assert_eq!(parse(&["-a", name, "b.txt"]), Ok(Command::Run(expected)));
        }
    }

    #[test]
    fn options_can_come_in_any_order() {
        let random = Input::Random {
            size: 4,
            moves: Some(30),
        };
        assert_eq!(
            parse(&["--moves", "30", "--heuristic", "misplaced", "--random", "4"]),
            run(random, Heuristic::Misplaced)
        );
    }

    #[test]
    fn random_without_moves() {
        let random = Input::Random {
            size: 3,
            moves: None,
        };
        assert_eq!(parse(&["-r", "3"]), run(random, Heuristic::LinearConflict));
    }

    #[test]
    fn help_wins_over_everything() {
        assert_eq!(parse(&["-r", "3", "--help"]), Ok(Command::Help));
        assert_eq!(parse(&["-h"]), Ok(Command::Help));
    }

    #[test]
    fn bad_input_is_an_error() {
        let bad: &[&[&str]] = &[
            &[],
            &["a.txt", "b.txt"],
            &["a.txt", "-r", "3"],
            &["a.txt", "-m", "10"],
            &["-m", "10"],
            &["-H", "random", "a.txt"],
            &["-H", "manhattan", "-H", "misplaced", "a.txt"],
            &["-H"],
            &["-a"],
            &["-a", "bfs", "a.txt"],
            &["-a", "ida", "-a", "astar", "a.txt"],
            &["-r"],
            &["-r", "1"],
            &["-r", "257"],
            &["-r", "+3"],
            &["-r", "abc"],
            &["-r", "3", "-m", "-5"],
            &["--verbose", "a.txt"],
        ];
        for args in bad {
            assert!(parse(args).is_err(), "should fail: {:?}", args);
        }
    }
}
