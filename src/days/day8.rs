use aoc_utils::{Day, SliceHelpers};

pub struct Day8;

impl Day for Day8 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let mut parts =
            input.lines().map(|line| &line[line.iter().position(|&c| c == b':').unwrap() + 2..]);
        let seed = parts.next().unwrap();
        let start: usize = parts.next().unwrap().parse();
        let len: usize = parts.next().unwrap().parse();
        let mut curr = seed.to_vec();
        let mut step = 1;
        while curr.len() < start + len - 1 {
            for i in (step - 1..2 * step - 1).rev() {
                curr.push(curr[i])
            }
            step += 1;
        }
        str::from_utf8(&curr[start - 1..start + len - 1]).unwrap().to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        let mut parts =
            input.lines().map(|line| &line[line.iter().position(|&c| c == b':').unwrap() + 2..]);
        let seed = parts.next().unwrap();
        let start = 100000000000000 + parts.next().unwrap().parse::<usize>();
        let len: usize = parts.next().unwrap().parse();
        let mut password = vec![];
        for mut i in start - 1..start - 1 + len {
            while i >= seed.len() {
                let mut step = ((9 + 8 * i - 8 * seed.len()).isqrt() - 1) / 2;
                if seed.len() - 1 + step * (step + 1) / 2 != i {
                    step += 1;
                }
                let step_start_idx = seed.len() + (step - 1) * step / 2;
                let offset = i - step_start_idx;
                i = 2 * (step - 1) - offset;
            }
            password.push(seed[i])
        }
        String::from_utf8(password).unwrap()
    }
}
