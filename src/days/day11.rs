#![allow(clippy::single_range_in_vec_init)]

use std::ops::RangeInclusive;

use aoc_utils::{Day, SliceHelpers};
use itertools::Itertools;

#[derive(Clone, Copy)]
struct Instr {
    op: Op,
    cond: Option<Cond>,
}

impl Instr {
    fn parse(input: &[u8]) -> Self {
        let parts = input.split(|&c| c == b' ').collect_vec();
        let op = Op::parse(&parts[2..5]);
        let cond = parts.get(7..9).map(Cond::parse);
        Instr { op, cond }
    }

    fn run(self, acc: i64) -> i64 {
        if self.cond.is_none_or(|cond| cond.evaluate(acc)) { self.op.run(acc) } else { acc }
    }

    // acc_new = if acc < y { x + acc } else { acc }
    // acc_new = x + acc is possible when acc < y, which is the same as acc_new < y + x
    // acc_new = acc is possible when acc >= y, which is the same as acc_new >= y

    // acc_new = if acc > y { x + acc } else { acc }
    // acc_new = x + acc is possible when acc_new > y + x
    // acc_new = acc is possible when acc_new <= y

    // acc_new = if acc < y { x - acc } else { acc }
    // acc_new = x - acc is possible when acc < y, which is the same as acc_new > x - y
    // acc_new = acc is possible when acc >= y, which is the same as acc_new >= y

    // acc_new = if acc > y { x - acc } else { acc }
    // acc_new = x - acc is possible when acc_new < x - y
    // acc_new = acc is possible when acc_new <= y
    fn inverse_range(self, range: RangeInclusive<i64>) -> [Option<RangeInclusive<i64>>; 2] {
        let (start, end) = (*range.start(), *range.end());
        let (inv_start, inv_end) = (self.op.inverse(start), self.op.inverse(end));
        if let Some(cond) = self.cond {
            match (self.op, cond) {
                (Op::Inc(x), Cond::Lt(y)) => [
                    Some(inv_start..=self.op.inverse((y + x - 1).min(end))),
                    Some(y.max(start)..=end),
                ],
                (Op::Inc(x), Cond::Gt(y)) => [
                    Some(start..=y.min(end)),
                    Some(self.op.inverse((y + x + 1).max(start))..=inv_end),
                ],
                (Op::Dec(x), Cond::Lt(y)) => [
                    Some(inv_end..=self.op.inverse((x - y + 1).max(start))),
                    Some(y.max(start)..=end),
                ],
                (Op::Dec(x), Cond::Gt(y)) => [
                    Some(self.op.inverse((x - y - 1).min(end))..=inv_start),
                    Some(start..=y.min(end)),
                ],
            }
        } else {
            match self.op {
                Op::Inc(_) => [Some(inv_start..=inv_end), None],
                Op::Dec(_) => [Some(inv_end..=inv_start), None],
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Op {
    Inc(i64),
    Dec(i64),
}

impl Op {
    fn parse(parts: &[&[u8]]) -> Self {
        match parts {
            [b"acc", b"+", x] => Self::Inc(x.parse()),
            [x, b"-", b"acc"] => Self::Dec(x.parse()),
            _ => unreachable!(),
        }
    }

    fn run(self, acc: i64) -> i64 {
        match self {
            Self::Inc(x) => acc + x,
            Self::Dec(x) => x - acc,
        }
    }

    fn inverse(self, acc: i64) -> i64 {
        match self {
            Self::Inc(x) => acc - x,
            Self::Dec(x) => x - acc,
        }
    }
}

#[derive(Clone, Copy)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn parse(parts: &[&[u8]]) -> Self {
        let y = parts[1].parse();
        match parts[0] {
            b"<" => Self::Lt(y),
            b">" => Self::Gt(y),
            _ => unreachable!(),
        }
    }

    fn evaluate(self, acc: i64) -> bool {
        match self {
            Self::Lt(y) => acc < y,
            Self::Gt(y) => acc > y,
        }
    }
}

pub struct Day11;

impl Day for Day11 {
    fn solve_part1(&self, input: &[u8]) -> String {
        input.lines().map(Instr::parse).fold(2026, |acc, instr| instr.run(acc)).to_string()
    }

    // there must be some way to do it without counting them all individually
    // acc_new = if acc < y { x + acc } else { acc }
    // acc_new = x + acc is possible when acc < y, which is same as acc_new < y + x
    // acc_new = acc is possible when acc >= y, whic his the same as acc_new >= y
    fn solve_part2(&self, input: &[u8]) -> String {
        input
            .lines()
            .map(Instr::parse)
            .collect_vec()
            .into_iter()
            .rev()
            .fold(vec![2026..=2026], |ranges, instr| {
                let mut ranges = ranges
                    .into_iter()
                    .flat_map(|range| instr.inverse_range(range))
                    .flatten()
                    .filter(|range| !range.is_empty())
                    .collect_vec();
                // dbg!(&ranges);
                ranges.sort_unstable_by_key(|range| *range.start());
                let mut out: Vec<RangeInclusive<i64>> = vec![];
                for range in ranges {
                    if let Some(prev) = out.last_mut() {
                        if *range.start() <= *prev.end() + 1 {
                            *prev = *prev.start()..=*prev.end().max(range.end())
                        } else {
                            out.push(range)
                        }
                    } else {
                        out.push(range);
                    }
                }
                out
            })
            .iter()
            .map(|range| *range.end() - *range.start() + 1)
            .sum::<i64>()
            .to_string()
    }
}
