use crate::solvers::PuzzleProcessor;

use std::collections::*;

pub struct Solver {}

const WILDCARD: u8 = b'?';

impl Solver {
    pub fn shortest_periodic_match_len(&self, pattern: &str) -> u128 {
        let constraints: Vec<_> = pattern
            .as_bytes()
            .into_iter()
            .enumerate()
            .filter(|(_, b)| **b != WILDCARD)
            .collect();

        if pattern.len() == 0 {
            return 0;
        }
        if constraints.len() < 2 {
            return 1;
        }

        let seen: HashSet<_> = constraints.iter().map(|(_, b)| b).collect();
        let mut periods_by_char: HashMap<_, _> =
            seen.iter().map(|b| (b, BTreeSet::new())).collect();
        let mut possible_lengths: BTreeSet<_> = (seen.len()..pattern.len() + 1).collect();

        for (idx, (i, b)) in constraints.iter().enumerate() {
            for (j, x) in &constraints[idx + 1..] {
                let distance = j - i;
                if b != x {
                    possible_lengths.remove(&distance);
                } else {
                    periods_by_char.get_mut(&b).unwrap().insert(distance);
                }
            }
        }

        // TODO What to do with periods? Exclude anything that isn't their prime factors? not quite...
        for (_, periods) in &periods_by_char {
            let period = &periods.last().unwrap_or(&0);
            // for period in periods {
            possible_lengths = possible_lengths
                .into_iter()
                .filter(|l| l > period || *period % l == 0)
                .collect();
            // println!("{:?}", possible_lengths);
            // }
        }

        // println!("{} {:?} {:?}", pattern, possible_lengths, periods_by_char);

        return possible_lengths.pop_first().unwrap() as u128;
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let mut sum = 0;
        for line in lines {
            sum += self.shortest_periodic_match_len(&line);
        }

        return vec![sum];
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        return vec![];
    }
}
