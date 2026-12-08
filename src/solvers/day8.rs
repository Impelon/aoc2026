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
    pub fn sum_til_n(n: usize) -> usize {
        return n * (n + 1) / 2;
    }

    pub fn steps_for_sum(sum: usize) -> usize {
        return (0.5 * (((1 + 8 * sum) as f64).sqrt() - 1.0)).ceil() as usize;
    }

    /// Steps `generate` would need to generate the whole password.
    pub fn gen_steps(&self) -> usize {
        // self.seed.len() + len_from(steps) >= self.start_idx + self.length
        return Self::steps_for_sum(self.start_idx + self.length - self.seed.len());
    }

    /// Steps `generate` would need to reach the beginning of the password.
    pub fn gen_beginning_step(&self) -> usize {
        // self.seed.len() + len_from(steps) >= self.start_idx
        return Self::steps_for_sum(self.start_idx - self.seed.len());
    }

    pub fn generate(&self) -> Vec<u8> {
        let mut generated: Vec<u8> = self.seed.clone().into_bytes();
        let mut step = 0;
        while generated.len() < self.start_idx + self.length {
            let mut new = generated[step..2 * step + 1].to_vec();
            new.reverse();
            generated.append(&mut new);
            step += 1;
        }
        return generated;
    }

    pub fn generate_password(&self) -> String {
        return String::from_utf8(self.generate()[self.start_idx..][..self.length].to_vec())
            .unwrap();
    }

    /// Tried out a couple of things in Python:
    /// ```python
    /// def select(x, i, le, seed_len):
    ///     parts = []
    ///     current = i
    ///     for step in range(math.ceil(l_r(i - seed_len)), math.ceil(l_r(i+le - seed_len))+1):
    ///         s = (step - 1) - (int(l(step) + seed_len) - 1 - current)
    ///         got = step - s
    ///         print(current, step, s, got, le)
    ///         parts.append(x[step-1:][:step][::-1][s:s+le])
    ///         current += got
    ///         le -= got
    ///     return "".join(parts)
    /// ```
    pub fn generate_password_from_partial_result(&self, partial: &Vec<u8>) -> Vec<u8> {
        let mut password = vec![];
        let mut current = self.start_idx; // index we are currently generating at
        let mut remaining = self.length; // remaining length we need
        for step in self.gen_beginning_step()..self.gen_steps() + 1 {
            // current index inside the step's slice is equal to
            // "length of step's slice" - ("max index of step's generated string" - "index we are selecting")
            let start = (step - 1) - (Self::sum_til_n(step) + self.seed.len() - 1 - current);
            let len_got = remaining.min(step - start);
            let mut step_slice = partial[step - 1..][..step].to_vec();
            step_slice.reverse();
            password.extend(step_slice[start..][..len_got].iter());
            // println!("{} {} {} {} {}", current, step, start, len_got, remaining);
            current += len_got;
            remaining -= len_got;
        }
        return password;
    }

    pub fn generate_password_fast(&self) -> String {
        let helper = Self {
            seed: self.seed.clone(),
            start_idx: self.gen_steps() * 2, // will start sampling from gen_steps - 1 with a window of gen_steps
            length: 0,
        };

        let partial = helper.generate();
        return String::from_utf8(self.generate_password_from_partial_result(&partial)).unwrap();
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
        generator.start_idx += 100000000000000;
        let password = generator.generate_password_fast();
        println!("{}", password);
        return password
            .as_bytes()
            .into_iter()
            .map(|b| *b as u128)
            .collect();
    }
}
