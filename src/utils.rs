use std::fs;
use std::io::{self, BufRead};

const PUZZLE_INPUT_DIR: &str = "./puzzle_input";

pub fn get_input(day: u8) -> io::Result<impl Iterator<Item = String>> {
    let path = format!("{}/{:02}.txt", PUZZLE_INPUT_DIR, day);
    let file = fs::File::open(path)?;
    Ok(io::BufReader::new(file).lines().map_while(Result::ok))
}
