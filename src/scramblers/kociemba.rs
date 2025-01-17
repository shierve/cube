use std::time::Instant;
use rand::Rng;
use crate::scramblers::scrambler::*;
use crate::solvers::kociemba::solver::*;
use crate::cube::*;
use crate::algorithm::*;
use crate::solvers::solver::*;

pub struct KociembaScrambler {
}

impl KociembaScrambler {
    pub fn new() -> Self {
        return KociembaScrambler {
        };
    }

    fn get_scramble(&self, length: Option<usize>, max_time_ms: Option<usize>) -> Algorithm {
        let cube = Cube::random();
        let alg = (&*KOCIEMBA_SOLVER).solve(&cube, length, max_time_ms);
        return alg.solution.reverse();
    }
}

impl Scrambler for KociembaScrambler {
    fn generate_scramble(&self, length: Option<usize>, max_time_ms: Option<usize>) -> Algorithm {
        return self.get_scramble(length, max_time_ms);
    }
    fn scramble(&self, cube: &mut Cube, max_time_ms: Option<usize>) {
        let scramble = self.generate_scramble(Some(25), max_time_ms);
        cube.apply_algorithm(&scramble);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_get_scramble() {
    // }
}
