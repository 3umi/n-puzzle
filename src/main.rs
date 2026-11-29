use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: n-puzzle <file>");
        process::exit(1);
    }
    let contents = match fs::read_to_string(&args[1]) {
        Ok(contents) => contents,
        Err(e) => {
            eprintln!("error: cannot read '{}': {}", args[1], e);
            process::exit(1);
        }
    };
    let mut puzzle: Vec<&str> = Vec::new();
    for line in contents.lines() {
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
    if puzzle.is_empty() {
        eprintln!("error: empty file");
        process::exit(1);
    }
    let size: usize = match puzzle[0].parse::<usize>() {
        Ok(size) => size,
        Err(err) => {
            eprintln!("error: invalid size: {}", err);
            process::exit(1);
        }
    };
    let mut tiles: Vec<usize> = Vec::new();
    for line in &puzzle[1..] {
        for word in line.split_whitespace() {
            let tile = match word.parse::<usize>() {
                Ok(tile) => tile,
                Err(err) => {
                    eprintln!("error: invalid tile '{}': {}", word, err);
                    process::exit(1);
                }
            };
            tiles.push(tile);
        }
    }
    println!("Size: {}", size);
    println!("Tiles: {:?}", tiles)
}
