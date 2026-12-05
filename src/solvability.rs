// Every move swaps the empty cell with a neighbour. That is one swap, so it
// flips the parity of the permutation (board -> goal), and it moves the empty
// cell by one cell, so it also flips the parity of its distance to its goal
// cell. Both parities flip together, so whether they are equal never changes.
// At the goal both are even, so a board can reach the goal only if its two
// parities are equal. The reverse is also true (classic result: exactly half
// of all boards are reachable), which the exhaustive tests below check.

fn permutation_is_odd(tiles: &[u16], goal: &[u16]) -> bool {
    let mut goal_pos = vec![0; goal.len()];
    for (i, &tile) in goal.iter().enumerate() {
        goal_pos[tile as usize] = i;
    }

    // A cycle of length k needs k - 1 swaps, so swaps = cells - cycles.
    let mut visited = vec![false; tiles.len()];
    let mut cycles = 0;
    for start in 0..tiles.len() {
        if visited[start] {
            continue;
        }
        cycles += 1;
        let mut i = start;
        while !visited[i] {
            visited[i] = true;
            i = goal_pos[tiles[i] as usize];
        }
    }
    (tiles.len() - cycles) % 2 == 1
}

fn empty_distance_is_odd(tiles: &[u16], goal: &[u16], size: usize) -> bool {
    let from = tiles.iter().position(|&t| t == 0).unwrap();
    let to = goal.iter().position(|&t| t == 0).unwrap();
    let distance = (from / size).abs_diff(to / size) + (from % size).abs_diff(to % size);
    distance % 2 == 1
}

pub fn is_solvable(tiles: &[u16], goal: &[u16], size: usize) -> bool {
    permutation_is_odd(tiles, goal) == empty_distance_is_odd(tiles, goal, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::snail_goal;
    use std::collections::{HashSet, VecDeque};

    fn slide(tiles: &[u16], size: usize, dr: i32, dc: i32) -> Vec<u16> {
        let empty = tiles.iter().position(|&t| t == 0).unwrap();
        let row = (empty / size) as i32 + dr;
        let col = (empty % size) as i32 + dc;
        let mut board = tiles.to_vec();
        board.swap(empty, row as usize * size + col as usize);
        board
    }

    fn reachable_from_goal(size: usize) -> HashSet<Vec<u16>> {
        let n = size as i32;
        let goal = snail_goal(size);
        let mut seen = HashSet::from([goal.clone()]);
        let mut queue = VecDeque::from([goal]);
        while let Some(board) = queue.pop_front() {
            let empty = board.iter().position(|&t| t == 0).unwrap();
            let (row, col) = ((empty / size) as i32, (empty % size) as i32);
            for (dr, dc) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                if row + dr < 0 || row + dr >= n || col + dc < 0 || col + dc >= n {
                    continue;
                }
                let next = slide(&board, size, dr, dc);
                if seen.insert(next.clone()) {
                    queue.push_back(next);
                }
            }
        }
        seen
    }

    fn all_boards(size: usize) -> Vec<Vec<u16>> {
        fn build(rest: &mut Vec<u16>, board: &mut Vec<u16>, out: &mut Vec<Vec<u16>>) {
            if rest.is_empty() {
                out.push(board.clone());
                return;
            }
            for i in 0..rest.len() {
                let tile = rest.remove(i);
                board.push(tile);
                build(rest, board, out);
                board.pop();
                rest.insert(i, tile);
            }
        }
        let mut rest: Vec<u16> = (0..(size * size) as u16).collect();
        let mut out = Vec::new();
        build(&mut rest, &mut Vec::new(), &mut out);
        out
    }

    fn matches_real_reachability(size: usize) {
        let goal = snail_goal(size);
        let reachable = reachable_from_goal(size);
        let boards = all_boards(size);
        assert_eq!(reachable.len() * 2, boards.len());
        for board in &boards {
            assert_eq!(
                is_solvable(board, &goal, size),
                reachable.contains(board),
                "wrong answer for {:?}",
                board
            );
        }
    }

    #[test]
    fn goal_is_solvable() {
        for size in 2..=6 {
            assert!(is_solvable(&snail_goal(size), &snail_goal(size), size));
        }
    }

    #[test]
    fn goal_with_two_tiles_swapped_is_unsolvable() {
        for size in 2..=6 {
            let goal = snail_goal(size);
            let mut board = goal.clone();
            board.swap(0, 1);
            assert!(!is_solvable(&board, &goal, size));
        }
    }

    #[test]
    fn a_few_moves_from_the_goal_is_solvable() {
        let goal = snail_goal(4);
        let mut board = goal.clone();
        for (dr, dc) in [(0, -1), (-1, 0), (0, 1), (0, 1), (1, 0), (1, 0)] {
            board = slide(&board, 4, dr, dc);
        }
        assert!(is_solvable(&board, &goal, 4));
    }

    #[test]
    fn every_2x2_board() {
        matches_real_reachability(2);
    }

    #[test]
    fn every_3x3_board() {
        matches_real_reachability(3);
    }
}
