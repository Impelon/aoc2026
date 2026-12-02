use std::cmp::Reverse;
use std::collections;
use std::hash::Hash;
use std::str::FromStr;

use crate::solvers::PuzzleProcessor;

pub struct Solver {}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) {
        let counts = to_counts(lines.map(|l| u64::from_str(&l)).map_while(Result::ok));

        let mut sorted_counts = collections::BinaryHeap::new();
        for (elem, count) in counts {
            sorted_counts.push((count, elem));
        }

        let result = sorted_counts.pop().unwrap().1
            * sorted_counts.pop().unwrap().1
            * sorted_counts.pop().unwrap().1;

        println!("{}", result);
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) {
        let counts = to_counts(lines.map(|l| u64::from_str(&l)).map_while(Result::ok));

        let mut sorted_counts = collections::BinaryHeap::new();
        for (elem, count) in counts {
            sorted_counts.push(Reverse((count, elem)));
        }

        let result = sorted_counts.pop().unwrap().0.1
            * sorted_counts.pop().unwrap().0.1
            * sorted_counts.pop().unwrap().0.1;

        println!("{}", result);
    }
}

pub fn to_counts<E, I>(elements: I) -> collections::HashMap<E, u128>
where
    E: Eq + Hash + std::fmt::Debug,
    I: Iterator<Item = E>,
{
    let mut counts = collections::HashMap::new();
    for elem in elements {
        counts
            .entry(elem)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    return counts;
}
