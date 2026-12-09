#![allow(clippy::just_underscores_and_digits)]

use std::collections::HashSet;

use aoc_utils::{Day, Grid, SliceHelpers, grid::Pos};
use itertools::Itertools;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trace {
    Vertical,
    Horizontal,
    F,
    _7,
    L,
    J,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cell {
    Obstruction,
    Damaged,
    Trace(Trace),
}

impl Trace {
    const ALL: [Trace; 6] = [Self::Vertical, Self::Horizontal, Self::F, Self::_7, Self::L, Self::J];

    fn dirs(self) -> [Pos; 2] {
        match self {
            Self::Vertical => [Pos::UP, Pos::DOWN],
            Self::Horizontal => [Pos::LEFT, Pos::RIGHT],
            Self::F => [Pos::DOWN, Pos::RIGHT],
            Self::_7 => [Pos::LEFT, Pos::DOWN],
            Self::L => [Pos::UP, Pos::RIGHT],
            Self::J => [Pos::LEFT, Pos::UP],
        }
    }

    fn anti_dirs(self) -> [Pos; 2] {
        let dirs = self.dirs();
        Pos::DIRS.into_iter().filter(|dir| !dirs.contains(dir)).collect_array().unwrap()
    }

    fn base_print_time(self) -> u64 {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::F => 5,
            Self::_7 => 7,
            Self::L => 11,
            Self::J => 13,
        }
    }
}

fn parse_input(input: &[u8]) -> Grid<Cell> {
    Grid::from_rows(input.lines().map(|line| {
        line.iter()
            .map(|&c| match c {
                b'.' => Cell::Damaged,
                b'#' => Cell::Obstruction,
                b'|' => Cell::Trace(Trace::Vertical),
                b'-' => Cell::Trace(Trace::Horizontal),
                b'F' => Cell::Trace(Trace::F),
                b'7' => Cell::Trace(Trace::_7),
                b'L' => Cell::Trace(Trace::L),
                b'J' => Cell::Trace(Trace::J),
                _ => unreachable!(),
            })
            .collect_vec()
    }))
    .unwrap()
}

fn find_candidate_traces(pos: Pos, grid: &Grid<Cell>) -> Vec<Trace> {
    match grid[pos] {
        Cell::Damaged => Trace::ALL
            .iter()
            .filter(|trace| {
                let dirs_match = trace.dirs().iter().all(|&dir| match grid.get(pos + dir) {
                    Some(Cell::Damaged) => true,
                    Some(Cell::Trace(trace)) => trace.dirs().contains(&-dir),
                    _ => false,
                });
                let anti_dirs_match =
                    trace.anti_dirs().iter().all(|&anti_dir| match grid.get(pos + anti_dir) {
                        Some(Cell::Trace(trace)) => trace.anti_dirs().contains(&-anti_dir),
                        _ => true,
                    });
                dirs_match && anti_dirs_match
            })
            .copied()
            .collect(),
        _ => vec![],
    }
}

pub struct Day9;

impl Day for Day9 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let mut grid = parse_input(input);
        let mut fixed = false;
        while !fixed {
            fixed = true;
            for pos in grid.positions() {
                if let Cell::Damaged = &grid[pos] {
                    for trace in Trace::ALL {
                        if trace.dirs().iter().all(|&dir| matches!(grid.get(pos + dir), Some(Cell::Trace(other_trace)) if other_trace.dirs().contains(&-dir))) || trace.anti_dirs().iter().all(|&dir| match grid.get(pos + dir) {
                            None | Some(Cell::Obstruction) => true,
                            Some(Cell::Trace(other_trace)) => !other_trace.dirs().contains(&-dir),
                            _ => false
                        }) {
                            grid[pos] = Cell::Trace(trace);
                            fixed = false;
                            break;
                        }
                    }
                }
            }
        }
        grid.iter_with_pos()
            .map(|(pos, cell)| match cell {
                Cell::Trace(trace) => {
                    (1 + pos.row as u64 + 1000 * pos.col as u64) * trace.base_print_time()
                },
                _ => 0,
            })
            .sum::<u64>()
            .to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        let mut grid = parse_input(input);
        let mut candidates = Grid::filled(grid.num_rows(), grid.num_cols(), vec![]);
        let mut buckets = vec![HashSet::new(); Trace::ALL.len() + 1];
        for pos in grid.positions() {
            let traces = find_candidate_traces(pos, &grid);
            buckets[traces.len()].insert(pos);
            candidates[pos] = traces;
        }
        fn backtrack(
            grid: &mut Grid<Cell>,
            candidates: &mut Grid<Vec<Trace>>,
            buckets: &mut Vec<HashSet<Pos>>,
            remaining: usize,
        ) -> bool {
            let best_candidate = buckets[1..].iter().find_map(|b| b.iter().next().cloned());
            if let Some(pos) = best_candidate {
                let traces = candidates[pos].clone();
                traces.clone().iter().any(|trace| {
                    grid[pos] = Cell::Trace(*trace);
                    buckets[candidates[pos].len()].remove(&pos);
                    candidates[pos].clear();
                    buckets[candidates[pos].len()].insert(pos);
                    for neighbor_pos in grid.neighbor_positions(pos) {
                        buckets[candidates[neighbor_pos].len()].remove(&neighbor_pos);
                        candidates[neighbor_pos] = find_candidate_traces(neighbor_pos, grid);
                        buckets[candidates[neighbor_pos].len()].insert(neighbor_pos);
                    }
                    if backtrack(grid, candidates, buckets, remaining - 1) {
                        true
                    } else {
                        grid[pos] = Cell::Damaged;
                        buckets[candidates[pos].len()].remove(&pos);
                        candidates[pos] = find_candidate_traces(pos, grid);
                        buckets[candidates[pos].len()].insert(pos);
                        for neighbor_pos in grid.neighbor_positions(pos) {
                            buckets[candidates[neighbor_pos].len()].remove(&neighbor_pos);
                            candidates[neighbor_pos] = find_candidate_traces(neighbor_pos, grid);
                            buckets[candidates[neighbor_pos].len()].insert(neighbor_pos);
                        }
                        false
                    }
                })
            } else if remaining != 0 {
                false
            } else {
                let mut visited = 1;
                let mut prev: Pos = (0, 0).into();
                let mut curr = (0, 1).into();
                while curr != (0, 0).into() {
                    visited += 1;
                    if let Cell::Trace(trace) = grid[curr] {
                        let dir = trace.dirs().into_iter().find(|&dir| dir != prev - curr).unwrap();
                        (prev, curr) = (curr, curr + dir);
                    } else {
                        unreachable!()
                    }
                }
                visited == grid.iter().filter(|&&cell| cell != Cell::Obstruction).count()
            }
        }
        let remaining = grid.iter().filter(|&&cell| cell == Cell::Damaged).count();
        assert!(backtrack(&mut grid, &mut candidates, &mut buckets, remaining));
        grid.iter_with_pos()
            .map(|(pos, cell)| match cell {
                Cell::Trace(trace) => {
                    (1 + pos.row as u64 + 1000 * pos.col as u64) * trace.base_print_time()
                },
                _ => 0,
            })
            .sum::<u64>()
            .to_string()
    }
}
