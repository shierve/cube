//! Benchmarks the Kociemba solver on a fixed set of scrambles.

use std::time::Instant;

use cube::solvers::kociemba::solver::KociembaSolver;
use cube::solvers::solver::Solver;
use cube::{Algorithm, Cube};

const SCRAMBLES: [&str; 6] = [
    "R U R' L' U' R2 D F B2 R2 F2 L B' U' R2 D' B U2 F D",
    "D' B2 U F2 D' L2 R2 U' R2 D' B2 U2 R2 L' U L2 B' F' U' F L2 R U'",
    "F2 U' B2 D B2 D2 F2 R2 B2 F2 D B2 D L2 U' L' B' F2 D' B D2 L' B2 R2 U2",
    "B2 D' F2 U' B2 F2 D R2 U R2 D2 L2 U' F' L D' R' B U' R2 U' B F'",
    "L2 R2 U' R2 U F2 D' L2 F2 D' B2 U2 B' R D' L' D L U' F R D'",
    "F2 D' F2 L2 D' L2 B2 U2 F2 R2 D F2 R2 U' F' L' B D U2 B' R' U2",
];

/// Stop at the first solution of at most this many moves.
const TARGET_LENGTH: usize = 20;
const TIME_LIMIT_MS: usize = 10_000;

fn main() {
    let start = Instant::now();
    let solver = KociembaSolver::new();
    println!("Built lookup tables in {} ms", start.elapsed().as_millis());

    let mut total_ms = 0;
    for scramble in SCRAMBLES {
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string(scramble));

        let start = Instant::now();
        let solution = solver
            .solve(&cube, Some(TARGET_LENGTH), Some(TIME_LIMIT_MS))
            .expect("scrambles are solvable");
        let elapsed = start.elapsed().as_millis();
        total_ms += elapsed;

        println!("Scramble: {scramble}");
        println!(
            "Solution: {} ({} moves, {elapsed} ms)\n",
            solution.solution,
            solution.solution.moves.len()
        );
    }
    println!("Average time: {} ms", total_ms / SCRAMBLES.len() as u128);
}
