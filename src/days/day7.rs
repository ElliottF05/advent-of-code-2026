use std::collections::{HashMap, HashSet, hash_map};

use Location::*;
use aoc_utils::{Day, SliceHelpers, grid::Pos};
use itertools::Itertools;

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

fn build_and_reduce(input: &[u8], goal: &Vec<u8>) -> (f64, f64) {
    let instrs = input.lines().map(parse_line).collect_vec();
    let point_to_col: HashMap<_, _> = instrs
        .iter()
        .flat_map(|instr| instr.points())
        .unique()
        .enumerate()
        .map(|(i, point)| (point, i))
        .collect();
    let mut x_matrix = HashMap::new();
    let mut y_matrix = HashMap::new();
    let b_col = point_to_col.len();
    for (row, instr) in instrs.iter().enumerate() {
        let subject_col = point_to_col[&instr.subject];
        x_matrix.insert((row, subject_col), 1.0);
        y_matrix.insert((row, subject_col), 1.0);
        match &instr.location {
            Absolute(pos) => {
                x_matrix.insert((row, b_col), pos.row as f64);
                y_matrix.insert((row, b_col), pos.col as f64);
            },
            Relative(other, offset) => {
                let other_col = point_to_col[other];
                x_matrix.insert((row, b_col), offset.row as f64);
                y_matrix.insert((row, b_col), offset.col as f64);
                x_matrix.insert((row, other_col), -1.0);
                y_matrix.insert((row, other_col), -1.0);
            },
            Between(p1, p2) => {
                let p1_col = point_to_col[p1];
                let p2_col = point_to_col[p2];
                x_matrix.insert((row, p1_col), -0.5);
                y_matrix.insert((row, p1_col), -0.5);
                x_matrix.insert((row, p2_col), -0.5);
                y_matrix.insert((row, p2_col), -0.5);
            },
        }
    }
    // let mut mat = vec![vec![0.0; point_to_col.len() + 1]; instrs.len()];
    // for (&(r, c), &v) in x_matrix.iter() {
    //     mat[r][c] = v;
    // }
    // for row in mat {
    //     println!("{row:?}");
    // }
    // println!("\n\n");
    let x_col_to_row = reduce_matrix(&mut x_matrix, instrs.len(), b_col + 1);
    // let mut mat = vec![vec![0.0; point_to_col.len() + 1]; instrs.len()];
    // for (&(r, c), &v) in x_matrix.iter() {
    //     mat[r][c] = v;
    // }
    // for row in mat {
    //     println!("{row:?}");
    // }
    let y_col_to_row = reduce_matrix(&mut y_matrix, instrs.len(), b_col + 1);
    let col = point_to_col[goal];
    (x_matrix[&(x_col_to_row[col], b_col)], y_matrix[&(y_col_to_row[col], b_col)])
}

fn reduce_matrix(
    mat: &mut HashMap<(usize, usize), f64>,
    num_rows: usize,
    num_cols: usize,
) -> Vec<usize> {
    let mut col_to_rows = vec![HashSet::new(); num_cols];
    let mut row_to_cols = vec![HashSet::new(); num_rows];
    for &(row, col) in mat.keys() {
        col_to_rows[col].insert(row);
        row_to_cols[row].insert(col);
    }
    let mut row_is_solved = vec![false; num_rows];
    for pivot_col in 0..num_cols - 1 {
        let rows = col_to_rows[pivot_col].iter().cloned().collect_vec();
        let pivot_row = if let Some(pivot_row) = rows.iter().find(|&&row| !row_is_solved[row]) {
            *pivot_row
        } else {
            continue;
        };
        if mat[&(pivot_row, pivot_col)] != 1.0 {
            let div = mat[&(pivot_row, pivot_col)];
            for &col in &row_to_cols[pivot_row] {
                *mat.get_mut(&(pivot_row, col)).unwrap() /= div;
            }
        }
        for &row in &rows {
            if row == pivot_row {
                continue;
            }
            let factor = -mat[&(row, pivot_col)];
            for col in row_to_cols[pivot_row].clone() {
                if let hash_map::Entry::Vacant(e) = mat.entry((row, col)) {
                    e.insert(0.0);
                    row_to_cols[row].insert(col);
                    col_to_rows[col].insert(row);
                }
                *mat.get_mut(&(row, col)).unwrap() += factor * mat[&(pivot_row, col)];
                if mat[&(row, col)] == 0.0 {
                    row_to_cols[row].remove(&col);
                    col_to_rows[col].remove(&row);
                    mat.remove(&(row, col));
                }
            }
        }
        row_is_solved[pivot_row] = true;
    }
    col_to_rows.iter().map(|vals| *vals.iter().next().unwrap()).collect_vec()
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

pub struct Day7;

impl Day for Day7 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let (x, y) = build_and_reduce(input, &b"SHOVEL".to_vec());
        format!("{x},{y}")
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        let (x, y) = build_and_reduce(input, &b"X".to_vec());
        format!("{x},{y}")
    }
}
