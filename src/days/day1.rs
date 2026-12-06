use std::cmp::Reverse;

use itertools::Itertools;

use aoc_utils::{Day, SliceHelpers};

pub struct Day1;

impl Day for Day1 {
    fn solve_part1(&self, input: &[u8]) -> String {
        input
            .trim_ascii()
            .split(|c| *c == b'\n')
            .map(|x| x.parse::<u64>().unwrap())
            .counts()
            .into_iter()
            .sorted_by_key(|(_k, v)| Reverse(*v))
            .take(3)
            .map(|(k, _v)| k)
            .product::<u64>()
            .to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        input
            .trim_ascii()
            .split(|c| *c == b'\n')
            .map(|x| x.parse::<u64>().unwrap())
            .counts()
            .into_iter()
            .sorted_by_key(|(_k, v)| *v)
            .take(3)
            .map(|(k, _v)| k)
            .product::<u64>()
            .to_string()
    }
}
