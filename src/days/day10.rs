use std::{collections::VecDeque};

use aoc_utils::{Day, Grid, SliceHelpers, grid::Pos};
use itertools::Itertools;
use rustc_hash::FxHashMap;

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
            let num_subgrids = grid.iter().filter(|&&c| c == b'@').count();
            let subgrid_side_len = grid.num_cols() / num_subgrids;
            let shift = 64 / num_subgrids as u64;
            let mut pos_to_idx = Grid::filled(grid.num_rows(), grid.num_cols(), u64::MAX);
            let mut idx_to_pos =
                vec![
                    vec![Pos::new(-1, -1); (grid.num_cols() * grid.num_rows()) / num_subgrids];
                    num_subgrids
                ];
            let mut counts = vec![0; num_subgrids];
            for (pos, &c) in grid.iter_with_pos() {
                if c == b'#' {
                    continue;
                }
                let subgrid = pos.col as usize / subgrid_side_len;
                let idx = counts[subgrid];
                pos_to_idx[pos] = idx;
                idx_to_pos[subgrid][idx as usize] = pos;
                counts[subgrid] += 1;
            }
            let positions_to_bytes = |positions: &mut dyn Iterator<Item = Pos>| {
                positions.enumerate().fold(0u64, |acc, (subgrid, pos)| {
                    acc | (pos_to_idx[pos] << (subgrid as u64 * shift))
                })
            };
            let table = &idx_to_pos;
            let bytes_to_positions = |bytes: u64| {
                (0..num_subgrids).map(move |subgrid| {
                    table[subgrid]
                        [((bytes >> (subgrid as u64 * shift)) & ((1 << shift) - 1)) as usize]
                })
            };
            let start = positions_to_bytes(&mut grid.positions().filter(|&pos| grid[pos] == b'@'));
            let goal = positions_to_bytes(&mut grid.positions().filter(|&pos| grid[pos] == b'S'));
            let local_dist = compute_local_dist(grid);
            let h = |bytes: u64| bytes_to_positions(bytes).map(|p| local_dist[p]).max().unwrap();
            let mut g = FxHashMap::from_iter([(start, 0)]);
            let mut f = FxHashMap::from_iter([(start, h(start))]);
            let mut heap = vec![vec![]; 1000];
            heap[0].push(start);
            let mut f_curr = 0;
            let start = std::time::Instant::now();
            loop {
                if heap[f_curr].is_empty() {
                    f_curr += 1;
                    continue;
                }
                let curr = heap[f_curr].pop().unwrap();
                if curr == goal {
                    // dbg!(start.elapsed(), f.len(), heap.capacity());
                    return g[&curr];
                }
                if f[&curr] < f_curr {
                    continue;
                }
                for dir in Pos::DIRS {
                    let next = positions_to_bytes(
                        &mut bytes_to_positions(curr)
                            .map(|pos| if grid[pos + dir] != b'#' { pos + dir } else { pos }),
                    );
                    let tentative_g_next = g[&curr] + 1;
                    if tentative_g_next < *g.get(&next).unwrap_or(&usize::MAX) {
                        g.insert(next, tentative_g_next);
                        f.insert(next, tentative_g_next + h(next));
                        heap[f[&next]].push(next);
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
