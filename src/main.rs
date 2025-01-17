mod utils;
mod cube;
mod algorithm;
mod solvers;
mod scramblers;
use std::time::Instant;
use crate::cube::*;
use crate::algorithm::*;
use crate::solvers::kociemba::solver::*;
use crate::solvers::solver::*;
use crate::scramblers::kociemba::*;
use crate::scramblers::scrambler::*;

fn main() {
    let mut c = Cube::new();
    // t_perm(&mut c);
    // c.l();
    // let c = Cube::from_string("YYGWBRBGWORYYBWWOOOYWOYOYOGRBRRBRGWRWGGBOBWWBRGRBOYGGY".to_owned(), Cube::STANDARD_COLOR_SCHEME);
    // let cube = Cube::from_string("GWRBRRBRRRBOYGGRGYWWWGGBOBBGWBRBGYYWWOYOYOOYGWOORYYBWO", Cube::STANDARD_COLOR_SCHEME);
    // let cube = Cube::from_string("GWRBRRBRG RBOYGGRGR WWWGGBOBW GWBRBGYYG WOYOYOOYW WOORYYBWW".to_owned(), Cube::STANDARD_COLOR_SCHEME);
    // println!("{}", cube.to_string());
    // println!("{}", cube.debug());

    // c.apply_algorithm(&Algorithm::from_string("(R U R' U') (R' F R2 U') R' U' (R U R' F')")); // T perm
    c.apply_algorithm(&Algorithm::from_string("R U R' L' U' R2 D F B2 R2 F2 L B' U' R2 D' B U2 F D"));
    let solver = KociembaSolver::new();
    let start_time = Instant::now();
    let solution = solver.solve(&c, Some(20), Some(500));
    println!("Elapsed: {:?}ms", start_time.elapsed().as_millis());
    println!("Solution length: {}", solution.solution.moves.len());
    println!("{}", solution.to_string());

    let c = Cube::random();
    println!("Random Cube: {}", c.to_string());
    let sol = solver.solve(&c, Some(20), Some(500));
    println!("Solution length: {}", sol.solution.moves.len());
    println!("{}", sol.to_string());

    let scrambler = KociembaScrambler::new();
    let scramble = scrambler.generate_scramble(Some(23), Some(1000));
    println!("Scramble: {}", scramble.to_string());
}
