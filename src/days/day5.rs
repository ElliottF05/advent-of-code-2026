use std::collections::HashSet;

use aoc_utils::Day;

enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn parse(bytes: &[u8]) -> Button {
        let digit = |b| (b - b'0') as u32;
        match &bytes[1..bytes.len() - 1] {
            [a] => Button::Append(digit(a)),
            [b'*', a] => Button::Multiply(digit(a)),
            [b'/', a] => Button::Divide(digit(a)),
            [a, b'-', b'>', b] => Button::Replace(digit(a), digit(b)),
            b"oct" => Button::Octal,
            b"bksp" => Button::Backspace,
            _ => unreachable!(),
        }
    }

    fn parse_all(input: &[u8]) -> Vec<Button> {
        input.trim_ascii().split(|c| *c == b' ').map(Self::parse).collect()
    }

    fn press(&self, mut x: u32) -> u32 {
        use Button::*;
        match *self {
            Append(a) => 10 * x + a,
            Multiply(a) => x * a,
            Divide(a) => x / a,
            Replace(a, b) => {
                let mut y = 0;
                let mut pow = 1;
                while x > 0 || pow == 1 {
                    let d = x % 10;
                    y += pow * if d == a { b } else { d };
                    pow *= 10;
                    x /= 10;
                }
                y
            },
            Octal => {
                let mut y = 0;
                let mut pow = 1;
                while x > 0 {
                    y += pow * (x & 0b111);
                    pow *= 10;
                    x >>= 3;
                }
                y
            },
            Backspace => x / 10,
        }
    }
}

pub struct Day5;

impl Day for Day5 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let buttons = Button::parse_all(input);
        let mut can_reach = HashSet::from([0]);
        for _ in 0..3 {
            can_reach = can_reach
                .iter()
                .flat_map(|x| buttons.iter().map(|button| button.press(*x)))
                .chain(can_reach.iter().copied())
                .collect()
        }
        can_reach.iter().sum::<u32>().to_string()
    }

    // idea:
    // Use iterators chains (with pure closures) to transform data into a value.
    // Use for loops for side effects and/or mutation.
    fn solve_part2(&self, input: &[u8]) -> String {
        let buttons = Button::parse_all(input);
        let mut stack = vec![0];
        let mut visited = [false; 10_000];
        visited[0] = true;
        while let Some(x) = stack.pop() {
            for button in &buttons {
                let y = button.press(x);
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
