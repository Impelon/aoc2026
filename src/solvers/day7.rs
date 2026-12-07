use crate::solvers::PuzzleProcessor;
use std::collections::HashMap;
use std::ops::{Add, Div};
use std::str::FromStr;

pub struct Solver {}

#[derive(Debug)]
pub struct Point {
    pub x: i128,
    pub y: i128,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParsePointError;

impl FromStr for Point {
    type Err = ParsePointError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').ok_or(Self::Err {})?;
        Ok(Point {
            x: i128::from_str(x).or(Err(Self::Err {}))?,
            y: i128::from_str(y).or(Err(Self::Err {}))?,
        })
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Add for &Point {
    type Output = Point;

    fn add(self, other: Self) -> Self::Output {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Div<i128> for Point {
    type Output = Point;

    fn div(self, rhs: i128) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

type InstructionSystem = (
    HashMap<String, Point>,
    HashMap<String, (Point, String)>,
    HashMap<String, (String, String)>,
);

impl Solver {
    pub fn parse_points_and_deps(
        &self,
        lines: Box<dyn Iterator<Item = String>>,
    ) -> InstructionSystem {
        let mut known = HashMap::new();
        let mut one_dep = HashMap::new();
        let mut two_dep = HashMap::new();

        for line in lines {
            let tokens = line.split_whitespace().collect::<Vec<_>>();
            match tokens.as_slice() {
                [loc, "is", "at", coord] => {
                    _ = known.insert(
                        loc.to_string(),
                        Point::from_str(coord).expect("should parse point coordinate"),
                    )
                }
                [loc, "is", coord, "from", dep] => {
                    _ = one_dep.insert(
                        loc.to_string(),
                        (
                            Point::from_str(coord).expect("should parse relative coordinate"),
                            dep.to_string(),
                        ),
                    )
                }
                [loc, "is", "between", dep1, "and", dep2] => {
                    _ = two_dep.insert(loc.to_string(), (dep1.to_string(), dep2.to_string()))
                }
                _ => panic!("unknown instruction"),
            }
        }

        return (known, one_dep, two_dep);
    }

    pub fn solve_bottom_up(&self, system: &mut InstructionSystem) {
        let &mut (ref mut known, ref mut one_dep, ref mut two_dep) = system;
        loop {
            // println!("{} {} {}", known.len(), one_dep.len(), two_dep.len());
            let before = known.len();
            // one dependency;
            let mut solvable = vec![];
            for (name, (p, dep)) in one_dep.iter() {
                if known.contains_key(dep) {
                    solvable.push(name.clone());
                }
            }
            for name in solvable {
                let (p, dep) = one_dep.remove(&name).unwrap();
                let org = known.get(&dep).unwrap();
                known.insert(name, org + &p);
            }

            // two dependencies;
            let mut solvable = vec![];
            for (name, (dep1, dep2)) in two_dep.iter() {
                if known.contains_key(dep1) && known.contains_key(dep2) {
                    solvable.push(name.clone());
                }
            }
            for name in solvable {
                let (dep1, dep2) = two_dep.remove(&name).unwrap();
                let p1 = known.get(&dep1).unwrap();
                let p2 = known.get(&dep2).unwrap();
                known.insert(name, (p1 + p2) / 2);
            }

            let after = known.len();
            if before == after {
                break;
            }
        }
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> u128 {
        let mut system = self.parse_points_and_deps(lines);
        self.solve_bottom_up(&mut system);
        let (known, _, _) = system;
        let p = known.get("SHOVEL").expect("SHOVEL must be solvable");
        println!("{:?}", p);
        return (p.x + p.y) as u128;
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> u128 {
        return 0;
    }
}
