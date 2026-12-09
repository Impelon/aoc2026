use crate::solvers::PuzzleProcessor;

use std::fmt;
use std::fmt::Write;
use std::ops::Neg;

pub struct Solver {}

type Point = (usize, usize);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    fn apply(&self, p: &mut Point) {
        match self {
            Self::North => {
                p.1 -= 1;
            }
            Self::South => {
                p.1 += 1;
            }
            Self::East => {
                p.0 += 1;
            }
            Self::West => {
                p.0 -= 1;
            }
        }
    }
}

impl Neg for Direction {
    type Output = Self;

    fn neg(self) -> Self::Output {
        return match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        };
    }
}

impl Neg for &Direction {
    type Output = Direction;

    fn neg(self) -> Self::Output {
        return -(*self);
    }
}

#[derive(Debug)]
pub enum Tile {
    Empty,
    Obstruction,
    Vertical,
    Horizontal,
    SouthEastCurve,
    SouthWestCurve,
    NorthEastCurve,
    NorthWestCurve,
}

impl Tile {
    pub fn new_for_connections(one: &Direction, two: &Direction) -> Self {
        let (a, b) = if one < two { (one, two) } else { (two, one) };
        return match (a, b) {
            (Direction::North, Direction::South) => Self::Vertical,
            (Direction::East, Direction::West) => Self::Horizontal,
            (Direction::South, Direction::East) => Self::SouthEastCurve,
            (Direction::South, Direction::West) => Self::SouthWestCurve,
            (Direction::North, Direction::East) => Self::NorthEastCurve,
            (Direction::North, Direction::West) => Self::NorthWestCurve,
            _ => panic!("cannot have two connections in the same direction"),
        };
    }

    pub fn base_print_cost(&self) -> u128 {
        return match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::SouthEastCurve => 5,
            Self::SouthWestCurve => 7,
            Self::NorthEastCurve => 11,
            Self::NorthWestCurve => 13,
            _ => 0,
        };
    }

    pub fn duration_to_print(&self, p: &Point) -> u128 {
        let base = self.base_print_cost();
        let factor = 1 + p.1 as u128 + 1000 * p.0 as u128;
        return base * factor;
    }

    pub fn is_empty(&self) -> bool {
        return matches!(self, Self::Empty);
    }

    pub fn must_connect_to(&self, dir: &Direction) -> bool {
        return match self {
            Self::Empty => false,
            Self::Obstruction => false,
            Self::Vertical => matches!(dir, Direction::North | Direction::South),
            Self::Horizontal => matches!(dir, Direction::East | Direction::West),
            Self::SouthEastCurve => matches!(dir, Direction::South | Direction::East),
            Self::SouthWestCurve => matches!(dir, Direction::South | Direction::West),
            Self::NorthEastCurve => matches!(dir, Direction::North | Direction::East),
            Self::NorthWestCurve => matches!(dir, Direction::North | Direction::West),
        };
    }

    pub fn blocks(&self, dir: &Direction) -> bool {
        return match self {
            Self::Empty => false,
            Self::Obstruction => true,
            _ => !self.must_connect_to(dir),
        };
    }
}

impl From<u8> for Tile {
    fn from(value: u8) -> Tile {
        return match value {
            b'.' => Self::Empty,
            b'#' => Self::Obstruction,
            b'|' => Self::Vertical,
            b'-' => Self::Horizontal,
            b'F' => Self::SouthEastCurve,
            b'7' => Self::SouthWestCurve,
            b'L' => Self::NorthEastCurve,
            b'J' => Self::NorthWestCurve,
            _ => panic!("unknown tile"),
        };
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Despite the nice unicode characters, I'm not actually using AI here,
        // I just thought I'd make the display (that I likely need for troubleshooting),
        // as nicely readable as possible.
        return f.write_char(match self {
            Self::Vertical => '│',
            Self::Horizontal => '─',
            Self::SouthEastCurve => '┌',
            Self::SouthWestCurve => '┐',
            Self::NorthEastCurve => '└',
            Self::NorthWestCurve => '┘',
            Self::Obstruction => '#',
            Self::Empty => '·',
        });
    }
}

pub struct PCBoard {
    pub tiles: Vec<Vec<Tile>>,
    width: usize,
    height: usize,
}

impl PCBoard {
    pub fn new(tiles: Vec<Vec<Tile>>) -> Self {
        let width = tiles[0].len();
        let height = tiles.len();
        return Self {
            tiles,
            width,
            height,
        };
    }

    pub fn width(&self) -> usize {
        return self.width;
    }

    pub fn max_x(&self) -> usize {
        return self.width() - 1;
    }

    pub fn height(&self) -> usize {
        return self.height;
    }

    pub fn max_y(&self) -> usize {
        return self.height() - 1;
    }

