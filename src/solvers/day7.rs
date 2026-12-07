use crate::solvers::PuzzleProcessor;
use std::collections::{HashMap, HashSet};
use std::ops::{Add, Div, Mul, Sub};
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

impl Sub for Point {
    type Output = Point;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Sub<&Point> for Point {
    type Output = Point;

    fn sub(self, other: &Self) -> Self::Output {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Sub for &Point {
    type Output = Point;

    fn sub(self, other: Self) -> Self::Output {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Mul<i128> for &Point {
    type Output = Point;

    fn mul(self, rhs: i128) -> Self::Output {
        Point {
            x: self.x * rhs,
            y: self.y * rhs,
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
    Vec<(String, Point, String)>,
    Vec<(String, String, String)>,
);

impl Solver {
    pub fn parse_points_and_deps(
        &self,
        lines: Box<dyn Iterator<Item = String>>,
    ) -> InstructionSystem {
        let mut known = HashMap::new();
        let mut one_dep = Vec::new();
        let mut two_dep = Vec::new();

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
                    one_dep.push((
                        loc.to_string(),
                        Point::from_str(coord).expect("should parse relative coordinate"),
                        dep.to_string(),
                    ));
                }
                [loc, "is", "between", dep1, "and", dep2] => {
                    two_dep.push((loc.to_string(), dep1.to_string(), dep2.to_string()))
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
            one_dep.retain(|(name, p, dep)| {
                match (known.get(name), known.get(dep)) {
                    (Some(target), None) => _ = known.insert(dep.to_string(), p - target),
                    (None, Some(origin)) => _ = known.insert(name.to_string(), origin + &p),
                    (Some(_), Some(_)) => (),
                    _ => return true,
                }
                return false;
            });

            // two dependencies;
            two_dep.retain(|(name, dep1, dep2)| {
                match (known.get(dep1), known.get(name), known.get(dep2)) {
                    (None, Some(p_c), Some(p_2)) => {
                        _ = known.insert(dep1.to_string(), (p_c * 2) - p_2)
                    }
                    (Some(p_1), Some(p_c), None) => {
                        _ = known.insert(dep2.to_string(), (p_c * 2) - p_1)
                    }
                    (Some(p_1), None, Some(p_2)) => {
                        _ = known.insert(name.to_string(), (p_1 + p_2) / 2)
                    }
                    (Some(_), Some(_), Some(_)) => (),
                    _ => return true,
                }
                return false;
            });

            let after = known.len();
            if before == after {
                break;
            }
        }
    }

    pub fn solve_top_down_for(
        &self,
        system: &InstructionSystem,
        value: &str,
        deps: &mut HashSet<String>,
    ) {
        let (known, one_dep, two_dep) = system;

        if !deps.insert(value.to_string()) {
            return;
        }

        if known.contains_key(value) {
            return;
        }
        let mut direct_deps = vec![];
        for (name, _, dep) in one_dep.iter() {
            if value == name {
                self.solve_top_down_for(system, dep, deps);
                direct_deps.push(dep);
            } else if value == dep {
                self.solve_top_down_for(system, name, deps);
                direct_deps.push(name);
            }
        }
        for (name, dep1, dep2) in two_dep.iter() {
            if value == name {
                self.solve_top_down_for(system, dep1, deps);
                self.solve_top_down_for(system, dep2, deps);
                direct_deps.push(dep1);
                direct_deps.push(dep2);
            } else if value == dep1 {
                self.solve_top_down_for(system, name, deps);
                self.solve_top_down_for(system, dep2, deps);
                direct_deps.push(name);
                direct_deps.push(dep2);
            } else if value == dep2 {
                self.solve_top_down_for(system, dep1, deps);
                self.solve_top_down_for(system, name, deps);
                direct_deps.push(dep1);
                direct_deps.push(name);
            }
        }
        println!(
            "{:?}: {:?}",
            value,
            direct_deps
                .iter()
                .map(|x| (x, known.contains_key(*x)))
                .collect::<Vec<_>>()
        );
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let mut system = self.parse_points_and_deps(lines);
        self.solve_bottom_up(&mut system);
        let (known, _, _) = system;
        let p = known.get("SHOVEL").expect("SHOVEL must be solvable");
        return vec![p.x as u128, p.y as u128];
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let mut system = self.parse_points_and_deps(lines);
        self.solve_bottom_up(&mut system);
        self.solve_top_down_for(&mut system, "X", &mut HashSet::new());
        let (known, _, _) = system;
        let p = known.get("X").expect("X must be solvable");
        println!("{:?}", p);
        return vec![p.x as u128, p.y as u128];
    }
}
