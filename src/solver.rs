use crate::heuristics::goal_positions;
use crate::neighbours::neighbours;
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

pub struct Solution {
    pub path: Vec<Vec<u16>>,
    pub selected: usize,
    pub max_in_memory: usize,
}

pub fn solve(
    puzzle: &Puzzle,
    goal: &[u16],
    heuristic: fn(&[u16], &[usize], usize) -> u32,
) -> Solution {
    let mut nodes: Vec<Node> = Vec::new();
    let mut open = BinaryHeap::new();
    let mut closed: HashSet<Vec<u16>> = HashSet::new();
    let mut selected = 0;
    let goal_pos: Vec<usize> = goal_positions(goal);
    let h = heuristic(&puzzle.tiles, &goal_pos, puzzle.size);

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
        selected += 1;
        if nodes[i].tiles == goal {
            let mut path: Vec<Vec<u16>> = Vec::new();
            let mut current = Some(i);
            while let Some(index) = current {
                path.push(nodes[index].tiles.clone());
                current = nodes[index].parent;
            }
            path.reverse();
            return Solution {
                path,
                selected,
                max_in_memory: nodes.len(),
            };
        }
        closed.insert(nodes[i].tiles.clone());
        let next_boards = neighbours(&nodes[i].tiles, puzzle.size);
        let g = nodes[i].g + 1;
        for board in next_boards {
            if closed.contains(&board) {
                continue;
            }
            let h = heuristic(&board, &goal_pos, puzzle.size);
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
    Solution {
        path: Vec::new(),
        selected,
        max_in_memory: nodes.len(),
    }
}
