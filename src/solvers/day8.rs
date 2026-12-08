use crate::solvers::PuzzleProcessor;
use std::str::FromStr;

pub struct Solver {}

#[derive(Debug)]
pub struct GeneratorConfig {
    pub seed: String,
    pub start_idx: usize,
    pub length: usize,
}

impl GeneratorConfig {
    // pub fn min_generator_steps(&self) -> u128 {
    //     // self.seed.len() + num(steps) >= self.start_idx + self.length
    //     return (0.5 * (((1 + 8 * (self.start_idx + self.length - self.seed.len())) as f64).sqrt() - 1.0)) as u128
    // }

    pub fn generate_password(&self) -> String {
        let mut generated: Vec<u8> = self.seed.clone().into_bytes();
        let mut step = 0;
        while generated.len() < self.start_idx + self.length {
            let mut new = generated[step..2 * step + 1].to_vec();
            new.reverse();
            generated.append(&mut new);
            step += 1;
        }
        return String::from_utf8(
            generated
                .into_iter()
                .skip(self.start_idx)
                .take(self.length)
                .collect::<Vec<u8>>(),
        )
        .unwrap();
    }
}

impl Solver {
    fn parse_generator_config(
        &self,
        mut lines: Box<dyn Iterator<Item = String>>,
    ) -> GeneratorConfig {
        let seed = lines
            .next()
            .expect("has seed line")
            .strip_prefix("Seed: ")
            .expect("seed line has known format")
            .to_string();

        let start = usize::from_str(
            lines
                .next()
                .expect("has start line")
                .strip_prefix("Password start: ")
                .expect("start line has known format"),
        )
        .expect("start is usize");

        let length = usize::from_str(
            lines
                .next()
                .expect("has length line")
                .strip_prefix("Password length: ")
                .expect("length line has known format"),
        )
        .expect("length is usize");

        return GeneratorConfig {
            seed,
            start_idx: start - 1,
            length,
        };
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let generator = self.parse_generator_config(lines);
        let password = generator.generate_password();
        println!("{}", password);
        return password
            .as_bytes()
            .into_iter()
            .map(|b| *b as u128)
            .collect();
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let mut generator = self.parse_generator_config(lines);
        generator.start_idx += 1000000000; // 100000000000000
        let password = generator.generate_password();
        println!("{}", password);
        return password
            .as_bytes()
            .into_iter()
            .map(|b| *b as u128)
            .collect();
    }
}
