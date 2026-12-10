use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use aoc_utils::{Day, Grid, SliceHelpers, grid::Pos};
use itertools::Itertools;

pub struct Day10;

impl Day for Day10 {
    fn solve_part1(&self, input: &[u8]) -> String {
        const VISITED: u8 = b'X';
        fn bfs(grid: &mut Grid<u8>, start: Pos) -> usize {
            let mut queue = VecDeque::from([start]);
            let mut steps = 0;
            loop {
                for _ in 0..queue.len() {
                    let curr = queue.pop_front().unwrap();
                    if grid[curr] == b'S' {
                        return steps;
                    }
                    if grid[curr] == VISITED || grid[curr] == b'#' {
                        continue;
                    }
                    grid[curr] = VISITED;
                    for dir in Pos::DIRS {
                        queue.push_back(curr + dir);
                    }
                }
                steps += 1;
            }
        }
        input
            .lines()
            .collect_vec()
            .split(|line| line.is_empty())
            .map(|rows| {
                let mut grid = Grid::from_rows(rows).unwrap();
                grid.positions()
                    .filter(|&pos| grid[pos] == b'@')
                    .collect_vec()
                    .iter()
                    .map(|&start| bfs(&mut grid, start))
                    .sum::<usize>()
            })
            .product::<usize>()
            .to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        fn a_star(grid: &Grid<u8>) -> usize {
            let start = grid.positions().filter(|&pos| grid[pos] == b'@').collect_vec();
            let goal = grid.positions().filter(|&pos| grid[pos] == b'S').collect_vec();
            let local_dist = compute_local_dist(grid);
            let h = |curr: &Vec<Pos>| curr.iter().map(|&p| local_dist[p]).max().unwrap();
            let mut g = HashMap::from([(start.clone(), 0)]);
            let mut f = HashMap::from([(start.clone(), h(&start))]);
            let mut heap = BinaryHeap::from([(Reverse(f[&start]), start)]);
            loop {
                let (f_curr, curr) = heap.pop().unwrap();
                if curr == goal {
                    return g[&curr];
                }
                if f[&curr] < f_curr.0 {
                    continue;
                }
                for dir in Pos::DIRS {
                    let next = curr
                        .iter()
                        .map(|&pos| if grid[pos + dir] != b'#' { pos + dir } else { pos })
                        .collect_vec();
                    let tentative_g_next = g[&curr] + 1;
                    if tentative_g_next < *g.get(&next).unwrap_or(&usize::MAX) {
                        g.insert(next.clone(), tentative_g_next);
                        f.insert(next.clone(), tentative_g_next + h(&next));
                        heap.push((Reverse(f[&next]), next));
                    }
                }
            }
        }
        fn compute_local_dist(grid: &Grid<u8>) -> Grid<usize> {
            let mut local_dist = Grid::filled(grid.num_rows(), grid.num_cols(), usize::MAX);
            for start in grid.positions() {
                if grid[start] != b'S' {
                    continue;
                }
                let mut queue = VecDeque::from([start]);
                let mut step = 0;
                while !queue.is_empty() {
                    for _ in 0..queue.len() {
                        let curr = queue.pop_front().unwrap();
                        if grid[curr] == b'#' || local_dist[curr] != usize::MAX {
                            continue;
                        }
                        local_dist[curr] = step;
                        for dir in Pos::DIRS {
                            queue.push_back(curr + dir);
                        }
                    }
                    step += 1;
                }
            }
            local_dist
        }
        input
            .lines()
            .collect_vec()
            .split(|line| line.is_empty())
            .map(|rows| a_star(&Grid::from_rows(rows).unwrap()))
            .product::<usize>()
            .to_string()
    }
}
