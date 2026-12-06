use crate::goal::snail_goal;
use crate::neighbours::neighbours;
use crate::solvability::is_solvable;
use rand::Rng;
use rand::seq::{IndexedRandom, SliceRandom};

// Shuffles every tile, then fixes the half of the boards that can't reach
// the goal: swapping two numbered tiles flips the parity of the permutation
// without moving the empty cell, which turns an unsolvable board into a
// solvable one. For a given empty cell this pairs each unsolvable board with
// exactly one solvable board, so every solvable board is equally likely.
pub fn random_board<R: Rng + ?Sized>(size: usize, rng: &mut R) -> Vec<u16> {
    let goal = snail_goal(size);
    let mut tiles: Vec<u16> = (0..size * size).map(|t| t as u16).collect();
    tiles.shuffle(rng);

    if !is_solvable(&tiles, &goal, size) {
        let mut numbered = (0..tiles.len()).filter(|&i| tiles[i] != 0);
        let a = numbered.next().unwrap();
        let b = numbered.next().unwrap();
        tiles.swap(a, b);
    }
    tiles
}

// Starts from the goal and makes `moves` random legal moves, never undoing
// the previous one. Every move is legal, so the board is always solvable,
// and it needs at most `moves` moves: handy for demos on big boards.
pub fn scrambled_board<R: Rng + ?Sized>(size: usize, moves: usize, rng: &mut R) -> Vec<u16> {
    let mut board = snail_goal(size);
    let mut previous: Option<Vec<u16>> = None;

    for _ in 0..moves {
        let options: Vec<Vec<u16>> = neighbours(&board, size)
            .into_iter()
            .filter(|next| previous.as_ref() != Some(next))
            .collect();
        let next = options.choose(rng).unwrap().clone();
        previous = Some(board);
        board = next;
    }
    board
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use std::collections::HashMap;

    fn is_permutation(tiles: &[u16]) -> bool {
        let mut sorted = tiles.to_vec();
        sorted.sort();
        sorted.iter().enumerate().all(|(i, &t)| t as usize == i)
    }

    #[test]
    fn boards_are_valid_and_solvable() {
        let mut rng = StdRng::seed_from_u64(42);
        for size in 2..=6 {
            let goal = snail_goal(size);
            for _ in 0..200 {
                let board = random_board(size, &mut rng);
                assert_eq!(board.len(), size * size);
                assert!(is_permutation(&board));
                assert!(is_solvable(&board, &goal, size));
            }
        }
    }

    #[test]
    fn every_solvable_2x2_board_shows_up_about_equally() {
        // A 2x2 has 24 boards, 12 of them solvable.
        let mut rng = StdRng::seed_from_u64(7);
        let mut counts: HashMap<Vec<u16>, usize> = HashMap::new();
        for _ in 0..12_000 {
            *counts.entry(random_board(2, &mut rng)).or_default() += 1;
        }
        assert_eq!(counts.len(), 12);
        for count in counts.values() {
            assert!((800..1200).contains(count), "unbalanced: {:?}", counts);
        }
    }

    #[test]
    fn scrambled_boards_are_solvable_and_moved() {
        let mut rng = StdRng::seed_from_u64(3);
        for size in [2, 3, 4, 17] {
            let goal = snail_goal(size);
            assert_eq!(scrambled_board(size, 0, &mut rng), goal);
            for _ in 0..20 {
                let board = scrambled_board(size, 25, &mut rng);
                assert!(is_permutation(&board));
                assert!(is_solvable(&board, &goal, size));
            }
        }
    }

    #[test]
    fn one_move_is_one_slide_away_from_the_goal() {
        let mut rng = StdRng::seed_from_u64(5);
        let goal = snail_goal(4);
        let board = scrambled_board(4, 1, &mut rng);
        assert!(neighbours(&goal, 4).contains(&board));
    }

    #[test]
    fn works_for_large_sizes() {
        let mut rng = StdRng::seed_from_u64(1);
        for size in [17, 256] {
            let board = random_board(size, &mut rng);
            assert!(is_permutation(&board));
            assert!(is_solvable(&board, &snail_goal(size), size));
        }
    }
}
