pub fn misplaced(tiles: &[u16], goal: &[u16], _size: usize) -> u32 {
    let mut count: u32 = 0;
    for i in 0..tiles.len() {
        if tiles[i] == 0 {
            continue;
        }
        if tiles[i] != goal[i] {
            count += 1;
        }
    }
    count
}

pub fn manhattan(tiles: &[u16], goal: &[u16], size: usize) -> u32 {
    let mut total: usize = 0;
    let mut goal_pos: Vec<usize> = vec![0; tiles.len()];

    for g in 0..goal.len() {
        goal_pos[goal[g] as usize] = g;
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal::snail_goal;

    #[test]
    fn misplaced_example_board_is_3() {
        let count = misplaced(&[1, 3, 4, 8, 0, 2, 7, 6, 5], &snail_goal(3), 3);
        assert_eq!(count, 3);
    }
    #[test]
    fn misplaced_goal_is_0() {
        let count = misplaced(&snail_goal(3), &snail_goal(3), 3);
        assert_eq!(count, 0);
    }
    #[test]
    fn manhattan_example_board_is_4() {
        let count = manhattan(&[1, 3, 4, 8, 0, 2, 7, 6, 5], &snail_goal(3), 3);
        assert_eq!(count, 4);
    }
    #[test]
    fn manhattan_goal_is_0() {
        let count = manhattan(&snail_goal(3), &snail_goal(3), 3);
        assert_eq!(count, 0);
    }
    #[test]
    fn manhattan_skips_empty_cell() {
        let count = manhattan(&[1, 0, 3, 8, 2, 4, 7, 6, 5], &snail_goal(3), 3);
        assert_eq!(count, 1);
    }
    #[test]
    fn manhattan_4x4_far_corners_is_12() {
        let mut board = snail_goal(4);
        board.swap(0, 15);
        let count = manhattan(&board, &snail_goal(4), 4);
        assert_eq!(count, 12);
    }
}
