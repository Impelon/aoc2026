mod solvers;
mod utils;

fn main() {
    solvers::day1::process(utils::get_input(1).unwrap());
    solvers::day1::process2(utils::get_input(1).unwrap());
}
