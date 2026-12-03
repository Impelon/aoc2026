use crate::solvers::PuzzleProcessor;

pub struct Solver {}

impl Solver {
    pub fn parse_map(&self, lines: Box<dyn Iterator<Item = String>>) -> Vec<Vec<usize>> {
        let mut map = vec![];

        for line in lines {
            let mut trees = vec![];
            for (x, byte) in line.into_bytes().into_iter().enumerate() {
                if byte == b'#' {
                    trees.push(x);
                }
            }
            map.push(trees);
        }

        return map;
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, lines: Box<dyn Iterator<Item = String>>) {
        let map = self.parse_map(lines);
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

        println!("{}", squares);
    }

    fn process_part2(&self, lines: Box<dyn Iterator<Item = String>>) {}
}
