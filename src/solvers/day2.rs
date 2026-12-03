use crate::solvers::PuzzleProcessor;

pub struct Solver {}

#[repr(i8)]
#[derive(Debug, Copy, Clone)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    pub fn distance_to(&self, other: &Waypoint) -> i8 {
        let mut delta = *other as i8 - *self as i8;
        if delta <= 0 {
            delta += 6;
        }
        return delta;
    }
}

impl From<u8> for Waypoint {
    fn from(value: u8) -> Self {
        return match value {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => panic!("cannot parse '{}' as Waypoint", value as char),
        };
    }
}

impl Solver {
    pub fn parse_program(&self, line: String) -> Vec<Waypoint> {
        return line.into_bytes().into_iter().map(Waypoint::from).collect();
    }

    pub fn calculate_distance(&self, position: &Waypoint, program: &[Waypoint]) -> u128 {
        let mut distance: u128 = 0;
        let mut pos = position;

        for next in program {
            distance += pos.distance_to(next) as u128;
            pos = next;
        }

        return distance;
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, mut lines: Box<dyn Iterator<Item = String>>) {
        let program = self.parse_program(lines.next().unwrap());

        let result = self.calculate_distance(&Waypoint::Red, &program);

        println!("{}", result);
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) {}
}
