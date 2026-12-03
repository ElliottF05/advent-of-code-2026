use crate::day::Day;

pub struct Day2;

impl Day for Day2 {
    fn solve_part1(&self, input: &[u8]) -> String {
        let mut cycle = b"oygbvr".iter().cycle();
        input
            .trim_ascii()
            .iter()
            .map(|c| cycle.position(|x| x == c).unwrap() + 1)
            .sum::<usize>()
            .to_string()
    }

    fn solve_part2(&self, input: &[u8]) -> String {
        let input = input.trim_ascii();

        let mut counts = [0; 256];
        for b in input {
            counts[*b as usize] += 1;
        }

        let mut cycle = *b"rvbgyo";
        let mut res = 0;
        for _ in input {
            let i = cycle
                .iter()
                .position(|b| counts[*b as usize] > 0)
                .expect("there are always remaining colors");
            counts[cycle[i] as usize] -= 1;
            cycle.rotate_left(i);
            res += 6 - i;
        }

        res.to_string()
    }
}
