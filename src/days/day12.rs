use std::{cmp::Reverse, collections::BinaryHeap};

use aoc_utils::{Day, Grid, SliceHelpers, grid::Pos};
use itertools::Itertools;

const EXPANSIONS: usize = 8;

#[derive(Clone)]
struct Room {
    recursive: Grid<u8>,
    mundane: Grid<u8>,
}

pub struct Day12;

impl Day for Day12 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let mut rooms = vec![None; 256];
        input
            .lines()
            .collect_vec()
            .split(|line| line.is_empty())
            .filter(|part| !part.is_empty())
            .collect_vec()
            .chunks(3)
            .for_each(|chunk| match *chunk {
                [key, recursive, mundane] => {
                    let key = key[0][6];
                    let recursive = Grid::from_rows(recursive).unwrap();
                    let mundane = Grid::from_rows(mundane).unwrap();
                    rooms[key as usize] = Some(Room { recursive, mundane });
                },
                _ => unreachable!(),
            });

        let mut dp = vec![vec![vec![vec![None; 4]; 4]; 256]; EXPANSIONS + 3];
        for (i, j) in [0, 1, 2, 3].pairs().flat_map(|(&i, &j)| [(i, j), (j, i)]) {
            dp[EXPANSIONS + 2][b'.' as usize][i][j] = Some(1);
            dp[EXPANSIONS + 2][b'#' as usize][i][j] = Some(i64::MAX);
        }

        fn find_edge_len(
            depth: usize,
            grid_key: usize,
            enter_idx: usize,
            exit_idx: usize,
            dp: &mut Vec<Vec<Vec<Vec<Option<i64>>>>>, // depth, grid key, enter dir, exit dir
            rooms: &Vec<Option<Room>>,
        ) -> i64 {
            if let Some(len) = dp[depth][grid_key][enter_idx][exit_idx] {
                return len;
            }
            let room = rooms[grid_key].as_ref().unwrap();
            let grid = if depth == EXPANSIONS + 1 { &room.mundane } else { &room.recursive };
            let side_len = grid.num_rows() as i32;
            let center = Pos::new(side_len - 1, side_len - 1);
            let enter_dir = Pos::DIRS[enter_idx];
            let exit_dir = Pos::DIRS[exit_idx];
            let start = center + side_len * enter_dir;
            let goal = center + side_len * exit_dir;
            // 0,0   0,1
            // 1,0   1,1

            // 0,0   0,2
            // 2,0   2,2

            let mut seen =
                Grid::filled(2 * side_len as usize + 1, 2 * side_len as usize + 1, false);
            seen[start + (1, 1).into()] = true;
            let mut stack = vec![(0, start)];
            while let Some((d, pos)) = stack.pop() {
                if pos == goal {
                    dp[depth][grid_key][enter_idx][exit_idx] = Some(d);
                    return d;
                }
                for (i, &cell_dir) in Pos::DIRS.iter().enumerate() {
                    let cell_dir = -cell_dir;
                    let cell_pos = pos + cell_dir;
                    if cell_pos.row % 2 != 0
                        || cell_pos.col % 2 != 0
                        || cell_pos.row.min(cell_pos.col) < 0
                        || cell_pos.row.max(cell_pos.col) >= 2 * side_len
                    {
                        continue;
                    }
                    for (j, &dir) in Pos::DIRS.iter().enumerate() {
                        if dir == -cell_dir {
                            continue;
                        }
                        let nxt = cell_pos + dir;
                        if seen[nxt + (1, 1).into()] {
                            continue;
                        }
                        let grid_key = grid[cell_pos / 2] as usize;
                        let edge_len = find_edge_len(depth + 1, grid_key, i, j, dp, rooms);
                        if edge_len == i64::MAX {
                            continue;
                        }
                        seen[nxt + (1, 1).into()] = true;
                        stack.push((d + edge_len, nxt));
                    }
                }
            }
            let d = i64::MAX;
            dp[depth][grid_key][enter_idx][exit_idx] = Some(d);
            d
        }

        let grid_key = b'T' as usize;
        let enter_idx = Pos::DIRS.iter().position(|&d| d == Pos::LEFT).unwrap();
        let exit_idx = Pos::DIRS.iter().position(|&d| d == Pos::RIGHT).unwrap();
        let res = find_edge_len(0, grid_key, enter_idx, exit_idx, &mut dp, &rooms) - 1;
        res.to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        // write your code for part 2 here!
        let _ = input;
        "unimplemented".to_string()
    }
}
