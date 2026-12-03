use crate::puzzle::Puzzle;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashSet;

struct Node {
    tiles: Vec<u16>,
    g: u32,
    f: u32,
    parent: Option<usize>,
}

// TODO: replace with neighbours::neighbours from #6
fn neighbours(tiles: &[u16], size: usize) -> Vec<Vec<u16>> {
    let mut result: Vec<Vec<u16>> = Vec::new();
    let mut empty = 0;
    let directions: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let n = size as i32;
    for i in 0..tiles.len() {
        if tiles[i] == 0 {
            empty = i;
            break;
        }
    }
    let (row, col) = (empty / size, empty % size);
    for (dr, dc) in directions {
        let next = (row as i32 + dr, col as i32 + dc);
        if next.0 < 0 || next.0 >= n || next.1 < 0 || next.1 >= n {
            continue;
        }
        let mut new_tiles: Vec<u16> = tiles.to_vec();
        new_tiles.swap(empty, (next.0 * n + next.1) as usize);
        result.push(new_tiles);
    }
    result
}

pub fn solve(
    puzzle: &Puzzle,
    goal: &[u16],
    heuristic: fn(&[u16], &[u16], usize) -> u32,
) -> Vec<Vec<u16>> {
    let mut nodes: Vec<Node> = Vec::new();
    let mut open = BinaryHeap::new();
    let h = heuristic(&puzzle.tiles, goal, puzzle.size);
    let mut closed: HashSet<Vec<u16>> = HashSet::new();

    nodes.push(Node {
        tiles: puzzle.tiles.clone(),
        g: 0,
        f: 0 + h,
        parent: None,
    });
    open.push(Reverse((nodes[0].f, 0)));

    while let Some(Reverse((_f, i))) = open.pop() {
        if closed.contains(&nodes[i].tiles) {
            continue;
        }
        if nodes[i].tiles == goal {
            let mut path: Vec<Vec<u16>> = Vec::new();
            let mut current = Some(i);
            while let Some(index) = current {
                path.push(nodes[index].tiles.clone());
                current = nodes[index].parent;
            }
            path.reverse();
            return path;
        }
        closed.insert(nodes[i].tiles.clone());
        let next_boards = neighbours(&nodes[i].tiles, puzzle.size);
        let g = nodes[i].g + 1;
        for board in next_boards {
            if closed.contains(&board) {
                continue;
            }
            let h = heuristic(&board, goal, puzzle.size);
            let f = g + h;
            let index = nodes.len();
            nodes.push(Node {
                tiles: board,
                g,
                f,
                parent: Some(i),
            });
            open.push(Reverse((f, index)));
        }
    }
    Vec::new()
}
