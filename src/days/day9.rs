#![allow(clippy::just_underscores_and_digits)]

use std::collections::{HashMap, HashSet};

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
        // TODO: IDEA: only add the creates-a-smaller-cycle check
        let input_grid = Grid::from_rows(input.lines()).unwrap();
        let mut candidates =
            Grid::filled(input_grid.num_rows(), input_grid.num_cols(), HashSet::from(Pos::DIRS));
        for (pos, &c) in input_grid.iter_with_pos() {
            let prohibited_dirs = match c {
                b'.' => &[],
                b'#' => Pos::DIRS.as_slice(),
                b'|' => &[Pos::LEFT, Pos::RIGHT],
                b'-' => &[Pos::UP, Pos::DOWN],
                b'F' => &[Pos::LEFT, Pos::UP],
                b'7' => &[Pos::UP, Pos::RIGHT],
                b'L' => &[Pos::LEFT, Pos::DOWN],
                b'J' => &[Pos::DOWN, Pos::RIGHT],
                _ => unreachable!(),
            };
            for &dir in prohibited_dirs {
                candidates[pos].remove(&dir);
                if let Some(neighbor) = candidates.get_mut(pos + dir) {
                    neighbor.remove(&-dir);
                }
            }
            for dir in Pos::DIRS {
                if !candidates.in_bounds(pos + dir) {
                    candidates[pos].remove(&dir);
                }
            }
        }
        for pos in candidates.positions() {
            candidates[pos] = candidates[pos].iter().map(|&dir| pos + dir).collect();
        }
        let total = candidates.iter().filter(|nxts| !nxts.is_empty()).count();
        let mut selected =
            Grid::filled(candidates.num_rows(), candidates.num_cols(), HashSet::new());
        let mut pos_to_group = Grid::filled(candidates.num_rows(), candidates.num_cols(), 0);
        let mut group_to_pos = HashMap::new();
        let mut group_size = HashMap::new();
        for (i, pos) in pos_to_group.positions().enumerate() {
            pos_to_group[pos] = i;
            group_to_pos.insert(i, vec![pos]);
            group_size.insert(i, 1);
        }
        let mut fixed = false;
        while !fixed {
            fixed = true;
            for pos in candidates.positions() {
                if selected[pos].len() != 2 && selected[pos].len() + candidates[pos].len() == 2 {
                    for nxt in candidates[pos].clone() {
                        dbg!(pos, nxt);
                        fixed = false;
                        selected[pos].insert(nxt);
                        selected[nxt].insert(pos);
                        candidates[pos].remove(&nxt);
                        candidates[nxt].remove(&pos);

                        let curr_group = pos_to_group[pos];
                        let other_group = pos_to_group[nxt];
                        let others = group_to_pos[&other_group].clone();
                        for other in others {
                            pos_to_group[other] = curr_group;
                        }
                        group_to_pos.get_mut(&other_group).unwrap().clear();
                        *group_size.get_mut(&curr_group).unwrap() += group_size[&other_group];
                        *group_size.get_mut(&other_group).unwrap() = 0;

                        if selected[pos].len() == 2 {
                            for other in candidates[pos].clone() {
                                candidates[other].remove(&pos);
                            }
                            candidates[pos].clear();
                        }
                        if selected[nxt].len() == 2 {
                            for other in candidates[nxt].clone() {
                                candidates[other].remove(&nxt);
                            }
                            candidates[nxt].clear();
                        }
                    }
                } else {
                    for nxt in candidates[pos].clone() {
                        let curr_group = pos_to_group[pos];
                        let nxt_group = pos_to_group[nxt];
                        if curr_group == nxt_group && group_size[&curr_group] + group_size[&nxt_group] < total {
                            fixed = false;
                            candidates[pos].remove(&nxt);
                            candidates[nxt].remove(&pos);
                        }
                    }
                }
            }
        }
        assert!(group_size.values().contains(&total));
        "unimplemented".to_string()
    }
}
