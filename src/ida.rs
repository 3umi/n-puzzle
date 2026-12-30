use crate::cli::Heuristic;
use crate::heuristics::goal_positions;
use crate::puzzle::Puzzle;
use crate::solver::Solution;

// IDA*: a depth-first search that gives up on a path as soon as f = g + h
// goes over a limit. If the goal isn't found, the limit is raised to the
// smallest f that went over it, and the search starts again. Every smaller
// limit has failed before, so the first solution found is a shortest one.
// Only the current path is kept in memory.
//
// Millions of boards are visited, so h is not computed from scratch for each
// one: a move changes a single tile, so h is updated from the previous value.
struct Search {
    size: usize,
    heuristic: Heuristic,
    goal_pos: Vec<usize>,
    goal_row: Vec<usize>,
    goal_col: Vec<usize>,
    tiles: Vec<u16>,
    // Tiles that must step out of each row / column (linear conflict).
    row_lifts: Vec<u32>,
    col_lifts: Vec<u32>,
    tails: Vec<usize>,
    // Every cell the empty cell went through, start included.
    path: Vec<usize>,
    selected: usize,
    max_in_memory: usize,
}

enum Outcome {
    Found,
    // Smallest f that went over the limit.
    Over(u32),
}

impl Search {
    // Tiles of this line that belong to it, minus the longest group already
    // in goal order.
    fn count_lifts(&mut self, is_row: bool, line: usize) -> u32 {
        let mut count = 0;
        self.tails.clear();
        for i in 0..self.size {
            let cell = if is_row {
                line * self.size + i
            } else {
                i * self.size + line
            };
            let tile = self.tiles[cell] as usize;
            if tile == 0 {
                continue;
            }
            let (goal_line, key) = if is_row {
                (self.goal_row[tile], self.goal_col[tile])
            } else {
                (self.goal_col[tile], self.goal_row[tile])
            };
            if goal_line != line {
                continue;
            }
            count += 1;
            // tails[k]: smallest end of an increasing group of k + 1 tiles.
            match self.tails.iter().position(|&tail| tail > key) {
                Some(k) => self.tails[k] = key,
                None => self.tails.push(key),
            }
        }
        (count - self.tails.len()) as u32
    }

    // Slides the tile in `from` into the empty cell `to`.
    fn slide(&mut self, from: usize, to: usize) {
        self.tiles[to] = self.tiles[from];
        self.tiles[from] = 0;
    }

    fn visit(&mut self, g: u32, h: u32, limit: u32) -> Outcome {
        debug_assert_eq!(
            h,
            self.heuristic.function()(&self.tiles, &self.goal_pos, self.size)
        );
        self.selected += 1;
        self.max_in_memory = self.max_in_memory.max(self.path.len());
        // For all three heuristics, only the goal has h = 0.
        if h == 0 {
            return Outcome::Found;
        }

        let size = self.size;
        let empty = self.path[self.path.len() - 1];
        let previous = self.path.len().checked_sub(2).map(|i| self.path[i]);
        let (row, col) = (empty / size, empty % size);
        let moves = [
            (row > 0, empty.wrapping_sub(size)),
            (row + 1 < size, empty + size),
            (col > 0, empty.wrapping_sub(1)),
            (col + 1 < size, empty + 1),
        ];
        let mut smallest = u32::MAX;

        for (on_board, from) in moves {
            // Going straight back is never part of a shortest path.
            if !on_board || Some(from) == previous {
                continue;
            }
            let tile = self.tiles[from] as usize;
            let (from_row, from_col) = (from / size, from % size);
            let vertical = from_col == col;

            if let Heuristic::Misplaced = self.heuristic {
                let goal = self.goal_pos[tile];
                let next_h = h + u32::from(empty != goal) - u32::from(from != goal);
                match self.enter(from, empty, g + 1, next_h, limit) {
                    Outcome::Found => return Outcome::Found,
                    Outcome::Over(f) => smallest = smallest.min(f),
                }
                continue;
            }

            let (goal_row, goal_col) = (self.goal_row[tile], self.goal_col[tile]);
            let before = from_row.abs_diff(goal_row) + from_col.abs_diff(goal_col);
            let after = row.abs_diff(goal_row) + col.abs_diff(goal_col);
            let next_h = h + after as u32 - before as u32;

            if let Heuristic::Manhattan = self.heuristic {
                match self.enter(from, empty, g + 1, next_h, limit) {
                    Outcome::Found => return Outcome::Found,
                    Outcome::Over(f) => smallest = smallest.min(f),
                }
                continue;
            }

            // A tile sliding up or down keeps the order of its column, so
            // only the two rows change (and the opposite for left / right).
            let (a, b) = if vertical {
                (from_row, row)
            } else {
                (from_col, col)
            };
            self.slide(from, empty);
            let new = (self.count_lifts(vertical, a), self.count_lifts(vertical, b));
            self.slide(empty, from);
            let lifts = if vertical {
                &mut self.row_lifts
            } else {
                &mut self.col_lifts
            };
            let old = (lifts[a], lifts[b]);
            (lifts[a], lifts[b]) = new;
            let next_h = next_h + 2 * (new.0 + new.1) - 2 * (old.0 + old.1);
            let outcome = self.enter(from, empty, g + 1, next_h, limit);
            let lifts = if vertical {
                &mut self.row_lifts
            } else {
                &mut self.col_lifts
            };
            (lifts[a], lifts[b]) = old;
            match outcome {
                Outcome::Found => return Outcome::Found,
                Outcome::Over(f) => smallest = smallest.min(f),
            }
        }
        Outcome::Over(smallest)
    }

