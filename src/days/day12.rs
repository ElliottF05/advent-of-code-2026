use std::collections::HashMap;

use aoc_utils::{Day, Grid, SliceHelpers};
use itertools::Itertools;

struct Room {
    recursive: Grid<u8>,
    mundane: Grid<u8>,
}

pub struct Day12;

impl Day for Day12 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let rooms: HashMap<_, _> = input
            .lines()
            .collect_vec()
            .split(|line| line.is_empty())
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
        let _ = input;
        "unimplemented".to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        // write your code for part 2 here!
        let _ = input;
        "unimplemented".to_string()
    }
}
