use crate::cli::Algorithm;
use crate::solver::Solution;

// Every cell gets the width of the biggest tile, so columns line up.
pub fn format_board(tiles: &[u16], size: usize) -> String {
    let width = (tiles.len() - 1).to_string().len();
    let mut rows: Vec<String> = Vec::with_capacity(size);
    for row in tiles.chunks(size) {
        let cells: Vec<String> = row.iter().map(|t| format!("{:>width$}", t)).collect();
        rows.push(cells.join(" "));
    }
    rows.join("\n")
}

// The tile that moved is the one now sitting where the empty cell was.
pub fn describe_move(before: &[u16], after: &[u16], size: usize) -> String {
    let old_empty = before.iter().position(|&t| t == 0).unwrap();
    let new_empty = after.iter().position(|&t| t == 0).unwrap();
    let direction = if old_empty + size == new_empty {
        "up"
    } else if old_empty == new_empty + size {
        "down"
    } else if old_empty + 1 == new_empty {
        "left"
    } else {
        "right"
    };
    format!("tile {} slides {}", after[old_empty], direction)
}

pub fn format_solution(solution: &Solution, size: usize, algorithm: Algorithm) -> String {
    let path = &solution.path;
    if path.is_empty() {
        return String::from("No solution found.");
    }

    let mut out = format!("Start:\n{}\n", format_board(&path[0], size));
    for (i, pair) in path.windows(2).enumerate() {
        out += &format!(
            "\nMove {}: {}\n{}\n",
            i + 1,
            describe_move(&pair[0], &pair[1], size),
            format_board(&pair[1], size)
        );
    }

    let moves = path.len() - 1;
    if moves == 0 {
        out += "\nAlready solved: 0 moves.\n";
    } else if moves == 1 {
        out += "\nSolved in 1 move.\n";
    } else {
        out += &format!("\nSolved in {} moves.\n", moves);
    }
    // IDA* has no open set: it counts every board it explores, restarts
    // included.
    let selected = match algorithm {
        Algorithm::AStar => "States selected from the open set",
        Algorithm::Ida => "States explored, counting repeats",
    };
    out += &format!("{} (time complexity): {}\n", selected, solution.selected);
    out += &format!(
        "Max states in memory at once (size complexity): {}",
        solution.max_in_memory
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_3x3_is_a_grid() {
        let board = format_board(&[1, 2, 3, 8, 0, 4, 7, 6, 5], 3);
        assert_eq!(board, "1 2 3\n8 0 4\n7 6 5");
    }

    #[test]
    fn board_4x4_columns_line_up() {
        let board = format_board(&[1, 2, 3, 4, 12, 13, 14, 5, 11, 0, 15, 6, 10, 9, 8, 7], 4);
        assert_eq!(board, " 1  2  3  4\n12 13 14  5\n11  0 15  6\n10  9  8  7");
    }

    #[test]
    fn every_direction_is_named() {
        let middle = [1, 2, 3, 8, 0, 4, 7, 6, 5];
        let cases = [
            ([1, 2, 3, 8, 6, 4, 7, 0, 5], "tile 6 slides up"),
            ([1, 0, 3, 8, 2, 4, 7, 6, 5], "tile 2 slides down"),
            ([1, 2, 3, 8, 4, 0, 7, 6, 5], "tile 4 slides left"),
            ([1, 2, 3, 0, 8, 4, 7, 6, 5], "tile 8 slides right"),
        ];
        for (after, expected) in cases {
            assert_eq!(describe_move(&middle, &after, 3), expected);
        }
    }

    #[test]
    fn full_solution() {
        let solution = Solution {
            path: vec![
                vec![1, 2, 3, 8, 4, 0, 7, 6, 5],
                vec![1, 2, 3, 8, 0, 4, 7, 6, 5],
            ],
            selected: 2,
            max_in_memory: 4,
        };
        let expected = "\
Start:
1 2 3
8 4 0
7 6 5

Move 1: tile 4 slides right
1 2 3
8 0 4
7 6 5

Solved in 1 move.
States selected from the open set (time complexity): 2
Max states in memory at once (size complexity): 4";
        assert_eq!(format_solution(&solution, 3, Algorithm::AStar), expected);
    }

    #[test]
    fn goal_is_already_solved() {
        let solution = Solution {
            path: vec![vec![1, 2, 3, 8, 0, 4, 7, 6, 5]],
            selected: 1,
            max_in_memory: 1,
        };
        assert!(
            format_solution(&solution, 3, Algorithm::AStar).contains("Already solved: 0 moves.")
        );
    }
}
