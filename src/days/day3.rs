use aoc_utils::{Day, Grid, SliceHelpers};
use itertools::Itertools;

pub struct Day3;

impl Day for Day3 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let grid = Grid::from_rows(input.lines()).unwrap();
        let mut res = 0;
        for (pos, b) in grid.iter_with_pos() {
            if *b != b'#' {
                continue;
            }
            for side_len in 2..=grid.max_dim() {
                let offset = side_len - 1;
                let far_corner = pos + (offset, offset).into();
                if !grid.in_bounds(far_corner) {
                    break;
                }
                let corners = [pos, pos + (offset, 0).into(), pos + (0, offset).into(), far_corner];
                if corners.iter().all(|p| grid.get(*p) == Some(&b'#')) {
                    res += 1;
                }
            }
        }
        res.to_string()
    }

    // wow this one is so clean
    fn solve_part2(&self, input: &[u8]) -> String {
        let grid = Grid::from_rows(input.lines()).unwrap();
        grid.iter_with_pos()
            .filter_map(|(pos, cell)| (*cell == b'#').then_some(pos))
            .collect_vec()
            .pairs()
            .filter(|(a, b)| a.col < b.col)
            .filter(|&(&a, &b)| {
                let ab = b - a;
                let ac = (ab.col, -ab.row).into();
                [a + ac, b + ac].iter().all(|p| grid.get(*p) == Some(&b'#'))
            })
            .count()
            .to_string()
    }
}
