use std::sync::LazyLock;
use std::time::Instant;
use std::hash::Hash;
use crate::solvers::kociemba::coordinates::*;
use crate::solvers::kociemba::movetables::*;
use crate::solvers::kociemba::pruningtables::*;
use crate::solvers::kociemba::search::*;
use crate::cube::*;
use crate::algorithm::*;
use crate::solvers::solver::*;

pub static KOCIEMBA_SOLVER: LazyLock<KociembaSolver> = LazyLock::new(|| KociembaSolver::new());

pub struct KociembaSolver {
    move_tables: KociembaMoveTables,
    pruning_tables: KociembaPruningTables,
}

#[derive(Clone, PartialEq, Debug, Hash, Eq)]
pub struct P1State {
    corner_orientation_coord: usize,
    edge_orientation_coord: usize,
    ud_slice_coord: usize,
}

#[derive(Clone, PartialEq, Debug, Hash, Eq)]
pub struct P2State {
    corner_permutation_coord: usize,
    p2_edge_permutation_coord: usize,
    p2_ud_slice_coord: usize,
}

fn alg_from_move_indexes(moves: Vec<u32>) -> Algorithm {
    let mut alg = Algorithm::new();
    for m in moves {
        alg.add_move(move_from_index(m as u8));
    }
    return alg;
}

pub fn face_from_index(index: u8) -> Face {
    return match index {
        0..=2 => Face::U,
        3..=5 => Face::R,
        6..=8 => Face::F,
        9..=11 => Face::D,
        12..=14 => Face::L,
        15..=17 => Face::B,
        _ => Face::U,
    };
}

impl KociembaSolver {
    pub fn new() -> Self {
        return KociembaSolver {
            move_tables: (&*MOVE_TABLES).clone(),
            pruning_tables: (&*PRUNING_TABLES).clone(),
        };
    }

    fn p1_h(&self, state: &P1State) -> u32 {
        let lb1 = self.pruning_tables.corner_orientation_ud_slice_pt.get(combine_coords(state.ud_slice_coord, state.corner_orientation_coord, 495));
        let lb2 = self.pruning_tables.edge_orientation_ud_slice_pt.get(combine_coords(state.ud_slice_coord, state.edge_orientation_coord, 495));
        return std::cmp::max(lb1 as u32, lb2 as u32);
    }

    fn p1_next(&self, state: &P1State, last_move: Option<u32>) -> Vec<Option<P1State>> {
            let mut states = Vec::new();
            for i in 0..18 {
                if last_move.is_some() {
                    if face_from_index(last_move.unwrap() as u8) == face_from_index(i as u8) {
                        states.push(None);
                        continue;
                    }
                }
                let mut next = state.clone();
                next.corner_orientation_coord = self.move_tables.corner_orientation_mt.get(state.corner_orientation_coord, i as u8);
                next.edge_orientation_coord = self.move_tables.edge_orientation_mt.get(state.edge_orientation_coord, i as u8);
                next.ud_slice_coord = self.move_tables.ud_slice_mt.get(state.ud_slice_coord, i as u8);
                states.push(Some(next));
            }
            return states;
    }

    fn p2_h(&self, state: &P2State) -> u32 { //TODO: combine
        let lb1 = self.pruning_tables.corner_permutation_ud_slice_pt.get(combine_coords(state.p2_ud_slice_coord, state.corner_permutation_coord, 24));
        let lb2 = self.pruning_tables.p2_edge_permutation_ud_slice_pt.get(combine_coords(state.p2_ud_slice_coord, state.p2_edge_permutation_coord, 24));
        return std::cmp::max(lb1 as u32, lb2 as u32);
    }

    fn p2_next(&self, state: &P2State, last_move: Option<u32>) -> Vec<Option<P2State>> {
        let mut states = Vec::new();
        for i in 0..18 {
            if last_move.is_some() {
                if face_from_index(last_move.unwrap() as u8) == face_from_index(i as u8) {
                        states.push(None);
                    continue;
                }
            }
            if !P2_MOVES.contains(&(i as u8)) { states.push(None) } // Only P2 moves
            else {
                let mut next = state.clone();
                next.corner_permutation_coord = self.move_tables.corner_permutation_mt.get(state.corner_permutation_coord, i as u8);
                next.p2_edge_permutation_coord = self.move_tables.p2_edge_permutation_mt.get(state.p2_edge_permutation_coord, i as u8);
                next.p2_ud_slice_coord = self.move_tables.p2_ud_slice_mt.get(state.p2_ud_slice_coord, i as u8);
                states.push(Some(next));
            }
        }
        return states;
    }

    fn phase_one_solve(&self, edge_perm: &EdgePermutation, corner_perm: &CornerPermutation) -> Algorithm {
        let start = P1State {
            corner_orientation_coord: corner_perm.orientation_coord(),
            edge_orientation_coord: edge_perm.orientation_coord(),
            ud_slice_coord: edge_perm.ud_slice_coordinate(),
        };
        let goal = P1State {
            corner_orientation_coord: 0,
            edge_orientation_coord: 0,
            ud_slice_coord: 0,
        };
        let h = |state: &P1State| -> u32 {
            return self.p1_h(state);
        };
        let next_states = |state: &P1State, last_move: Option<u32>| -> Vec<Option<P1State>> {
            return self.p1_next(state, last_move);
        };

        let mut search = Search::new(start, goal, Box::new(h), Box::new(next_states));
        let sol = search.search(12, None);

        if sol.is_none() {
            return Algorithm::new();
        }
        return alg_from_move_indexes(sol.unwrap());
    }

