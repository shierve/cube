//! Kociemba's two-phase algorithm.
//!
//! Phase 1 brings the cube into the subgroup `H = <U, D, R2, L2, F2, B2>`, where every
//! piece is oriented and the four UD-slice edges are in the slice. Phase 2 solves the
//! cube using only moves from `H`. Both phases are IDA* searches over coordinates,
//! guided by the pruning tables.
//!
//! The search does not stop at the first solution: it keeps trying longer phase-1
//! solutions, since a longer phase 1 often allows a much shorter phase 2, until it
//! finds a solution short enough or runs out of time.

use std::sync::LazyLock;
use std::time::{Duration, Instant};

use crate::algorithm::*;
use crate::cube::*;
use crate::solvers::kociemba::coordinates::*;
use crate::solvers::kociemba::movetables::*;
use crate::solvers::kociemba::pruningtables::*;
use crate::solvers::solver::*;

pub static KOCIEMBA_SOLVER: LazyLock<KociembaSolver> = LazyLock::new(KociembaSolver::new);

/// Every position in `H` can be solved in at most 18 phase-2 moves.
const MAX_PHASE2_LENGTH: usize = 18;

pub struct KociembaSolver {
    move_tables: &'static KociembaMoveTables,
    pruning_tables: &'static KociembaPruningTables,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct P1State {
    corner_orientation: usize,
    edge_orientation: usize,
    ud_slice: usize,
}

impl P1State {
    fn is_solved(&self) -> bool {
        self.corner_orientation == 0 && self.edge_orientation == 0 && self.ud_slice == 0
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct P2State {
    corner_permutation: usize,
    edge_permutation: usize,
    ud_slice: usize,
}

impl P2State {
    fn is_solved(&self) -> bool {
        self.corner_permutation == 0 && self.edge_permutation == 0 && self.ud_slice == 0
    }
}

/// Face of a move index: U=0, R=1, F=2, D=3, L=4, B=5.
fn face_of(m: u8) -> u8 {
    m / 3
}

/// Whether `m` may follow `prev` in a canonical move sequence. The same face is never
/// turned twice in a row, and since opposite faces commute, only one order of each
/// pair is allowed (U before D, R before L, F before B).
fn is_canonical(prev: Option<u8>, m: u8) -> bool {
    match prev {
        None => true,
        Some(p) => face_of(m) != face_of(p) && face_of(m) + 3 != face_of(p),
    }
}

fn face_to_move_base(face: Face) -> MoveBase {
    match face {
        Face::U => MoveBase::U,
        Face::R => MoveBase::R,
        Face::F => MoveBase::F,
        Face::D => MoveBase::D,
        Face::L => MoveBase::L,
        Face::B => MoveBase::B,
    }
}

/// Converts move indexes (absolute faces) into an algorithm for `cube`'s current orientation.
fn to_algorithm(moves: &[u8], cube: &Cube) -> Algorithm {
    let mut alg = Algorithm::new();
    for &m in moves {
        let abs = move_from_index(m);
        let face = cube.face_rel(Face::from_index(face_of(m) as usize));
        alg.add_move(Move::new(face_to_move_base(face), abs.suffix));
    }
    alg
}

impl Default for KociembaSolver {
    fn default() -> Self {
        Self::new()
    }
}

impl KociembaSolver {
    /// Creates a solver. The move and pruning tables are shared by every solver and
    /// are built the first time one is created.
    pub fn new() -> Self {
        KociembaSolver {
            move_tables: &MOVE_TABLES,
            pruning_tables: &PRUNING_TABLES,
        }
    }

    fn p1_h(&self, s: &P1State) -> usize {
        let pt = self.pruning_tables;
        let a = pt.corner_orientation_ud_slice_pt.get(combine_coords(
            s.ud_slice,
            s.corner_orientation,
            UD_SLICE_POSITIONS,
        ));
        let b = pt.edge_orientation_ud_slice_pt.get(combine_coords(
            s.ud_slice,
            s.edge_orientation,
            UD_SLICE_POSITIONS,
        ));
        a.max(b) as usize
    }

    fn p1_move(&self, s: &P1State, m: u8) -> P1State {
        let mt = self.move_tables;
        P1State {
            corner_orientation: mt.corner_orientation_mt.get(s.corner_orientation, m),
            edge_orientation: mt.edge_orientation_mt.get(s.edge_orientation, m),
            ud_slice: mt.ud_slice_mt.get(s.ud_slice, m),
        }
    }

    fn p2_h(&self, s: &P2State) -> usize {
        let pt = self.pruning_tables;
        let a = pt.corner_permutation_ud_slice_pt.get(combine_coords(
            s.ud_slice,
            s.corner_permutation,
            P2_UD_SLICE_PERMUTATIONS,
        ));
        let b = pt.p2_edge_permutation_ud_slice_pt.get(combine_coords(
            s.ud_slice,
            s.edge_permutation,
            P2_UD_SLICE_PERMUTATIONS,
        ));
        a.max(b) as usize
    }

    fn p2_move(&self, s: &P2State, m: u8) -> P2State {
        let mt = self.move_tables;
        P2State {
            corner_permutation: mt.corner_permutation_mt.get(s.corner_permutation, m),
            edge_permutation: mt.p2_edge_permutation_mt.get(s.edge_permutation, m),
            ud_slice: mt.p2_ud_slice_mt.get(s.ud_slice, m),
        }
    }
}

/// State of a single `solve` call.
struct TwoPhaseSearch<'a> {
    solver: &'a KociembaSolver,
    /// The cube to solve, in the standard orientation.
    cube: Cube,
    /// Stop as soon as a solution of at most this length is found.
    target_length: usize,
    deadline: Instant,
    p1_path: Vec<u8>,
    p2_path: Vec<u8>,
    best: Option<(Vec<u8>, Vec<u8>)>,
    done: bool,
}

impl<'a> TwoPhaseSearch<'a> {
    fn best_length(&self) -> usize {
        self.best
            .as_ref()
            .map_or(usize::MAX, |(a, b)| a.len() + b.len())
    }

