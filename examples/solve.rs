//! Solves the scramble given on the command line.
//!
//! Run with `cargo run --release --example solve -- "R U R' U' F2 D L2 B'"`.

use cube::solvers::kociemba::solver::KociembaSolver;
use cube::solvers::solver::Solver;
use cube::{Algorithm, Cube};

fn main() {
    let scramble = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: solve \"<scramble>\"");
        std::process::exit(1);
    });
    let scramble: Algorithm = scramble.parse().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    let mut cube = Cube::new();
    cube.apply_algorithm(&scramble);
    // Stop at the first solution no longer than the scramble (or 20 moves, which is
    // enough for any position), or after one second.
    let target = scramble.moves.len().min(20);
    let solution = KociembaSolver::new()
        .solve(&cube, Some(target), Some(1000))
        .expect("a scrambled cube is always solvable");
    print!("{solution}");
}
