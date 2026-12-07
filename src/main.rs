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
    // generateScrambles(10);
    // randomSolution();
    benchmark();
}

// Generate n scrambles and print them
fn generateScrambles(n: usize) {
    let scrambler = KociembaScrambler::new();
    for i in 0..n {
        let scramble = scrambler.generate_scramble(Some(22), Some(1000));
        println!("Scramble {}: {}", i+1, scramble.to_string());
    }
}

fn randomSolution() {
    let solver = KociembaSolver::new();
    let c = Cube::random();
    println!("Random Cube: {}", c.to_string());
    let sol = solver.solve(&c, Some(20), Some(500)).expect("random cubes are solvable");
    println!("Solution length: {}", sol.solution.moves.len());
    println!("{}", sol.to_string());
}

fn benchmark() {
    let solver = KociembaSolver::new();
    let scrambles = vec![
        "R U R' L' U' R2 D F B2 R2 F2 L B' U' R2 D' B U2 F D",
        "D' B2 U F2 D' L2 R2 U' R2 D' B2 U2 R2 L' U L2 B' F' U' F L2 R U'",
        "F2 U' B2 D B2 D2 F2 R2 B2 F2 D B2 D L2 U' L' B' F2 D' B D2 L' B2 R2 U2",
        "B2 D' F2 U' B2 F2 D R2 U R2 D2 L2 U' F' L D' R' B U' R2 U' B F'",
        "L2 R2 U' R2 U F2 D' L2 F2 D' B2 U2 B' R D' L' D L U' F R D'",
        "F2 D' F2 L2 D' L2 B2 U2 F2 R2 D F2 R2 U' F' L' B D U2 B' R' U2"
        ];
    let mut times = Vec::new();
        
    for scr in scrambles {
        println!("----------------------------------------");
        let mut c = Cube::new();
        c.apply_algorithm(&Algorithm::from_string(scr));
        println!("Scramble: {}", scr);
        let start_time = Instant::now();
        let solution = solver.solve(&c, Some(21), Some(10000)).expect("scrambles are solvable");
        println!("Solution time: {:?}ms", start_time.elapsed().as_millis());
        println!("Solution length: {}", solution.solution.moves.len());
        println!("Solution: {}", solution.solution.to_string());
        times.push(start_time.elapsed().as_millis());
    }
    println!("Average time: {:?}ms", times.iter().sum::<u128>() / times.len() as u128);
}

fn cubeInput() {
    // let cube = Cube::from_string("GWRBRRBRG RBOYGGRGR WWWGGBOBW GWBRBGYYG WOYOYOOYW WOORYYBWW".to_owned(), Cube::STANDARD_COLOR_SCHEME);
    // println!("{}", cube.to_string());
    // println!("{}", cube.debug());

    // c.apply_algorithm(&Algorithm::from_string("(R U R' U') (R' F R2 U') R' U' (R U R' F')")); // T perm
}
