use std::collections::HashSet;

use aoc_utils::Day;
use itertools::Itertools;

pub struct Day5;

impl Day for Day5 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let buttons = input
            .trim_ascii()
            .split(|c| *c == b' ')
            .map(|button| {
                let to_digit = |b| (b - b'0') as u32;
                let f: Box<dyn Fn(u32) -> u32> = match button[1] {
                    b'o' => Box::new(|mut x| {
                        let mut y = 0;
                        let mut pow = 1;
                        while x > 0 {
                            y += pow * (x & 0b111);
                            pow *= 10;
                            x >>= 3;
                        }
                        y
                    }),
                    b'b' => Box::new(|x| x / 10),
                    b'*' => Box::new(move |x| x * to_digit(button[2])),
                    b'/' => Box::new(move |x| x / to_digit(button[2])),
                    a if button[2] == b'-' => Box::new(move |mut x| {
                        let a = to_digit(a);
                        let b = to_digit(button[4]);
                        if x == 0 && a == 0 {
                            return b;
                        }
                        let mut y = 0;
                        let mut pow = 1;
                        while x > 0 {
                            let d = x % 10;
                            y += pow * if d == a { b } else { d };
                            pow *= 10;
                            x /= 10;
                        }
                        y
                    }),
                    a => Box::new(move |x| 10 * x + to_digit(a)),
                };
                f
            })
            .collect_vec();
        let mut can_reach = HashSet::from([0]);
        for _ in 0..3 {
            can_reach = can_reach
                .iter()
                .flat_map(|x| buttons.iter().map(|f| f(*x)))
                .chain(can_reach.iter().copied())
                .collect()
        }
        can_reach.iter().sum::<u32>().to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        let buttons = input
            .trim_ascii()
            .split(|c| *c == b' ')
            .map(|button| {
                let to_digit = |b| (b - b'0') as u32;
                let f: Box<dyn Fn(u32) -> u32> = match button[1] {
                    b'o' => Box::new(|mut x| {
                        let mut y = 0;
                        let mut pow = 1;
                        while x > 0 {
                            y += pow * (x & 0b111);
                            pow *= 10;
                            x >>= 3;
                        }
                        y
                    }),
                    b'b' => Box::new(|x| x / 10),
                    b'*' => Box::new(move |x| x * to_digit(button[2])),
                    b'/' => Box::new(move |x| x / to_digit(button[2])),
                    a if button[2] == b'-' => Box::new(move |mut x| {
                        let a = to_digit(a);
                        let b = to_digit(button[4]);
                        if x == 0 && a == 0 {
                            return b;
                        }
                        let mut y = 0;
                        let mut pow = 1;
                        while x > 0 {
                            let d = x % 10;
                            y += pow * if d == a { b } else { d };
                            pow *= 10;
                            x /= 10;
                        }
                        y
                    }),
                    a => Box::new(move |x| 10 * x + to_digit(a)),
                };
                f
            })
            .collect_vec();
        // idea:
        // Use iterators chains (with pure closures) to transform data into a value.
        // Use for loops for side effects and/or mutation.
        let mut stack = vec![0];
        let mut visited = [false; 10_000];
        visited[0] = true;
        while let Some(x) = stack.pop() {
            for f in &buttons {
                let y = f(x);
                if y <= 9999 && !visited[y as usize] {
                    stack.push(y);
                    visited[y as usize] = true;
                }
            }
        }
        visited
            .iter()
            .enumerate()
            .filter(|(_, was_visited)| **was_visited)
            .map(|(x, _)| x)
            .sum::<usize>()
            .to_string()
    }
}
