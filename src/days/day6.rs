use std::collections::VecDeque;

use aoc_utils::{Day, SliceHelpers, grid::Pos};
use itertools::Itertools;
use nalgebra::{Matrix3, Vector3};

pub struct Day6;

impl Day for Day6 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let edges = input
            .lines()
            .flat_map(|line| {
                let mut nums =
                    line.split(|c| !c.is_ascii_digit()).map(|s| s.parse::<usize>().unwrap());
                let u = nums.next().unwrap();
                nums.flat_map(move |v| [[u, v]])
            })
            .collect_vec();
        let mut adj = vec![vec![]; edges.iter().flatten().max().unwrap() + 1];
        for [u, v] in edges {
            adj[u].push(v);
            adj[v].push(u);
        }
        let mut queue: VecDeque<_> =
            adj.iter().enumerate().filter_map(|(i, vs)| (vs.len() == 2).then_some(i)).collect();
        let mut seen = vec![false; adj.len()];
        for u in &queue {
            seen[*u] = true;
        }
        loop {
            if queue.len() == 1 {
                break queue.pop_front().unwrap().to_string();
            }
            for _ in 0..queue.len() {
                let u = queue.pop_front().unwrap();
                for v in &adj[u] {
                    if !seen[*v] {
                        queue.push_back(*v);
                        seen[*v] = true;
                    }
                }
            }
        }
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        let edges = input
            .lines()
            .flat_map(|line| {
                let mut nums =
                    line.split(|c| !c.is_ascii_digit()).map(|s| s.parse::<usize>().unwrap());
                let u = nums.next().unwrap();
                nums.flat_map(move |v| [[u, v]])
            })
            .collect_vec();
        let mut adj = vec![vec![]; edges.iter().flatten().max().unwrap() + 1];
        for [u, v] in edges {
            adj[u].push(v);
            adj[v].push(u);
        }
        let side_len = adj.iter().filter(|vs| !vs.is_empty()).count().isqrt();
        let degree = adj.iter().map(|vs| vs.len()).collect_vec();
        for vs in adj.iter_mut() {
            vs.sort_unstable_by_key(|v| degree[*v]);
        }
        let seed_corner = adj.iter().position(|vs| vs.len() == 2).unwrap();
        let mut pos = vec![None; adj.len()];
        pos[seed_corner] = Some((0, 0).into());
        let mut queue = vec![seed_corner];
        let mut start_pos: Pos = (0, 1).into();
        while !queue.is_empty() {
            let mut new_queue = vec![];
            let mut i = 0;
            for v in queue.iter().flat_map(|u| adj[*u].iter()) {
                // if seen.insert(v) {
                //     pos.insert(v, start_pos + (i, -i).into());
                //     new_queue.push(v);
                //     i += 1;
                // }
                if pos[*v].is_none() {
                    pos[*v] = Some(start_pos + (i, -i).into());
                    new_queue.push(*v);
                    i += 1;
                }
            }
            if start_pos.col == side_len as i32 - 1 {
                start_pos.row += 1;
            } else {
                start_pos.col += 1;
            }
            queue = new_queue;
        }
        // Let A be the transformation matrix from the current points X to the given points Y.
        // Then, AX = Y.
        // For the answer point, we want to convert from its current point x to the given point y.
        // This is Ax=y. To find A, we know that A = Y X^{-1}
        let p_in = Matrix3::from_vec(
            [1, 2, 3]
                .into_iter()
                .flat_map(|id| {
                    let p = pos[id].unwrap();
                    vec![p.row, p.col, 1]
                })
                .collect_vec(),
        )
        .map(|x| x as f64);
        // let p_out = Matrix3::new(11, 10, 12, 20, 22, 20, 1, 1, 1).map(|x| x as f64); // TESTING
        let p_out = Matrix3::new(47, 29, 56, 30, 59, 35, 1, 1, 1).map(|x| x as f64);
        let a = p_out * p_in.try_inverse().unwrap();
        // let id = 7; // TESTING
        let id = 2026;
        let x_in = Vector3::new(pos[id].unwrap().row, pos[id].unwrap().col, 1).map(|x| x as f64);
        let x_out = (a * x_in).map(|x| x.round());
        format!("{},{}", x_out.x, x_out.y)
    }
}
