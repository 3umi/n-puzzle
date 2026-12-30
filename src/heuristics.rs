pub fn misplaced(tiles: &[u16], goal_pos: &[usize], _size: usize) -> u32 {
    let mut count: u32 = 0;
    for i in 0..tiles.len() {
        if tiles[i] == 0 {
            continue;
        }
        if goal_pos[tiles[i] as usize] != i {
            count += 1;
        }
    }
    count
}

pub fn goal_positions(goal: &[u16]) -> Vec<usize> {
    let mut goal_pos: Vec<usize> = vec![0; goal.len()];
    for g in 0..goal.len() {
        goal_pos[goal[g] as usize] = g;
    }
    goal_pos
}

pub fn manhattan(tiles: &[u16], goal_pos: &[usize], size: usize) -> u32 {
    let mut total: usize = 0;

    for i in 0..tiles.len() {
        let tile = tiles[i];
        if tile == 0 {
            continue;
        }
        let g = goal_pos[tile as usize];
        let (row, col) = (i / size, i % size);
        let (goal_row, goal_col) = (g / size, g % size);
        total += row.abs_diff(goal_row) + col.abs_diff(goal_col);
    }
    total as u32
}

fn longest_in_order(keys: &[usize]) -> usize {
    if keys.is_empty() {
        return 0;
    }
    let mut best = vec![1; keys.len()];
    for i in 0..keys.len() {
        for j in 0..i {
            if keys[j] < keys[i] {
                best[i] = best[i].max(best[j] + 1);
            }
        }
    }
    *best.iter().max().unwrap()
}

pub fn linear_conflict(tiles: &[u16], goal_pos: &[usize], size: usize) -> u32 {
    let mut lifts = 0;

    for r in 0..size {
        let mut keys: Vec<usize> = Vec::new();
        for c in 0..size {
            let tile = tiles[r * size + c];
            if tile == 0 {
                continue;
            }
            let g = goal_pos[tile as usize];
            if g / size == r {
                keys.push(g % size);
            }
        }
        lifts += keys.len() - longest_in_order(&keys);
    }

    for c in 0..size {
        let mut keys: Vec<usize> = Vec::new();
        for r in 0..size {
            let tile = tiles[r * size + c];
            if tile == 0 {
                continue;
            }
            let g = goal_pos[tile as usize];
            if g % size == c {
                keys.push(g / size);
            }
        }
        lifts += keys.len() - longest_in_order(&keys);
    }
    manhattan(tiles, goal_pos, size) + 2 * lifts as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::snail_goal;

    #[test]
    fn misplaced_example_board_is_3() {
        let count = misplaced(
            &[1, 3, 4, 8, 0, 2, 7, 6, 5],
            &goal_positions(&snail_goal(3)),
            3,
        );
        assert_eq!(count, 3);
    }
    #[test]
    fn misplaced_goal_is_0() {
        let count = misplaced(&snail_goal(3), &goal_positions(&snail_goal(3)), 3);
        assert_eq!(count, 0);
    }
    #[test]
    fn manhattan_example_board_is_4() {
        let count = manhattan(
            &[1, 3, 4, 8, 0, 2, 7, 6, 5],
            &goal_positions(&snail_goal(3)),
            3,
        );
        assert_eq!(count, 4);
    }
    #[test]
    fn manhattan_goal_is_0() {
        let count = manhattan(&snail_goal(3), &goal_positions(&snail_goal(3)), 3);
        assert_eq!(count, 0);
    }
    #[test]
    fn manhattan_skips_empty_cell() {
        let count = manhattan(
            &[1, 0, 3, 8, 2, 4, 7, 6, 5],
            &goal_positions(&snail_goal(3)),
            3,
        );
        assert_eq!(count, 1);
    }
    #[test]
    fn manhattan_4x4_far_corners_is_12() {
        let mut board = snail_goal(4);
        board.swap(0, 15);
        let count = manhattan(&board, &goal_positions(&snail_goal(4)), 4);
        assert_eq!(count, 12);
    }
    #[test]
    fn linear_conflict_goal_is_0() {
        let count = linear_conflict(&snail_goal(3), &goal_positions(&snail_goal(3)), 3);
        assert_eq!(count, 0);
    }
    #[test]
    fn linear_conflict_full_example_is_12() {
        let count = linear_conflict(
            &[2, 1, 3, 8, 0, 4, 5, 6, 7],
            &goal_positions(&snail_goal(3)),
            3,
        );
        assert_eq!(count, 12);
    }
    #[test]
    fn linear_conflict_column_swap_is_4() {
        let count = linear_conflict(
            &[8, 2, 3, 1, 0, 4, 7, 6, 5],
            &goal_positions(&snail_goal(3)),
            3,
        );
        assert_eq!(count, 4);
    }
}
