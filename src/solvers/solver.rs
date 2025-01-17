use crate::utils::*;
use crate::algorithm::*;
use crate::cube::*;

#[derive(Debug, Clone)]
pub struct Solution {
    pub solution: Algorithm,
    pub algorithms: Vec<Algorithm>, // Solution split in phases
    pub notes: Vec<String>, // Notes for each phase
}

impl Solution {
    pub fn new() -> Self {
        Solution {
            solution: Algorithm::new(),
            algorithms: Vec::new(),
            notes: Vec::new(),
        }
    }

    pub fn add_move(&mut self, m: Move) {
        self.solution.add_move(m);
        self.algorithms.last_mut().unwrap().add_move(m);
    }

    pub fn new_phase(&mut self, note: &str) {
        self.notes.push(note.to_string());
        self.algorithms.push(Algorithm::new());
    }

    pub fn add_phase(&mut self, note: &str, algorithm: &Algorithm) {
        self.notes.push(note.to_string());
        self.algorithms.push(algorithm.clone());
        self.solution = self.solution.concat(algorithm);
    }

    pub fn to_string(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("Solution: {}\n", self.solution.to_string()));
        for (i, a) in self.algorithms.iter().enumerate() {
            s.push_str(&format!("{}\n", self.notes[i]));
            s.push_str(&a.to_string());
            s.push_str("\n");
        }
        return s;
    }

}

pub trait Solver {
    // length: If a solution is found of length <= length, the search stops
    // max_time_ms: Maximum time in milliseconds to search for a solution
    // The solution could be > length if the max_time is reached before finding a solution of length <= length
    fn solve(&self, cube: &Cube, length: Option<usize>, max_time_ms: Option<usize>) -> Solution;
}
