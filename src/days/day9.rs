#![allow(clippy::just_underscores_and_digits)]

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

    fn from_dirs(dirs: &[Pos]) -> Option<Self> {
        if dirs.len() != 2 {
            return None;
        }
        Some(*Self::ALL.iter().find(|trace| trace.dirs().iter().all(|d| dirs.contains(d))).unwrap())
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

trait RemoveByValue<T> {
    fn remove_val(&mut self, val: &T) -> Option<T>;
}

impl<T: Eq> RemoveByValue<T> for Vec<T> {
    fn remove_val(&mut self, val: &T) -> Option<T> {
        Some(self.swap_remove(self.iter().position(|x| x == val)?))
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

    // TODO: get rid of CLONE
    fn solve_part2(&self, input: &[u8]) -> String {
        let input_grid = Grid::from_rows(input.lines()).unwrap();
        let mut candidates =
            Grid::filled(input_grid.num_rows(), input_grid.num_cols(), Pos::DIRS.to_vec());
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
                candidates[pos].remove_val(&dir);
                if let Some(neighbor) = candidates.get_mut(pos + dir) {
                    neighbor.remove_val(&-dir);
                }
            }
            for dir in Pos::DIRS {
                if !candidates.in_bounds(pos + dir) {
                    candidates[pos].remove_val(&dir);
                }
            }
        }
        for pos in candidates.positions() {
            candidates[pos] = candidates[pos].iter().map(|&dir| pos + dir).collect();
        }
        let total = candidates.iter().filter(|nxts| !nxts.is_empty()).count();
        let mut selected = Grid::filled(candidates.num_rows(), candidates.num_cols(),  Vec::with_capacity(4));
        let mut pos_to_group = Grid::filled(candidates.num_rows(), candidates.num_cols(), 0);
        let mut group_to_pos = vec![Vec::with_capacity(1 << 20); pos_to_group.num_rows() * pos_to_group.num_cols()];
        for (i, pos) in pos_to_group.positions().enumerate() {
            pos_to_group[pos] = i;
            group_to_pos[i].push(pos);
        }
        let mut nxts = Vec::with_capacity(1 << 20);
        let mut others = Vec::with_capacity(1 << 20);
        let mut fixed = false;
        while !fixed {
            fixed = true;
            for pos in candidates.positions() {
                nxts.clone_from(&candidates[pos]);
                for &nxt in &nxts {
                    if pos_to_group[pos] == pos_to_group[nxt]
                        && group_to_pos[pos_to_group[pos]].len() != total
                    {
                        fixed = false;
                        candidates[pos].remove_val(&nxt);
                        candidates[nxt].remove_val(&pos);
                    }
                }
                if selected[pos].len() != 2 && selected[pos].len() + candidates[pos].len() == 2 {
                    nxts.clone_from(&candidates[pos]);
                    for &nxt in &nxts {
                        fixed = false;
                        selected[pos].push(nxt);
                        selected[nxt].push(pos);
                        candidates[pos].remove_val(&nxt);
                        candidates[nxt].remove_val(&pos);

                        let curr_group = pos_to_group[pos];
                        let other_group = pos_to_group[nxt];
                        if curr_group != other_group {
                            let [currs, others] =
                                group_to_pos.get_disjoint_mut([curr_group, other_group]).unwrap();
                            for &other in others.iter() {
                                pos_to_group[other] = curr_group;
                            }
                            currs.extend_from_slice(others);
                            others.clear();
                        }

                        if selected[pos].len() == 2 {
                            others.clone_from(&candidates[pos]);
                            for &other in &others {
                                candidates[other].remove_val(&pos);
                            }
                            candidates[pos].clear();
                        }
                        if selected[nxt].len() == 2 {
                            others.clone_from(&candidates[nxt]);
                            for &other in &others {
                                candidates[other].remove_val(&nxt);
                            }
                            candidates[nxt].clear();
                        }
                    }
                }
            }
        }
        // println!("{:?}", group_size);
        // assert!(group_size.values().contains(&total));
        // dbg!(&selected[(1, 1)], &candidates[(1, 1)]);
        // dbg!(&selected[(1, 2)], &candidates[(1, 2)]);
        // dbg!(pos_to_group[(1, 1)], pos_to_group[(1, 2)]);
        let mut final_grid = Grid::filled(selected.num_rows(), selected.num_cols(), None);
        for p in final_grid.positions() {
            final_grid[p] =
                Trace::from_dirs(&selected[p].iter().map(|&other| other - p).collect_vec());
        }
        // for row in final_grid.rows() {
        //     println!("{:?}", row);
        // }

        final_grid
            .iter_with_pos()
            .map(|(pos, cell)| match cell {
                Some(trace) => {
                    (1 + pos.row as u64 + 1000 * pos.col as u64) * trace.base_print_time()
                },
                None => 0,
            })
            .sum::<u64>()
            .to_string()
    }
}
