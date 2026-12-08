mod solvers;
mod utils;

fn main() {
    let repo = solvers::SolverRepo::new();
    let day = 8;

    let solver = repo.solver_for(&day);
    println!(
        "part 1: {:?}",
        solver.process_part1(Box::new(utils::get_input(day).unwrap()))
    );
    println!(
        "part 2: {:?}",
        solver.process_part2(Box::new(utils::get_input(day).unwrap()))
    );
}
