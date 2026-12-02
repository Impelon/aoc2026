mod solvers;
mod utils;

fn main() {
    let repo = solvers::SolverRepo::new();
    let day = 1;

    let solver = repo.solver_for(&day);
    solver.process_part1(Box::new(utils::get_input(day).unwrap()));
    solver.process_part2(Box::new(utils::get_input(day).unwrap()));
}
