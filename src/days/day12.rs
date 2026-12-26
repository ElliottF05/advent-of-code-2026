use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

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
            grid_key: u8,
            enter_dir: Pos,
            exit_dir: Pos,
            dp: &mut Vec<Vec<Vec<Vec<Option<i64>>>>>, // depth, grid key, enter dir, exit dir
            rooms: &Vec<Option<Room>>,
        ) -> i64 {
            let enter_idx = Pos::DIRS.iter().position(|&d| d == enter_dir).unwrap();
            let exit_idx = Pos::DIRS.iter().position(|&d| d == exit_dir).unwrap();
            let grid_key = grid_key as usize;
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

            let mut dist = Grid::filled(2 * side_len as usize + 1, 2 * side_len as usize + 1, i64::MAX);
            dist[start + (1, 1).into()] = 0;
            let mut heap = BinaryHeap::from([(Reverse(0), start)]);
            while let Some((d, pos)) = heap.pop() {
                let d = d.0;
                if pos == goal {
                    dp[depth][grid_key][enter_idx][exit_idx] = Some(d);
                    return d;
                }
                if d > dist[pos + (1, 1).into()] {
                    continue;
                }
                for cell_dir in Pos::DIRS {
                    let cell_pos = pos + cell_dir;
                    if cell_pos.row % 2 != 0
                        || cell_pos.col % 2 != 0
                        || cell_pos.row.min(cell_pos.col) < 0
                        || cell_pos.row.max(cell_pos.col) >= 2 * side_len
                    {
                        continue;
                    }
                    for dir in Pos::DIRS {
                        if dir == -cell_dir {
                            continue;
                        }
                        let nxt = cell_pos + dir;
                        let key = grid[cell_pos / 2];
                        let edge_len = find_edge_len(depth + 1, key, -cell_dir, dir, dp, rooms);
                        let nxt_d = d.saturating_add(edge_len);
                        if nxt_d < dist[nxt + (1, 1).into()] {
                            dist[nxt + (1, 1).into()] = nxt_d;
                            heap.push((Reverse(nxt_d), nxt));
                        }
                    }
                }
            }
            let d = i64::MAX;
            dp[depth][grid_key][enter_idx][exit_idx] = Some(d);
            d
        }

        let res = find_edge_len(0, b'T', Pos::LEFT, Pos::RIGHT, &mut dp, &rooms) - 1;
        res.to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        // write your code for part 2 here!
        let _ = input;
        "unimplemented".to_string()
    }
}
