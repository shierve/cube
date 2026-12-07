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
    /// Solves `cube`, or returns `None` if it cannot be solved.
    ///
    /// - `length`: the search stops as soon as a solution of at most this length is found.
    /// - `max_time_ms`: maximum time to search for a solution. If it runs out, the best
    ///   solution found so far is returned, which may be longer than `length`.
    fn solve(&self, cube: &Cube, length: Option<usize>, max_time_ms: Option<usize>) -> Option<Solution>;
}
