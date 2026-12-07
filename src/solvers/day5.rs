use crate::solvers::PuzzleProcessor;
use std::cell::RefCell;
use std::collections::HashSet;
use std::str::FromStr;

pub struct Solver {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Append(char),
    Multiply(u128),
    Divide(u128),
    Replace(char, String),
    ConvertOctal(),
    DeleteRight(),
}

#[derive(Debug)]
pub struct Microwave {
    max_digits: u32,
    state: RefCell<String>,
}

impl Microwave {
    pub fn new() -> Self {
        return Self::new_with_limit(0);
    }

    pub fn new_with_limit(max_digits: u32) -> Self {
        return Self {
            max_digits,
            state: RefCell::new("".to_string()),
        };
    }

    pub fn state(&self) -> Result<u128, std::num::ParseIntError> {
        if self.state.borrow().len() == 0 {
            return Ok(0);
        }
        return u128::from_str(&self.state.borrow());
    }

    pub fn reset(&self) {
        self.state.borrow_mut().truncate(0);
    }

    pub fn load_state(&self, state: &u128) {
        if *state == 0 {
            self.reset()
        } else {
            _ = self.state.replace(state.to_string())
        }
    }

    pub fn apply(&self, command: &Command) -> Result<(), std::num::ParseIntError> {
        match command {
            Command::Append(n) => {
                if self.max_digits == 0 || self.state.borrow().len() < self.max_digits as usize {
                    self.state.borrow_mut().push(*n);
                }
            }
            Command::Multiply(x) => {
                let tmp = self.state()? * x;
                if self.max_digits == 0 || tmp < 10u128.pow(self.max_digits) {
                    self.load_state(&tmp);
                }
            }
            Command::Divide(x) => {
                let tmp = self.state()? / x;
                self.load_state(&tmp);
            }
            Command::Replace(a, b) => {
                if self.state.borrow().len() == 0 {
                    _ = self.state.replace(b.clone());
                } else {
                    let tmp = self.state.borrow_mut().replace(*a, &b);
                    _ = self.state.replace(tmp);
                }
            }
            Command::ConvertOctal() => {
                let tmp = format!("{:o}", self.state()?);
                if self.max_digits == 0 || tmp.len() <= self.max_digits as usize {
                    _ = self.state.replace(tmp);
                }
            }
            Command::DeleteRight() => _ = self.state.borrow_mut().pop(),
        }
        Ok(())
    }
}

impl Solver {
    pub fn parse_commands(&self, line: &str) -> Result<Vec<Command>, &'static str> {
        let mut commands = vec![];
        for mut cmd in line.split_whitespace() {
            if !cmd.starts_with('[') || !cmd.ends_with(']') {
                return Err("command has wrong format");
            }
            cmd = cmd.trim_matches('[').trim_matches(']');
            match cmd {
                "oct" => commands.push(Command::ConvertOctal()),
                "bksp" => commands.push(Command::DeleteRight()),
                x if x.starts_with('*') => commands.push(Command::Multiply(
                    u128::from_str(x.strip_prefix('*').unwrap())
                        .map_err(|_| "cannot parse multiplier")?,
                )),
                x if x.starts_with('/') => commands.push(Command::Divide(
                    u128::from_str(x.strip_prefix('/').unwrap())
                        .map_err(|_| "cannot parse divisor")?,
                )),
                x if x.contains("->") => {
                    let (a, b) = x.split_once("->").unwrap();
                    if a.len() != 1 || !a.chars().next().unwrap().is_numeric() {
                        return Err("replace source is not a digit");
                    }

                    commands.push(Command::Replace(a.chars().next().unwrap(), b.to_owned()));
                }
                n if n.len() == 1 && n.chars().next().unwrap().is_numeric() => {
                    commands.push(Command::Append(n.chars().next().unwrap()));
                }
                _ => return Err("unknown command"),
            }
        }
        Ok(commands)
    }
}

impl PuzzleProcessor for Solver {
    fn process_part1(&self, mut lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let buttons = self
            .parse_commands(&lines.next().expect("should have (at least) one line"))
            .expect("should parse microwave buttons");
        let microwave = Microwave::new();

        let mut reachable = HashSet::new();
        let mut apply_and_record = |but: &Command| {
            microwave.apply(but).expect("button must apply cleanly");
            _ = reachable.insert(microwave.state().expect("state must be valid"));
            // println!("{:?} {:?}", but, microwave.state());
        };
        for button1 in &buttons {
            if !matches!(button1, Command::Append(_) | Command::Replace('0', _)) {
                // The rest cannot modify the zero state.
                continue;
            }
            for button2 in &buttons {
                for button3 in &buttons {
                    apply_and_record(button1);
                    apply_and_record(button2);
                    apply_and_record(button3);
                    microwave.reset();
                }
            }
        }
        // zero state is also reachable but adds nothing to the sum.
        // println!("{:?}", reachable);

        return vec![reachable.iter().sum()];
    }

    fn process_part2(&self, mut lines: Box<dyn Iterator<Item = String>>) -> Vec<u128> {
        let buttons = self
            .parse_commands(&lines.next().expect("should have (at least) one line"))
            .expect("should parse microwave buttons");
        let microwave = Microwave::new_with_limit(4);

        let mut reachable = HashSet::new();

        // trivial initial solution
        reachable.insert(0);

        // apply all operations as a closure
        loop {
            let before = reachable.len();

            for button in &buttons {
                let mut applied = HashSet::new();
                for number in &reachable {
                    microwave.load_state(number);
                    microwave.apply(button).expect("button must apply cleanly");
                    _ = applied.insert(microwave.state().expect("state must be valid"));
                    // println!("{} {:?} {:?}", number, button, microwave.state());
                }
                reachable.extend(&applied);
                // println!("{:?} {:?} {}", button, applied.len(), reachable.len());
            }

            let after = reachable.len();
            if before == after {
                break;
            }
        }

        return vec![reachable.iter().sum()];
    }
}
