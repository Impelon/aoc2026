use std::collections::HashMap;

pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;
pub mod day7;
pub mod day8;
pub mod day9;

pub trait PuzzleProcessor {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128>;
    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128>;
}

pub struct SolverRepo {
    registry: HashMap<u8, Box<dyn PuzzleProcessor>>,
}

impl SolverRepo {
    pub fn new() -> Self {
        let mut repo = SolverRepo {
            registry: HashMap::new(),
        };

        repo.registry.insert(1, Box::new(day1::Solver {}));
        repo.registry.insert(2, Box::new(day2::Solver {}));
        repo.registry.insert(3, Box::new(day3::Solver {}));
        repo.registry.insert(4, Box::new(day4::Solver {}));
        repo.registry.insert(5, Box::new(day5::Solver {}));
        repo.registry.insert(6, Box::new(day6::Solver {}));
        repo.registry.insert(7, Box::new(day7::Solver {}));
        repo.registry.insert(8, Box::new(day8::Solver {}));
        repo.registry.insert(9, Box::new(day9::Solver {}));

        return repo;
    }

    pub fn solver_for(&self, day: &u8) -> &dyn PuzzleProcessor {
        return self.registry.get(day).unwrap().as_ref();
    }
}
