use crate::puzzle::Puzzle;
use std::fs;

pub const MAX_SIZE: usize = 256;

fn read_file(path: &str) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(content),
        Err(err) => Err(format!("cannot read '{}': {}", path, err)),
    }
}

fn clean_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = Vec::new();

    for line in text.lines() {
        let line = match line.find('#') {
            Some(i) => &line[..i],
            None => line,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        lines.push(line);
    }
    lines
}

fn parse_number(word: &str) -> Option<usize> {
    if !word.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    word.parse::<usize>().ok()
}

fn parse_puzzle(lines: &[&str]) -> Result<Puzzle, String> {
    if lines.is_empty() {
        return Err(String::from("empty file"));
    }

    let size: usize = match parse_number(lines[0]) {
        Some(size) => size,
        None => {
            return Err(format!("invalid size: '{}'", lines[0]));
        }
    };

    if size < 2 || size > MAX_SIZE {
        return Err(format!(
            "invalid size {}: must be between 2 and {}",
            size, MAX_SIZE
        ));
    }

    if lines[1..].len() != size {
        return Err(format!(
            "expected {} rows, found {}",
            size,
            lines[1..].len()
        ));
    }

    let mut tiles: Vec<u16> = Vec::new();
    let mut seen = vec![false; size * size];

    for (i, line) in lines[1..].iter().enumerate() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() != size {
            return Err(format!(
                "row {}: expected {} tiles, found {}",
                i + 1,
                size,
                words.len()
            ));
        }
        for word in words {
            let tile = match parse_number(word) {
                Some(tile) => tile,
                None => {
                    return Err(format!("invalid tile '{}'", word));
                }
            };
            if tile >= (size * size) {
                return Err(format!(
                    "invalid tile {}: must be between 0 and {}",
                    tile,
                    (size * size) - 1
                ));
            }
            if seen[tile] {
                return Err(format!("tile {} appears more than once", tile));
            }
            tiles.push(tile as u16);
            seen[tile] = true;
        }
    }

    Ok(Puzzle { size, tiles })
}

pub fn parse_file(path: &str) -> Result<Puzzle, String> {
    let content = read_file(path)?;
    let lines = clean_lines(&content);
    parse_puzzle(&lines)
}
