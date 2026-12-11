use std::collections::HashSet;

use aoc_utils::{Day, SliceHelpers};
use itertools::Itertools;

#[derive(Clone, Copy)]
struct Instr {
    op: Op,
    cond: Option<Cond>,
}

impl Instr {
    fn run(self, acc: i64) -> i64 {
        if self.cond.is_none_or(|cond| cond.evaluate(acc)) { self.op.run(acc) } else { acc }
    }

    fn inverse(self, acc: i64) -> [Option<i64>; 2] {
        let op_inverse = self.op.inverse(acc);
        if let Some(cond) = self.cond {
            // acc = if cond(y) { op(y) } else { y }
            [cond.evaluate(op_inverse).then_some(op_inverse), (!cond.evaluate(acc)).then_some(acc)]
        } else {
            [Some(self.op.inverse(acc)), None]
        }
    }

    fn parse(input: &[u8]) -> Self {
        let parts = input.split(|&c| c == b' ').collect_vec();
        let op = Op::parse(&parts[2..5]);
        let cond = parts.get(7..9).map(Cond::parse);
        Instr { op, cond }
    }
}

#[derive(Clone, Copy)]
enum Op {
    Inc(i64),
    Dec(i64),
}

impl Op {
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

    fn parse(parts: &[&[u8]]) -> Self {
        match parts {
            [b"acc", b"+", x] => Self::Inc(x.parse()),
            [x, b"-", b"acc"] => Self::Dec(x.parse()),
            _ => unreachable!(),
        }
    }
}

#[derive(Clone, Copy)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn evaluate(self, acc: i64) -> bool {
        match self {
            Self::Lt(y) => acc < y,
            Self::Gt(y) => acc > y,
        }
    }

    fn parse(parts: &[&[u8]]) -> Self {
        let y = parts[1].parse();
        match parts[0] {
            b"<" => Self::Lt(y),
            b">" => Self::Gt(y),
            _ => unreachable!(),
        }
    }
}

pub struct Day11;

impl Day for Day11 {
    fn solve_part1(&self, input: &[u8]) -> String {
        input.lines().map(Instr::parse).fold(2026, |acc, instr| instr.run(acc)).to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        input
            .lines()
            .map(Instr::parse)
            .collect_vec()
            .into_iter()
            .rev()
            .fold(HashSet::from([2026]), |accs, instr| {
                let next_accs: HashSet<i64> =
                    accs.into_iter().flat_map(|acc| instr.inverse(acc)).flatten().collect();
                dbg!(next_accs.len());
                next_accs
            })
            .len()
            .to_string()
    }
}
