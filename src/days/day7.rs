use std::collections::HashMap;

use Location::*;
use aoc_utils::{Day, SliceHelpers, grid::Pos};
use itertools::Itertools;
use nalgebra::{DMatrix, DVector};

use crate::days::day7::Location::{Between, Relative};

type PointName = Vec<u8>;

struct Instruction {
    subject: PointName,
    location: Location,
}

impl Instruction {
    fn points(&self) -> Vec<PointName> {
        let mut points = vec![self.subject.clone()];
        match &self.location {
            Absolute(_) => {},
            Relative(p, _) => points.push(p.clone()),
            Between(p1, p2) => points.extend_from_slice(&[p1.clone(), p2.clone()]),
        }
        points
    }
}

enum Location {
    Absolute(Pos),
    Relative(PointName, Pos),
    Between(PointName, PointName),
}

fn parse_all(input: &[u8]) -> HashMap<PointName, Pos> {
    let instrs = input.lines().map(parse_line).collect_vec();
    create_and_solve_matrix_system(instrs)
}

fn parse_line(line: &[u8]) -> Instruction {
    let parts = line.split(|c| b" ,".contains(c)).collect_vec();
    let subject = parts[0].to_vec();
    let location = match parts[2..] {
        [b"at", x, y] => Absolute(Pos::new(x.parse(), y.parse())),
        [b"between", p1, b"and", p2] => Between(p1.to_vec(), p2.to_vec()),
        [dx, dy, b"from", p] => Relative(p.to_vec(), Pos::new(dx.parse(), dy.parse())),
        _ => unreachable!(
            "couldn't parse {} into Location",
            String::from_utf8_lossy_owned(line.to_vec())
        ),
    };
    Instruction { subject, location }
}

fn create_and_solve_matrix_system(instrs: Vec<Instruction>) -> HashMap<PointName, Pos> {
    let point_to_idx: HashMap<_, _> = instrs
        .iter()
        .flat_map(Instruction::points)
        .unique()
        .enumerate()
        .map(|(i, p)| (p, i))
        .collect();
    let mut a = DMatrix::zeros(2 * instrs.len(), 2 * point_to_idx.len());
    let mut b = DVector::zeros(2 * instrs.len());
    for (i, instr) in instrs.iter().enumerate() {
        let subject_idx = point_to_idx[&instr.subject];
        a[(2 * i, 2 * subject_idx)] = 1.0;
        a[(2 * i + 1, 2 * subject_idx + 1)] = 1.0;
        match &instr.location {
            Absolute(pos) => {
                b[2 * i] = pos.row as f64;
                b[2 * i + 1] = pos.col as f64;
            },
            Relative(other, offset) => {
                let other_idx = point_to_idx[other];
                a[(2 * i, 2 * other_idx)] = -1.0;
                a[(2 * i + 1, 2 * other_idx + 1)] = -1.0;
                b[2 * i] = offset.row as f64;
                b[2 * i + 1] = offset.col as f64;
            },
            Between(p1, p2) => {
                let p1_idx = point_to_idx[p1];
                let p2_idx = point_to_idx[p2];
                a[(2 * i, 2 * p1_idx)] = -0.5;
                a[(2 * i + 1, 2 * p1_idx + 1)] = -0.5;
                a[(2 * i, 2 * p2_idx)] = -0.5;
                a[(2 * i + 1, 2 * p2_idx + 1)] = -0.5;
            },
        };
    }
    let x = a.svd(true, true).solve(&b, 1e-9).unwrap();
    point_to_idx
        .into_iter()
        .map(|(p, i)| (p, Pos::new(x[2 * i].round() as i32, x[2 * i + 1].round() as i32)))
        .collect()
}

pub struct Day7;

impl Day for Day7 {
    fn solve_part1(&self, input: &[u8]) -> String {
        parse_all(input)[&b"SHOVEL".to_vec()].to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        parse_all(input)[&b"X".to_vec()].to_string()
    }
}
