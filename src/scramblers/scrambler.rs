use crate::algorithm::*;
use crate::cube::*;

pub trait Scrambler {
    // returns a scramble of max length n in max_time_ms milliseconds
    fn generate_scramble(&self, length: Option<usize>, max_time_ms: Option<usize>) -> Algorithm;
    // scrambles the cube in max_time_ms milliseconds
    fn scramble(&self, cube: &mut Cube, max_time_ms: Option<usize>);
}
