use std::collections::VecDeque;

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
        fn super_grid_to_graphs(super_grid: &Grid<u8>) -> Vec<Vec<[Option<usize>; 4]>> {
            let num_graphs = super_grid.iter().filter(|&&c| c == b'@').count();
            let vertices_per_graph = super_grid.iter().filter(|&&c| c != b'#').count() / num_graphs;
            let cols_per_grid = super_grid.num_cols() / num_graphs;
            let mut pos_to_vertex =
                Grid::filled(super_grid.num_rows(), super_grid.num_cols(), None);
            let mut counts = vec![0; num_graphs];
            let mut graphs = vec![vec![[None; 4]; vertices_per_graph]; num_graphs];
            for (pos, &c) in super_grid.iter_with_pos() {
                if c == b'#' {
                    continue;
                }
                let graph_idx = (pos.col as usize - 1) / cols_per_grid;
                let u = counts[graph_idx];
                pos_to_vertex[pos] = Some(counts[graph_idx]);
                for (i, &dir) in Pos::DIRS.iter().enumerate() {
                    if super_grid[pos + dir] != b'#'
                        && let Some(v) = pos_to_vertex[pos + dir]
                    {
                        graphs[graph_idx][u][i] = Some(v);
                        graphs[graph_idx][v][Pos::DIRS.iter().position(|&d| d == -dir).unwrap()] =
                            Some(u);
                    }
                }
                counts[graph_idx] += 1;
            }
            graphs
        }
        fn compute_local_dist(adj: &[[Option<usize>; 4]]) -> Vec<usize> {
            let mut dist = vec![usize::MAX; adj.len()];
            let mut queue = VecDeque::from([adj.len() - 1]);
            let mut seen = vec![false; adj.len()];
            seen[adj.len() - 1] = true;
            let mut step = 0;
            while !queue.is_empty() {
                for _ in 0..queue.len() {
                    let u = queue.pop_front().unwrap();
                    dist[u] = step;
                    for v in adj[u] {
                        if let Some(v) = v && !seen[v] {
                            seen[v] = true;
                            queue.push_back(v);
                        }
                    }
                }
                step += 1;
            }
            dist
        }
        fn a_star(graphs: &Vec<Vec<[Option<usize>; 4]>>) -> usize {
            let shift = 64 / graphs.len();
            let vertices_to_bytes = |vertices: &mut dyn Iterator<Item = usize>| {
                vertices.enumerate().fold(0, |bytes, (graph_idx, vertex)| {
                    bytes | (vertex << (graph_idx * shift)) as u64
                })
            };
            let bytes_to_vertices = |bytes| {
                (0..graphs.len()).map(move |graph_idx| {
                    (bytes as usize >> (graph_idx * shift)) & ((1 << shift) - 1)
                })
            };
            let start = 0;
            let goal =
                vertices_to_bytes(&mut std::iter::repeat_n(graphs[0].len() - 1, graphs.len()));
            let local_dists = graphs.iter().map(|adj| compute_local_dist(adj)).collect_vec();
            let h = |bytes: u64| {
                bytes_to_vertices(bytes)
                    .enumerate()
                    .map(|(subgrid, v)| local_dists[subgrid][v])
                    .max()
                    .unwrap()
            };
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
                    // dbg!(start.elapsed(), f.len());
                    return g[&curr];
                }
                if f[&curr] < f_curr {
                    continue;
                }
                for dir in 0..4 {
                    let next = vertices_to_bytes(
                        &mut bytes_to_vertices(curr)
                            .zip(graphs)
                            .map(|(u, adj)| if let Some(v) = adj[u][dir] { v } else { u }),
                    );
                    let tentative_g_next = g[&curr] + 1;
                    let g_next = g.entry(next).or_insert(usize::MAX);
                    if tentative_g_next < *g_next {
                        *g_next = tentative_g_next;
                        let f_next = tentative_g_next + h(next);
                        f.insert(next, f_next);
                        heap[f_next].push(next);
                    }
                }
            }
        }
        input
            .lines()
            .collect_vec()
            .split(|line| line.is_empty())
            .map(|rows| Grid::from_rows(rows).unwrap())
            .map(|super_grid| super_grid_to_graphs(&super_grid))
            .map(|graphs| a_star(&graphs))
            .product::<usize>()
            .to_string()
    }
}
