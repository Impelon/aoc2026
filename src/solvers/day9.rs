use crate::solvers::PuzzleProcessor;

use std::fmt;
use std::fmt::Write;
use std::ops::Neg;

pub struct Solver {}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    North,
    South,
    East,
    West,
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

    pub fn duration_to_print(&self, pos_x: usize, pos_y: usize) -> u128 {
        let base = self.base_print_cost();
        let factor = 1 + pos_y as u128 + 1000 * pos_x as u128;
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
                sum += tile.duration_to_print(x, y);
            }
        }
        return sum;
    }

    pub fn fill_in_corners(&mut self) {
        let possible = [
            (0, 0, Tile::SouthEastCurve),
            (self.max_x(), 0, Tile::SouthWestCurve),
            (0, self.max_y(), Tile::NorthEastCurve),
            (self.max_x(), self.max_y(), Tile::NorthWestCurve),
        ];
        for (x, y, candidate) in possible {
            if self.tiles[y][x].is_empty() {
                self.tiles[y][x] = candidate;
            }
        }
    }

    pub fn fill_in_sides(&mut self) {
        // top
        for x in 1..self.max_x() {
            if self.tiles[0][x].is_empty() {
                // TODO: rework this; Should instead work with a list of candidate directions that are reduced through probes.
                // Then insert correct tile with Tile::new_for_connections()
                if self.tiles[0][x - 1].must_connect_to(&Direction::East) {
                    if self.tiles[1][x].must_connect_to(&Direction::North) {
                        self.tiles[0][x] = Tile::SouthWestCurve;
                    } else if self.tiles[1][x].blocks(&Direction::North) {
                        self.tiles[0][x] = Tile::Horizontal;
                    }
                } else if self.tiles[0][x - 1].blocks(&Direction::East) {
                    self.tiles[0][x] = Tile::SouthEastCurve;
                }
                if self.tiles[0][x + 1].must_connect_to(&Direction::West) {
                    if self.tiles[1][x].must_connect_to(&Direction::North) {
                        self.tiles[0][x] = Tile::NorthWestCurve;
                    } else if self.tiles[1][x].blocks(&Direction::North) {
                        self.tiles[0][x] = Tile::Horizontal;
                    }
                }
            }
        }
        // bottom
        for x in 1..self.max_x() {
            if self.tiles[self.max_y()][x].is_empty() {}
        }
        // left
        for y in 1..self.max_y() {
            if self.tiles[y][0].is_empty() {}
        }
        // right
        for y in 1..self.max_y() {
            if self.tiles[y][self.max_x()].is_empty() {}
        }
    }

    pub fn fill_in_determined_positions(&mut self) {}

    pub fn solve_all_determined(&mut self) {
        self.fill_in_corners();
        self.fill_in_sides();
        self.fill_in_determined_positions();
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