    /// The time limit only applies once a solution has been found, so that a
    /// solution is always returned.
    fn should_stop(&mut self) -> bool {
        if !self.done && self.best.is_some() && Instant::now() >= self.deadline {
            self.done = true;
        }
        self.done
    }

    fn run(&mut self) {
        let (edges, corners) = get_cube_permutations(&self.cube);
        let start = P1State {
            corner_orientation: corners.orientation_coord(),
            edge_orientation: edges.orientation_coord(),
            ud_slice: edges.ud_slice_coordinate(),
        };
        let mut depth = self.solver.p1_h(&start);
        // A solution found with a phase 1 of length `depth` has at least `depth` moves.
        while depth < self.best_length() && !self.should_stop() {
            self.phase1(start, depth);
            depth += 1;
        }
    }

    fn phase1(&mut self, state: P1State, togo: usize) {
        if togo == 0 {
            // A phase-1 solution ending in a phase-2 move is skipped: without that
            // move it is a shorter phase-1 solution, which was already tried.
            let ends_in_p2_move = self.p1_path.last().is_some_and(|m| P2_MOVES.contains(m));
            if state.is_solved() && !ends_in_p2_move {
                self.start_phase2();
            }
            return;
        }
        let prev = self.p1_path.last().copied();
        for m in P1_MOVES {
            if !is_canonical(prev, m) {
                continue;
            }
            let next = self.solver.p1_move(&state, m);
            if self.solver.p1_h(&next) < togo {
                self.p1_path.push(m);
                self.phase1(next, togo - 1);
                self.p1_path.pop();
            }
            if self.should_stop() {
                return;
            }
        }
    }

