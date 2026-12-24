use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use aoc_utils::{Day, Grid, SliceHelpers, grid::Pos};
use itertools::Itertools;

struct Room {
    recursive: Grid<u8>,
    mundane: Grid<u8>,
}

pub struct Day12;

impl Day for Day12 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let rooms = input
            .lines()
            .collect_vec()
            .split(|line| line.is_empty())
            .filter(|part| !part.is_empty())
            .collect_vec()
            .chunks(3)
            .map(|chunk| match *chunk {
                [key, recursive, mundane] => {
                    let key = key[0][6];
                    let recursive = Grid::from_rows(recursive).unwrap();
                    let mundane = Grid::from_rows(mundane).unwrap();
                    (key, Room { recursive, mundane })
                },
                _ => unreachable!(),
            })
            .collect();

        let mut dp= HashMap::from_iter(
            Pos::DIRS
                .pairs()
                .flat_map(|(&a, &b)| [(a, b), (b, a)])
                .flat_map(|(a, b)| [((-1, b'.', a, b), 1), ((-1, b'#', a, b), i64::MAX)]),
        );

        fn find_edge_len(
            edge: (i32, u8, Pos, Pos),
            dp: &mut HashMap<(i32, u8, Pos, Pos), i64>,
            rooms: &HashMap<u8, Room>,
        ) -> i64 {
            if let Some(len) = dp.get(&edge) {
                return *len;
            }
            // dbg!(edge);
            let (depth, grid_key, from_dir, to_dir) = edge;
            let grid =
                if depth == 0 { &rooms[&grid_key].mundane } else { &rooms[&grid_key].recursive };
            let side_len = grid.num_rows() as i32;
            let center = Pos::new(side_len - 1, side_len - 1);
            let start = center + side_len * from_dir;
            let goal = center + side_len * to_dir;
            // 0,0   0,1
            // 1,0   1,1

            // 0,0   0,2
            // 2,0   2,2

            let mut dist = HashMap::from([(start, 0)]);
            let mut heap = BinaryHeap::from([(Reverse(0), start)]);
            while let Some((d, pos)) = heap.pop() {
                let d = d.0;
                if pos == goal {
                    dp.insert(edge, d);
                    return d;
                }
                if d > *dist.get(&pos).unwrap_or(&i64::MAX) {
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
                        let edge_len = find_edge_len((depth - 1, key, -cell_dir, dir), dp, rooms);
                        let nxt_d = d.saturating_add(edge_len);
                        if nxt_d < *dist.get(&nxt).unwrap_or(&i64::MAX) {
                            dist.insert(nxt, nxt_d);
                            heap.push((Reverse(nxt_d), nxt));
                        }
                    }
                }
            }
            let d = i64::MAX;
            dp.insert(edge, d);
            d
        }

        const EXPANSIONS: i32 = 9;
        let res = find_edge_len((EXPANSIONS, b'T', Pos::LEFT, Pos::RIGHT), &mut dp, &rooms) - 1;
        res.to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        // write your code for part 2 here!
        let _ = input;
        "unimplemented".to_string()
    }
}
