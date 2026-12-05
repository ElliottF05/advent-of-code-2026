use aoc_utils::Day;
use itertools::Itertools;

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
        // use a for loop instead of an iter chain here, since we are just repeating
        // the same process for a number of steps
        let input = input.trim_ascii();
        let mut counts = input.iter().counts();
        let mut cycle = b"rvbgyo".iter().cycle();
        let mut res = 0;
        for _ in 0..input.len() {
            let (i, c) =
                cycle.find_position(|c| counts.get(c).is_some_and(|cnt| *cnt > 0)).unwrap();
            cycle.nth(4);
            *counts.get_mut(c).unwrap() -= 1;
            res += 6 - i;
        }
        res.to_string()
    }
}
