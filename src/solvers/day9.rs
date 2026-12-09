use crate::solvers::PuzzleProcessor;

use std::fmt;
use std::fmt::Write;

pub struct Solver {}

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

pub type PCBoard = Vec<Vec<Tile>>;

impl Solver {
    pub fn parse_circuit_board(&self, lines: Box<dyn Iterator<Item = String>>) -> PCBoard {
        let mut board = vec![];
        for line in lines {
            board.push(
                line.into_bytes()
                    .into_iter()
                    .map(|b| Tile::from(b))
                    .collect::<Vec<_>>(),
            );
        }
        return board;
    }

    pub fn predict_duration_to_print(&self, board: &PCBoard) -> u128 {
        let mut sum = 0;
        for (y, row) in board.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                sum += tile.duration_to_print(x, y);
            }
        }
        return sum;
    }

    pub fn show_board(&self, board: &PCBoard) {
        for row in board {
            println!(
                "{}",
                row.into_iter()
                    .map(|t| format!("{}", t))
                    .collect::<String>()
            );
        }
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let mut board = self.parse_circuit_board(lines);
        self.show_board(&board);
        println!("{}", self.predict_duration_to_print(&board));
        return vec![];
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        return vec![];
    }
}