    fn start_phase2(&mut self) {
        let p1_len = self.p1_path.len();
        // Only solutions shorter than the best one so far are of interest.
        let max_len = MAX_PHASE2_LENGTH.min(self.best_length().saturating_sub(p1_len + 1));

        // Cheap check with the corner permutation alone, before computing the full state.
        let (_, corners) = get_cube_permutations(&self.cube);
        let mut cp = corners.permutation_coord();
        for &m in &self.p1_path {
            cp = self.solver.move_tables.corner_permutation_mt.get(cp, m);
        }
        if self.solver.pruning_tables.corner_permutation_pt.get(cp) as usize > max_len {
            return;
        }

        let mut cube = self.cube;
        for &m in &self.p1_path {
            cube.apply_move(&move_from_index(m));
        }
        let (edges, corners) = get_cube_permutations(&cube);
        let start = P2State {
            corner_permutation: corners.permutation_coord(),
            edge_permutation: edges.p2_permutation_coordinate(),
            ud_slice: edges.p2_ud_slice_coordinate(),
        };

        for depth in self.solver.p2_h(&start)..=max_len {
            self.p2_path.clear();
            if self.phase2(start, depth) {
                self.best = Some((self.p1_path.clone(), self.p2_path.clone()));
                if self.best_length() <= self.target_length {
                    self.done = true;
                }
                return;
            }
            if self.should_stop() {
                return;
            }
        }
    }

