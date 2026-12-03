use itertools::Itertools;

use aoc_utils::Day;

pub struct Day2;

impl Day for Day2 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let mut cycle = b"oygbvr".iter().cycle();
        input
            .trim_ascii()
            .iter()
            .map(|c| cycle.position(|x| x == c).unwrap() + 1)
            .sum::<usize>()
            .to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        let input = input.trim_ascii();
        let mut counts = input.iter().counts();
        let mut cycle = b"rvbgyo".iter().cycle();
        input
            .iter()
            .map(|_| {
                let (i, c) = cycle.find_position(|c| *counts.get(c).unwrap_or(&0) > 0).unwrap();
                cycle.nth(4);
                *counts.get_mut(c).unwrap() -= 1;
                6 - i
            })
            .sum::<usize>()
            .to_string()
    }
}