    fn phase_one_solve_length(&self, edge_perm: &EdgePermutation, corner_perm: &CornerPermutation, length: u32) -> Vec<Algorithm> {
        let start = P1State {
            corner_orientation_coord: corner_perm.orientation_coord(),
            edge_orientation_coord: edge_perm.orientation_coord(),
            ud_slice_coord: edge_perm.ud_slice_coordinate(),
        };
        let goal = P1State {
            corner_orientation_coord: 0,
            edge_orientation_coord: 0,
            ud_slice_coord: 0,
        };
        let h = |state: &P1State| -> u32 {
            return self.p1_h(state);
        };
        let next_states = |state: &P1State, last_move: Option<u32>| -> Vec<Option<P1State>> {
            return self.p1_next(state, last_move);
        };

        let mut search = Search::new(start, goal, Box::new(h), Box::new(next_states));
        let sols = search.search_all(length);

        let mut algs = Vec::new();
        for sol in sols {
            // skip if it finishes with a p2 move:
            if sol.len() > 0 && P2_MOVES.contains(&(sol[sol.len()-1] as u8)) { continue; }
            algs.push(alg_from_move_indexes(sol));
        }
        return algs;
    }

    fn phase_two_solve(&self, cube: &mut Cube, max_length: u32, phase_one_solution: &Algorithm, initial_c_perm_coord: &usize) -> Algorithm {
        
        // Get corner perm -> prune by max_length
        let mut c_perm_coord = initial_c_perm_coord.clone();
        for mv in phase_one_solution.moves.iter() {
            c_perm_coord = self.move_tables.corner_permutation_mt.get(c_perm_coord, move_index(mv) as u8);
        } 
        if self.pruning_tables.corner_permutation_pt.get(c_perm_coord) > max_length as u8 {
            return Algorithm::new();
        }
        
        cube.apply_algorithm(phase_one_solution); // TODO: more efficient way to get edge_perm and p2_ud_slice coords
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);

        let start = P2State {
            corner_permutation_coord: corner_perm.permutation_coord(),
            p2_edge_permutation_coord: edge_perm.p2_permutation_coordinate(),
            p2_ud_slice_coord: edge_perm.p2_ud_slice_coordinate(),
        };
        let goal = P2State {
            corner_permutation_coord: 0,
            p2_edge_permutation_coord: 0,
            p2_ud_slice_coord: 0,
        };
        let h = |state: &P2State| -> u32 { return self.p2_h(state) };
        let next_states = |state: &P2State, last_move: Option<u32>| -> Vec<Option<P2State>> {
            return self.p2_next(state, last_move);
        };
        let mut search = Search::new(start, goal, Box::new(h), Box::new(next_states));
        let last_move = if phase_one_solution.moves.len() > 0 {
            Some(move_index(&phase_one_solution.moves[phase_one_solution.moves.len()-1]) as u32)
        } else { None };
        let sol = search.search(max_length, last_move);

        if sol.is_none() { return Algorithm::new(); }
        return alg_from_move_indexes(sol.unwrap());
    }

    fn search(&self, cube: &Cube, length: usize, max_time_ms: usize) -> Solution{
        let start_time = Instant::now();
        let time_limit = std::time::Duration::from_millis(max_time_ms as u64);

        let mut sol = Solution::new();
        let mut c = cube.clone();
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        let p1_sol = self.phase_one_solve(&edge_perm, &corner_perm);
        let p2_sol = self.phase_two_solve(&mut c, 18, &p1_sol, &corner_perm.permutation_coord());
        let mut min_length = p1_sol.moves.len() + p2_sol.moves.len();
        let mut besta1 = p1_sol;
        let mut besta2 = p2_sol;
        if min_length <= length {
            sol.add_phase("Phase 1", &besta1);
            sol.add_phase("Phase 2", &besta2);
            return sol;
        } else {
            // min_length = length+1; // makes it faster to find sol of length <= length, but won't return intermediate solutions if it runs out of time
        }

        let max_p1 = std::cmp::min((besta1.moves.len())+5, 13);

        for i in (besta1.moves.len())..max_p1 {
            if i >= min_length { break; }
            if besta1.moves.len() + besta2.moves.len() <= length { break; }
            if start_time.elapsed() >= time_limit { break; }
            let algs = self.phase_one_solve_length(&edge_perm, &corner_perm, i as u32); // TODO: start from the already found solution?
            for a in algs {
                if besta1.moves.len() + besta2.moves.len() <= length { break; }
                if start_time.elapsed() >= time_limit { break; }
                if a == besta1 { continue; }
                let mut c2 = cube.clone();
                if (min_length as i32) - (a.moves.len() as i32) - 1 < 0 { continue; }
                let max_length = std::cmp::min(min_length - a.moves.len() - 1, 18);
                let a2 = self.phase_two_solve(&mut c2, max_length as u32, &a, &corner_perm.permutation_coord());
                if a2.moves.len() > 0 {
                    let l = a.moves.len() + a2.moves.len();
                    // if l < min_length { // redundant check
                        min_length = l;
                        besta1 = a;
                        besta2 = a2;
                    // }
                }
            }
        }
        
        let mut sol = Solution::new();
        sol.add_phase("Phase 1", &besta1);
        sol.add_phase("Phase 2", &besta2);
        return sol;
    }
}
    
