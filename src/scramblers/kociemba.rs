use crate::algorithm::*;
use crate::cube::*;
use crate::scramblers::scrambler::*;
use crate::solvers::kociemba::solver::*;
use crate::solvers::solver::*;

pub struct KociembaScrambler {}

impl KociembaScrambler {
    pub fn new() -> Self {
        KociembaScrambler {}
    }

    fn get_scramble(&self, length: Option<usize>, max_time_ms: Option<usize>) -> Algorithm {
        let cube = Cube::random();
        let alg = KOCIEMBA_SOLVER
            .solve(&cube, length, max_time_ms)
            .expect("random cubes are solvable");
        alg.solution.reverse()
    }
}

impl Default for KociembaScrambler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scrambler for KociembaScrambler {
    fn generate_scramble(&self, length: Option<usize>, max_time_ms: Option<usize>) -> Algorithm {
        self.get_scramble(length, max_time_ms)
    }
    fn scramble(&self, cube: &mut Cube, max_time_ms: Option<usize>) {
        let scramble = self.generate_scramble(Some(25), max_time_ms);
        cube.apply_algorithm(&scramble);
    }
}