    pub fn predict_duration_to_print(&self) -> u128 {
        let mut sum = 0;
        for (y, row) in self.tiles.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                sum += tile.duration_to_print(&(x, y));
            }
        }
        return sum;
    }

    pub fn fill_in_corners(&mut self) -> bool {
        let possible = [
            (0, 0, Tile::SouthEastCurve),
            (self.max_x(), 0, Tile::SouthWestCurve),
            (0, self.max_y(), Tile::NorthEastCurve),
            (self.max_x(), self.max_y(), Tile::NorthWestCurve),
        ];
        let mut modified = false;
        for (x, y, candidate) in possible {
            if self.tiles[y][x].is_empty() {
                self.tiles[y][x] = candidate;
                modified = true;
            }
        }
        return modified;
    }

    pub fn fill_in_sides(&mut self) -> bool {
        let mut modified = false;
        let sides = [
            // top
            (1..self.max_x(), 0..1, &Direction::North),
            // bottom
            (
                1..self.max_x(),
                self.max_y()..self.height(),
                &Direction::South,
            ),
            // left
            (0..1, 1..self.max_y(), &Direction::West),
            // right
            (
                self.max_x()..self.width(),
                1..self.max_y(),
                &Direction::East,
            ),
        ];

        for (x_range, y_range, excluded_direction) in sides {
            for x in x_range {
                for y in y_range.clone() {
                    modified |=
                        self.fill_in_position_if_determined((x, y), Some(excluded_direction));
                }
            }
        }
        return modified;
    }

    pub fn fill_in_determined_positions(&mut self) -> bool {
        let mut modified = false;
        for x in 1..self.max_x() {
            for y in 1..self.max_y() {
                modified |= self.fill_in_position_if_determined((x, y), None);
            }
        }
        return modified;
    }

    /// Since this function is told when it is at an edge, it does not need to handle this case itsself.
    pub fn fill_in_position_if_determined(
        &mut self,
        pos: Point,
        ignore: Option<&Direction>,
    ) -> bool {
        let (x, y) = pos;
        if !self.tiles[y][x].is_empty() {
            return false;
        }

        let mut candidates = vec![
            Direction::North,
            Direction::South,
            Direction::East,
            Direction::West,
        ];
        if let Some(excluded_direction) = ignore {
            candidates.retain(|d| d != excluded_direction);
        }

        let mut blocked = vec![];
        let mut must_connect = vec![];
        for dir in &candidates {
            let mut pos = (x, y);
            dir.apply(&mut pos);
            if self.tiles[pos.1][pos.0].blocks(&-dir) {
                blocked.push(*dir);
            } else if self.tiles[pos.1][pos.0].must_connect_to(&-dir) {
                must_connect.push(*dir);
            }
        }
        for dir in blocked {
            candidates.retain(|d| *d != dir);
        }

        match candidates.len() {
            2 => {
                self.tiles[y][x] = Tile::new_for_connections(&candidates[0], &candidates[1]);
                return true;
            }
            0 | 1 => {
                panic!(
                    "only one possible connection at ({x}, {y}), something is wrong in the implementation (or input)"
                );
            }
            _ => (),
        }

        match must_connect.len() {
            2 => {
                self.tiles[y][x] = Tile::new_for_connections(&must_connect[0], &must_connect[1]);
                return true;
            }
            3 | 4 => {
                panic!(
                    "would need to connect more than 2 tiles at ({x}, {y}), something is wrong in the implementation (or input)"
                );
            }
            _ => (),
        }

        return false;
    }

    pub fn solve_all_determined(&mut self) {
        self.fill_in_corners();
        let mut i = 1;
        loop {
            let mut modified = false;
            modified |= self.fill_in_sides();
            modified |= self.fill_in_determined_positions();
            println!("{}", i);
            i += 1;
            if !modified {
                break;
            }
        }
    }
}

impl fmt::Display for PCBoard {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in &self.tiles {
            writeln!(
                f,
                "{}",
                row.into_iter()
                    .map(|t| format!("{}", t))
                    .collect::<String>()
            )?;
        }
        Ok(())
    }
}

impl Solver {
    pub fn parse_circuit_board(&self, lines: Box<dyn Iterator<Item = String>>) -> PCBoard {
        let mut tiles = vec![];

        for line in lines {
            tiles.push(
                line.into_bytes()
                    .into_iter()
                    .map(|b| Tile::from(b))
                    .collect::<Vec<_>>(),
            );
        }
        return PCBoard::new(tiles);
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let mut board = self.parse_circuit_board(lines);

        println!("{} {}", board, board.predict_duration_to_print());

        board.solve_all_determined();

        println!("{} {}", board, board.predict_duration_to_print());
        return vec![board.predict_duration_to_print()];
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        return vec![];
    }
}