    // Makes the move, explores from there, then undoes it (unless the goal
    // was found, to keep the path).
    fn enter(&mut self, from: usize, empty: usize, g: u32, h: u32, limit: u32) -> Outcome {
        if g + h > limit {
            return Outcome::Over(g + h);
        }
        self.slide(from, empty);
        self.path.push(from);
        let outcome = self.visit(g, h, limit);
        if let Outcome::Over(_) = outcome {
            self.path.pop();
            self.slide(empty, from);
        }
        outcome
    }
}

pub fn solve(puzzle: &Puzzle, goal: &[u16], heuristic: Heuristic) -> Solution {
    let size = puzzle.size;
    let goal_pos = goal_positions(goal);
    let empty = puzzle.tiles.iter().position(|&t| t == 0).unwrap();
    let h = heuristic.function()(&puzzle.tiles, &goal_pos, size);
    let mut search = Search {
        size,
        heuristic,
        goal_row: goal_pos.iter().map(|g| g / size).collect(),
        goal_col: goal_pos.iter().map(|g| g % size).collect(),
        goal_pos,
        tiles: puzzle.tiles.clone(),
        row_lifts: vec![0; size],
        col_lifts: vec![0; size],
        tails: Vec::with_capacity(size),
        path: vec![empty],
        selected: 0,
        max_in_memory: 0,
    };
    for line in 0..size {
        search.row_lifts[line] = search.count_lifts(true, line);
        search.col_lifts[line] = search.count_lifts(false, line);
    }

    // Only called on solvable boards, so this always ends.
    let mut limit = h;
    while let Outcome::Over(next) = search.visit(0, h, limit) {
        limit = next;
    }

    let mut board = puzzle.tiles.clone();
    let mut path = vec![board.clone()];
    for cells in search.path.windows(2) {
        board.swap(cells[0], cells[1]);
        path.push(board.clone());
    }
    Solution {
        path,
        selected: search.selected,
        max_in_memory: search.max_in_memory,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator::{random_board, scrambled_board};
    use crate::goal::snail_goal;
    use crate::neighbours::neighbours;
    use crate::solver;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    const ALL: [Heuristic; 3] = [
        Heuristic::Manhattan,
        Heuristic::Misplaced,
        Heuristic::LinearConflict,
    ];

    // Same number of moves as A*, and a legal path from the board to the goal.
    fn same_as_astar(size: usize, tiles: Vec<u16>, heuristic: Heuristic) {
        let goal = snail_goal(size);
        let puzzle = Puzzle { size, tiles };
        let ida = solve(&puzzle, &goal, heuristic);
        let astar = solver::solve(&puzzle, &goal, heuristic.function());
        assert_eq!(ida.path.len(), astar.path.len());
        assert_eq!(ida.path[0], puzzle.tiles);
        assert_eq!(ida.path[ida.path.len() - 1], goal);
        for pair in ida.path.windows(2) {
            assert!(neighbours(&pair[0], size).contains(&pair[1]));
        }
    }

    #[test]
    fn goal_needs_no_move() {
        for heuristic in ALL {
            same_as_astar(3, snail_goal(3), heuristic);
        }
    }

    #[test]
    fn random_small_boards_match_astar() {
        let mut rng = StdRng::seed_from_u64(11);
        for heuristic in ALL {
            for _ in 0..5 {
                same_as_astar(2, random_board(2, &mut rng), heuristic);
                same_as_astar(3, scrambled_board(3, 30, &mut rng), heuristic);
            }
        }
        for _ in 0..20 {
            same_as_astar(3, random_board(3, &mut rng), Heuristic::LinearConflict);
        }
    }

    #[test]
    fn scrambled_big_boards_match_astar() {
        let mut rng = StdRng::seed_from_u64(12);
        for size in [4, 5, 8] {
            for heuristic in [Heuristic::Manhattan, Heuristic::LinearConflict] {
                let board = scrambled_board(size, 25, &mut rng);
                same_as_astar(size, board, heuristic);
            }
        }
    }

    #[test]
    fn only_the_path_is_in_memory() {
        let mut rng = StdRng::seed_from_u64(13);
        let puzzle = Puzzle {
            size: 3,
            tiles: random_board(3, &mut rng),
        };
        let solution = solve(&puzzle, &snail_goal(3), Heuristic::LinearConflict);
        assert_eq!(solution.max_in_memory, solution.path.len());
    }
}
