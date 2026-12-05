fn swapped(tiles: &[u16], a: usize, b: usize) -> Vec<u16> {
    let mut board = tiles.to_vec();
    board.swap(a, b);
    board
}

pub fn neighbours(tiles: &[u16], size: usize) -> Vec<Vec<u16>> {
    // The parser guarantees every board has exactly one empty cell.
    let empty = tiles.iter().position(|&t| t == 0).unwrap();
    let (row, col) = (empty / size, empty % size);
    let mut result: Vec<Vec<u16>> = Vec::with_capacity(4);

    if row > 0 {
        result.push(swapped(tiles, empty, empty - size));
    }
    if row + 1 < size {
        result.push(swapped(tiles, empty, empty + size));
    }
    if col > 0 {
        result.push(swapped(tiles, empty, empty - 1));
    }
    if col + 1 < size {
        result.push(swapped(tiles, empty, empty + 1));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_has_2_neighbours() {
        let result = neighbours(&[0, 1, 2, 3, 4, 5, 6, 7, 8], 3);
        assert_eq!(result.len(), 2);
        assert!(result.contains(&vec![3, 1, 2, 0, 4, 5, 6, 7, 8]));
        assert!(result.contains(&vec![1, 0, 2, 3, 4, 5, 6, 7, 8]));
    }

    #[test]
    fn edge_has_3_neighbours() {
        let result = neighbours(&[1, 0, 2, 3, 4, 5, 6, 7, 8], 3);
        assert_eq!(result.len(), 3);
        assert!(result.contains(&vec![1, 4, 2, 3, 0, 5, 6, 7, 8]));
        assert!(result.contains(&vec![0, 1, 2, 3, 4, 5, 6, 7, 8]));
        assert!(result.contains(&vec![1, 2, 0, 3, 4, 5, 6, 7, 8]));
    }

    #[test]
    fn middle_has_4_neighbours() {
        let result = neighbours(&[1, 2, 3, 8, 0, 4, 7, 6, 5], 3);
        assert_eq!(result.len(), 4);
        assert!(result.contains(&vec![1, 0, 3, 8, 2, 4, 7, 6, 5]));
        assert!(result.contains(&vec![1, 2, 3, 8, 6, 4, 7, 0, 5]));
        assert!(result.contains(&vec![1, 2, 3, 0, 8, 4, 7, 6, 5]));
        assert!(result.contains(&vec![1, 2, 3, 8, 4, 0, 7, 6, 5]));
    }

    #[test]
    fn last_cell_does_not_wrap_around() {
        let mut board: Vec<u16> = (1..16).collect();
        board.push(0);
        let result = neighbours(&board, 4);
        assert_eq!(result.len(), 2);
        for next in &result {
            let empty = next.iter().position(|&t| t == 0).unwrap();
            assert!(empty == 11 || empty == 14);
        }
    }

    #[test]
    fn every_neighbour_moves_one_tile_once() {
        let board = [1, 2, 3, 8, 0, 4, 7, 6, 5];
        for next in neighbours(&board, 3) {
            let changed = board.iter().zip(&next).filter(|(a, b)| a != b).count();
            assert_eq!(changed, 2);
        }
    }
}
