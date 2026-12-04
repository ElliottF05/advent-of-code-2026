use aoc_utils::{Day, SliceHelpers};
use itertools::Itertools;

pub struct Day4;

impl Day for Day4 {
    fn solve_part1(&self, input: &[u8]) -> String {
        input
            .lines()
            .map(|barcode| {
                (1..=barcode.len())
                    .find(|&period| {
                        (0..period).all(|i| {
                            barcode[i..].iter().step_by(period).filter(|c| **c != b'?').all_equal()
                        })
                    })
                    .unwrap()
            })
            .sum::<usize>()
            .to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        let barcode = input.iter().filter(|c| !c.is_ascii_whitespace()).collect_vec();
        (1..=barcode.len())
            .find(|&period| {
                (0..period).all(|i| {
                    barcode[i..].iter().step_by(period).filter(|c| ***c != b'?').all_equal()
                })
            })
            .unwrap()
            .to_string()
    }
}
