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
}
