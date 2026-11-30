const DIRECTIONS: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

pub fn snail_goal(size: usize) -> Vec<u16> {
    let mut board: Vec<u16> = vec![0; size * size];
    let mut row: usize = 0;
    let mut col: usize = 0;
    let mut dir: usize = 0;
    let n = size as i32;

    for value in 1..(size * size) {
        board[row * size + col] = value as u16;
        let (dr, dc) = DIRECTIONS[dir];
        let mut next = (row as i32 + dr, col as i32 + dc);
        let outside = next.0 < 0 || next.0 >= n || next.1 < 0 || next.1 >= n;
        if outside || board[next.0 as usize * size + next.1 as usize] != 0 {
            dir = (dir + 1) % 4;
            let (dr, dc) = DIRECTIONS[dir];
            next = (row as i32 + dr, col as i32 + dc);
        }
        row = next.0 as usize;
        col = next.1 as usize;
    }
    board
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goal(size: usize, expected: Vec<u16>) {
        assert_eq!(snail_goal(size), expected);
    }

    #[test]
    fn goal_2x2() {
        goal(2, vec![1, 2, 0, 3]);
    }

    #[test]
    fn goal_3x3() {
        goal(3, vec![1, 2, 3, 8, 0, 4, 7, 6, 5]);
    }

    #[test]
    fn goal_4x4() {
        goal(
            4,
            vec![1, 2, 3, 4, 12, 13, 14, 5, 11, 0, 15, 6, 10, 9, 8, 7],
        );
    }

    #[test]
    fn goal_5x5() {
        goal(
            5,
            vec![
                1, 2, 3, 4, 5, 16, 17, 18, 19, 6, 15, 24, 0, 20, 7, 14, 23, 22, 21, 8, 13, 12, 11,
                10, 9,
            ],
        );
    }
}