    fn phase2(&mut self, state: P2State, togo: usize) -> bool {
        if togo == 0 {
            return state.is_solved();
        }
        for m in P2_MOVES {
            let allowed = match self.p2_path.last() {
                Some(&prev) => is_canonical(Some(prev), m),
                // Opposite faces are not reordered across the phase boundary: the
                // phase-1 part must end in a quarter turn, which fixes the order.
                None => self
                    .p1_path
                    .last()
                    .is_none_or(|&prev| face_of(prev) != face_of(m)),
            };
            if !allowed {
                continue;
            }
            let next = self.solver.p2_move(&state, m);
            if self.solver.p2_h(&next) < togo {
                self.p2_path.push(m);
                if self.phase2(next, togo - 1) {
                    return true;
                }
                self.p2_path.pop();
            }
            if self.should_stop() {
                return false;
            }
        }
        false
    }
}

impl Solver for KociembaSolver {
    /// Solves `cube` with the two-phase algorithm.
    ///
    /// - `length`: stop as soon as a solution of at most this many moves is found.
    ///   With `None`, keep looking for shorter solutions until the time runs out.
    /// - `max_time_ms`: time limit, 1000 ms by default. The first solution found is
    ///   always returned, even if finding it took longer.
    ///
    /// The solution is given in the cube's current orientation. Returns `None` if
    /// the cube is not solvable.
    fn solve(
        &self,
        cube: &Cube,
        length: Option<usize>,
        max_time_ms: Option<usize>,
    ) -> Option<Solution> {
        if !cube.is_solvable() {
            return None;
        }
        // The pieces are stored by absolute position, so solving in the standard
        // orientation and translating the moves back handles rotated cubes.
        let mut standard = *cube;
        standard.orientation = (Face::U, Face::F);

        let mut search = TwoPhaseSearch {
            solver: self,
            cube: standard,
            target_length: length.unwrap_or(0),
            deadline: Instant::now() + Duration::from_millis(max_time_ms.unwrap_or(1000) as u64),
            p1_path: Vec::new(),
            p2_path: Vec::new(),
            best: None,
            done: false,
        };
        search.run();

        let (p1, p2) = search.best?;
        let mut solution = Solution::new();
        solution.add_phase("Phase 1", &to_algorithm(&p1, cube));
        solution.add_phase("Phase 2", &to_algorithm(&p2, cube));
        Some(solution)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRAMBLES: [&str; 6] = [
        "R U R' L' U' R2 D F B2 R2 F2 L B' U' R2 D' B U2 F D",
        "D' B2 U F2 D' L2 R2 U' R2 D' B2 U2 R2 L' U L2 B' F' U' F L2 R U'",
        "F2 U' B2 D B2 D2 F2 R2 B2 F2 D B2 D L2 U' L' B' F2 D' B D2 L' B2 R2 U2",
        "B2 D' F2 U' B2 F2 D R2 U R2 D2 L2 U' F' L D' R' B U' R2 U' B F'",
        "L2 R2 U' R2 U F2 D' L2 F2 D' B2 U2 B' R D' L' D L U' F R D'",
        "F2 D' F2 L2 D' L2 B2 U2 F2 R2 D F2 R2 U' F' L' B D U2 B' R' U2",
    ];

    fn assert_solves(cube: &Cube, solution: &Solution) {
        let mut c = *cube;
        c.apply_algorithm(&solution.solution);
        assert!(
            c.is_solved(),
            "{} does not solve the cube",
            solution.solution
        );
    }

    #[test]
    fn solves_scrambles() {
        let solver = KociembaSolver::new();
        for scramble in SCRAMBLES {
            let mut cube = Cube::new();
            cube.apply_algorithm(&Algorithm::from_string(scramble));
            let solution = solver.solve(&cube, Some(22), Some(1000)).unwrap();
            assert_solves(&cube, &solution);
        }
    }

    #[test]
    fn solves_random_cubes() {
        let solver = KociembaSolver::new();
        for _ in 0..50 {
            let cube = Cube::random();
            let solution = solver.solve(&cube, Some(24), Some(200)).unwrap();
            assert_solves(&cube, &solution);
        }
    }

    #[test]
    fn solved_cube_needs_no_moves() {
        let solution = KociembaSolver::new()
            .solve(&Cube::new(), None, Some(100))
            .unwrap();
        assert!(solution.solution.moves.is_empty());
    }

    #[test]
    fn unsolvable_cube_has_no_solution() {
        let mut cube = Cube::new();
        cube.edges[0].oriented = false;
        assert!(KociembaSolver::new()
            .solve(&cube, None, Some(100))
            .is_none());
    }

    #[test]
    fn finds_short_solutions() {
        // The search must not lose solutions: short scrambles must be undone optimally.
        let solver = KociembaSolver::new();
        for scramble in ["U R U' R'", "R U F", "F2 D' L B2 U R'", "R L U2 F' B D2"] {
            let mut cube = Cube::new();
            let alg = Algorithm::from_string(scramble);
            cube.apply_algorithm(&alg);
            let solution = solver
                .solve(&cube, Some(alg.moves.len()), Some(10_000))
                .unwrap();
            assert_solves(&cube, &solution);
            assert_eq!(solution.solution.moves.len(), alg.moves.len(), "{scramble}");
        }
    }

    #[test]
    fn solves_rotated_cubes() {
        // Regression: rotations and slice moves change the cube's orientation, which
        // used to give wrong solutions and could take minutes.
        let solver = KociembaSolver::new();
        for scramble in [
            "R U F x",
            "R U F M",
            "R U F y2 L",
            "R U F S E",
            "x y R U2 z' F' B",
        ] {
            let mut cube = Cube::new();
            cube.apply_algorithm(&Algorithm::from_string(scramble));
            let start = Instant::now();
            let solution = solver.solve(&cube, Some(20), Some(500)).unwrap();
            assert!(
                start.elapsed() < Duration::from_secs(2),
                "{scramble} took {:?}",
                start.elapsed()
            );
            assert_solves(&cube, &solution);
        }
    }

    #[test]
    fn respects_time_limit() {
        // Regression: the time limit used to be exceeded by several times.
        let solver = KociembaSolver::new();
        LazyLock::force(&PRUNING_TABLES);
        for _ in 0..20 {
            let cube = Cube::random();
            let start = Instant::now();
            let solution = solver.solve(&cube, None, Some(50)).unwrap();
            let elapsed = start.elapsed();
            assert!(elapsed < Duration::from_millis(100), "took {elapsed:?}");
            assert_solves(&cube, &solution);
        }
    }
}