impl Solver for KociembaSolver {
    fn solve(&self, cube: &Cube, length: Option<usize>, max_time_ms: Option<usize>) -> Solution {
        let length = length.unwrap_or(0);
        let max_time_ms = max_time_ms.unwrap_or(1000);
        return self.search(cube, length, max_time_ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phase_one_solve() {
        let solver = KociembaSolver::new();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' U'"));
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        let alg = solver.phase_one_solve(&edge_perm, &corner_perm);
        // assert phase 1 coordinates are 0 after applying the solution
        cube.apply_algorithm(&alg);
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        assert_eq!(edge_perm.orientation_coord(), 0);
        assert_eq!(corner_perm.orientation_coord(), 0);
        assert_eq!(edge_perm.ud_slice_coordinate(), 0);
    }

    #[test]
    fn test_phase_one_solves() {
        let solver = KociembaSolver::new();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' U'"));
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        let alg = solver.phase_one_solve(&edge_perm, &corner_perm);
        let algs = solver.phase_one_solve_length(&edge_perm,&corner_perm, alg.moves.len() as u32);
        for a in algs {
            let mut cube2 = cube.clone();
            cube2.apply_algorithm(&a);
            let (edge_perm, corner_perm) = get_cube_permutations(&cube2);
            assert_eq!(edge_perm.orientation_coord(), 0);
            assert_eq!(corner_perm.orientation_coord(), 0);
            assert_eq!(edge_perm.ud_slice_coordinate(), 0);
            println!("- P1 solution: {}", a.to_string());
        }
    }

    #[test]
    fn test_phase_one_solve_2() {
        let solver = KociembaSolver::new();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' U' F B2 R2 M2 S"));
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        let alg = solver.phase_one_solve(&edge_perm, &corner_perm);
        println!("P1 solution: {}", alg.to_string());
        // assert phase 1 coordinates are 0 after applying the solution
        cube.orientation = (Face::U, Face::F); // TODO: function to transform an algorithm from abs orientation to current orientation / to execute abs algorithm
        cube.apply_algorithm(&alg);
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        assert_eq!(edge_perm.orientation_coord(), 0);
        assert_eq!(corner_perm.orientation_coord(), 0);
        assert_eq!(edge_perm.ud_slice_coordinate(), 0);
    }

    #[test]
    fn test_phase_two_solve() {
        // P1
        let solver = KociembaSolver::new();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' L' U' R2 D F B2 R2 F2 L B' U' R2 D' B U2 F D2 F"));
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        let alg = solver.phase_one_solve(&edge_perm, &corner_perm);
        println!("P1 solution: {}", alg.to_string());
        // P2
        let mut c2 = cube.clone();
        let alg2 = solver.phase_two_solve(&mut c2, 18, &alg, &corner_perm.permutation_coord());
        println!("P2 solution: {}", alg2.to_string());
        // assert phase 2 coordinates are 0 after applying the solution
        cube.apply_algorithm(&alg);
        cube.apply_algorithm(&alg2);
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        assert_eq!(corner_perm.permutation_coord(), 0);
        assert_eq!(edge_perm.p2_permutation_coordinate(), 0);
        assert_eq!(edge_perm.p2_ud_slice_coordinate(), 0);
        assert!(cube.is_solved(), "Cube is not solved after applying P2 solution");
    }

    #[test]
    fn test_solve() {
        let solver = KociembaSolver::new();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' L' U' R2 D F B2 R2 F2 L B' U' R2 D' B U2 F D"));
        let sol = solver.solve(&cube, Some(20), Some(1000));
        println!("Solution P1: {}", sol.algorithms[0].to_string());
        println!("Solution (1s): {}", sol.solution.to_string());
        println!("Solution length: {}", sol.solution.moves.len());
        assert!(sol.solution.moves.len() <= 23, "Solution length should be <= 23 in 1s");
        cube.apply_algorithm(&sol.solution);
        assert!(cube.is_solved(), "Cube is not solved after applying solution");
    }

    #[test]
    fn test_solve_2() {
        let solver = KociembaSolver::new();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("U R U' R'"));
        let sol = solver.search(&cube, 4, 3000);
        cube.apply_algorithm(&sol.solution);
        assert!(cube.is_solved(), "Cube is not solved after applying solution");
        println!("Solution (4): {}", sol.solution.to_string());
        assert!(sol.solution.moves.len() == 4, "Solution length should be 4");
    }
}
