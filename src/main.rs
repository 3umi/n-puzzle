use std::env;
use std::fs;
use std::process;

struct Puzzle {
    size: usize,
    tiles: Vec<usize>,
}

fn read_file(path: &str) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(content),
        Err(err) => Err(format!("cannot read '{}': {}", path, err)),
    }
}

fn clean_lines(text: &str) -> Vec<&str> {
    let mut puzzle: Vec<&str> = Vec::new();

    for line in text.lines() {
        let line = match line.find('#') {
            Some(i) => &line[..i],
            None => line,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        puzzle.push(line);
    }
    puzzle
}

fn parse_puzzle(lines: &[&str]) -> Result<Puzzle, String> {
    if lines.is_empty() {
        return Err(String::from("empty file"));
    }

    let size: usize = match lines[0].parse::<usize>() {
        Ok(size) => size,
        Err(e) => {
            return Err(format!("invalid size: {}", e));
        }
    };

    let mut tiles: Vec<usize> = Vec::new();
    for line in &lines[1..] {
        for word in line.split_whitespace() {
            let tile = match word.parse::<usize>() {
                Ok(tile) => tile,
                Err(e) => {
                    return Err(format!("invalid tile '{}': {}", word, e));
                }
            };
            tiles.push(tile);
        }
    }
    Ok(Puzzle { size, tiles })
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("usage: n-puzzle <file>");
        process::exit(1);
    }

    let contents = match read_file(&args[1]) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("error: {}", e);
            process::exit(1);
        }
    };

    let lines = clean_lines(&contents);
    let puzzle: Puzzle = match parse_puzzle(&lines) {
        Ok(puzzle) => puzzle,
        Err(e) => {
            eprintln!("error: {}", e);
            process::exit(1);
        }
    };

    println!("Size: {}", puzzle.size);
    println!("Tiles: {:?}", puzzle.tiles)
}
