use crate::solvers::PuzzleProcessor;
use std::collections;

pub struct Solver {}

impl Solver {
    pub fn parse_map(&self, lines: Box<dyn Iterator<Item = String>>) -> (Vec<Vec<usize>>, usize) {
        let mut map = vec![];
        let mut width = 0;

        for line in lines {
            width = line.len();
            let mut trees = vec![];
            for (x, byte) in line.into_bytes().into_iter().enumerate() {
                if byte == b'#' {
                    trees.push(x);
                }
            }
            map.push(trees);
        }

        return (map, width);
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let (map, _) = self.parse_map(lines);
        let mut squares = 0;

        for (s_y, row) in map.iter().enumerate() {
            let mut s_row = row.clone();
            while s_row.len() > 0 {
                let e_x = s_row.pop().unwrap();
                for s_x in &s_row {
                    let e_y = s_y + (e_x - s_x);
                    if e_y >= map.len() {
                        continue;
                    }

                    let e_row = &map[e_y];
                    if e_row.binary_search(&e_x).is_err() || e_row.binary_search(&s_x).is_err() {
                        continue;
                    }

                    squares += 1;
                }
            }
        }

        return vec![squares];
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let (map, width) = self.parse_map(lines);
        let height = map.len();
        let mut squares = 0;

        // b -- a      a -- b
        // |    |  OR  |    |
        // d -- c      c -- d

        for (a_y, row) in map.iter().enumerate() {
            let mut a_row = row.clone();
            while a_row.len() > 0 {
                let mut found_corners = collections::HashSet::new();
                let a_x = a_row.pop().unwrap();
                let mut search_rows = vec![a_row.clone()];
                search_rows.extend_from_slice(&map[a_y + 1..]);
                for (delta_y, b_row) in search_rows.iter().enumerate() {
                    for b_x in b_row {
                        let delta_x = (a_x as i128 - *b_x as i128).abs() as usize;
                        let b_y = delta_y + a_y;

                        if delta_y > a_x {
                            continue;
                        }
                        if found_corners.contains(&(*b_x, b_y)) {
                            continue;
                        }

                        let c_y = a_y + delta_x;
                        let d_y = a_y + delta_x + delta_y;
                        let (c_x, d_x);

                        if *b_x < a_x {
                            c_x = a_x + delta_y;
                            d_x = b_x + delta_y;
                        } else {
                            c_x = a_x - delta_y;
                            d_x = b_x - delta_y;
                        }

                        if c_x >= width {
                            continue;
                        }
                        if c_y >= height {
                            continue;
                        }

                        let c_row = &map[c_y];
                        if c_row.binary_search(&c_x).is_err() {
                            continue;
                        }

                        if d_x >= width {
                            continue;
                        }
                        if d_y >= height {
                            continue;
                        }

                        let d_row = &map[d_y];
                        if d_row.binary_search(&d_x).is_err() {
                            continue;
                        }

                        found_corners.insert((c_x, c_y));
                        found_corners.insert((d_x, d_y));

                        squares += 1;
                    }
                }
            }
        }

        return vec![squares];
    }
}
