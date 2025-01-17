use std::time::Instant;
use crate::solvers::kociemba::coordinates::*;
use crate::solvers::kociemba::movetables::*;
use crate::solvers::kociemba::pruningtables::*;
use crate::solvers::kociemba::search::*;
use crate::cube::*;
use crate::algorithm::*;
use crate::solvers::solver::*;

// Phase 2 moves constant
const P1_MOVES: [u8; 18] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];
const P2_MOVES: [u8; 10] = [0, 1, 2, 4, 7, 9, 10, 11, 13, 16];

fn combine_coords(c1: usize, c2: usize, s1: usize) -> usize{
    return c2 * s1 + c1;
}

fn uncombine_coords(coord: usize, s1: usize) -> (usize, usize) {
    return (coord % s1, coord / s1);
}

pub struct KociembaSolver {
    // TODO: combine pruning tables? Maybe 2 of them for each phase?
    // Phase 1
    corner_orientation_mt:  MoveTable<2187>,
    edge_orientation_mt:    MoveTable<2048>,
    ud_slice_mt:            MoveTable<495>,
    // p1_pt:                  PruningTable<{2187 * 2048 * 495}>,
    corner_orientation_pt:  PruningTable<{2187 * 495}>,
    edge_orientation_pt:    PruningTable<{2048 * 495}>,
    // ud_slice_pt:            PruningTable<495>,
    // Phase 2
    corner_permutation_mt:  MoveTable<40320>,
    p2_edge_permutation_mt: MoveTable<40320>,
    p2_ud_slice_mt:         MoveTable<24>,
    // p2_pt:                  PruningTable<{40320 * 40320 * 24}>,
    corner_permutation_pt:  PruningTable<{40320 * 24}>,
    p2_edge_permutation_pt: PruningTable<{40320 * 24}>,
    // p2_ud_slice_pt:         PruningTable<24>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct P1State {
    corner_orientation_coord: usize,
    edge_orientation_coord: usize,
    ud_slice_coord: usize,
}

#[derive(Clone, PartialEq, Debug)]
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

impl KociembaSolver {
    pub fn new() -> Self {
        // 1. Generate move tables
        // Phase 1
        let corner_orientation_mt: MoveTable<2187> = MoveTable::generate(
            |cube: &Cube| -> usize {
                return get_cube_permutations(cube).1.orientation_coord();
            },
            |cube: &mut Cube, coord: usize| {
                corner_orientation_coord_rev(cube, coord);
            }
        );
        let edge_orientation_mt: MoveTable<2048> = MoveTable::generate(
            |cube: &Cube| -> usize {
                return get_cube_permutations(cube).0.orientation_coord();
            },
            |cube: &mut Cube, coord: usize| {
                edge_orientation_coord_rev(cube, coord);
            }
        );
        let ud_slice_mt: MoveTable<495> = MoveTable::generate(
            |cube: &Cube| -> usize {
                return get_cube_permutations(cube).0.ud_slice_coordinate();
            },
            |cube: &mut Cube, coord: usize| {
                ud_slice_coord_rev(cube, coord);
            }
        );
        // Phase 2
        let corner_permutation_mt: MoveTable<40320> = MoveTable::generate(
            |cube: &Cube| -> usize {
                return get_cube_permutations(cube).1.permutation_coord();
            },
            |cube: &mut Cube, coord: usize| {
                corner_permutation_coord_rev(cube, coord);
            }
        );
        let p2_edge_permutation_mt: MoveTable<40320> = MoveTable::generate(
            |cube: &Cube| -> usize {
                return get_cube_permutations(cube).0.p2_permutation_coordinate();
            },
            |cube: &mut Cube, coord: usize| {
                p2_edge_permutation_coord_rev(cube, coord);
            }
        );
        let p2_ud_slice_mt: MoveTable<24> = MoveTable::generate(
            |cube: &Cube| -> usize {
                return get_cube_permutations(cube).0.p2_ud_slice_coordinate();
            },
            |cube: &mut Cube, coord: usize| {
                p2_ud_slice_coord_rev(cube, coord);
            }
        );

        // 2. Generate pruning tables
        // Phase 1
        let corner_orientation_pt: PruningTable<{2187 * 495}> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, 495);
                let corner_coord = corner_orientation_mt.get(c2, mindex as u8);
                let ud_coord = ud_slice_mt.get(c1, mindex as u8);
                return combine_coords(ud_coord, corner_coord, 495);
            },
            P1_MOVES.to_vec(),
        );
        let edge_orientation_pt: PruningTable<{2048 * 495}> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, 495);
                let edge_coord = edge_orientation_mt.get(c2, mindex as u8);
                let ud_coord = ud_slice_mt.get(c1, mindex as u8);
                return combine_coords(ud_coord, edge_coord, 495);
            },
            P1_MOVES.to_vec(),
        );
        let corner_permutation_pt: PruningTable<{40320 * 24}> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, 24);
                let corner_coord = corner_permutation_mt.get(c2, mindex as u8);
                let ud_coord = p2_ud_slice_mt.get(c1, mindex as u8);
                return combine_coords(ud_coord, corner_coord, 24);
            },
            P2_MOVES.to_vec(),
        );
        let p2_edge_permutation_pt: PruningTable<{40320 * 24}> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, 24);
                let edge_coord = p2_edge_permutation_mt.get(c2, mindex as u8);
                let ud_coord = p2_ud_slice_mt.get(c1, mindex as u8);
                return combine_coords(ud_coord, edge_coord, 24);
            },
            P2_MOVES.to_vec(),
        );

        KociembaSolver {
            corner_orientation_mt,
            edge_orientation_mt,
            ud_slice_mt,
            corner_orientation_pt,
            edge_orientation_pt,
            corner_permutation_mt,
            p2_edge_permutation_mt,
            p2_ud_slice_mt,
            corner_permutation_pt,
            p2_edge_permutation_pt,
        }
    }

    fn p1_h(&self, state: &P1State) -> u32 {
        let lb1 = self.corner_orientation_pt.get(combine_coords(state.ud_slice_coord, state.corner_orientation_coord, 495));
        let lb2 = self.edge_orientation_pt.get(combine_coords(state.ud_slice_coord, state.edge_orientation_coord, 495));
        return std::cmp::max(lb1 as u32, lb2 as u32);
    }

    fn p1_next(&self, state: &P1State, last_move: Option<u32>) -> Vec<Option<P1State>> {
            let mut states = Vec::new();
            for i in 0..18 {
                if last_move.is_some() {
                    if move_from_index(last_move.unwrap() as u8).base == move_from_index(i as u8).base {
                        states.push(None);
                        continue;
                    }
                }
                let mut next = state.clone();
                next.corner_orientation_coord = self.corner_orientation_mt.get(state.corner_orientation_coord, i as u8);
                next.edge_orientation_coord = self.edge_orientation_mt.get(state.edge_orientation_coord, i as u8);
                next.ud_slice_coord = self.ud_slice_mt.get(state.ud_slice_coord, i as u8);
                states.push(Some(next));
            }
            return states;
    }

    fn p2_h(&self, state: &P2State) -> u32 { //TODO: combine
        let lb1 = self.corner_permutation_pt.get(combine_coords(state.p2_ud_slice_coord, state.corner_permutation_coord, 24));
        let lb2 = self.p2_edge_permutation_pt.get(combine_coords(state.p2_ud_slice_coord, state.p2_edge_permutation_coord, 24));
        return std::cmp::max(lb1 as u32, lb2 as u32);
    }

    fn p2_next(&self, state: &P2State, last_move: Option<u32>) -> Vec<Option<P2State>> {
        let mut states = Vec::new();
        for i in 0..18 {
            if last_move.is_some() {
                if move_from_index(last_move.unwrap() as u8).base == move_from_index(i as u8).base {
                    states.push(None);
                    continue;
                }
            }
            if !P2_MOVES.contains(&(i as u8)) { states.push(None) } // Only P2 moves
            else {
                let mut next = state.clone();
                next.corner_permutation_coord = self.corner_permutation_mt.get(state.corner_permutation_coord, i as u8);
                next.p2_edge_permutation_coord = self.p2_edge_permutation_mt.get(state.p2_edge_permutation_coord, i as u8);
                next.p2_ud_slice_coord = self.p2_ud_slice_mt.get(state.p2_ud_slice_coord, i as u8);
                states.push(Some(next));
            }
        }
        return states;
    }

    fn phase_one_solve(&self, cube: &Cube) -> Algorithm {
        let start = P1State {
            corner_orientation_coord: get_cube_permutations(cube).1.orientation_coord(),
            edge_orientation_coord: get_cube_permutations(cube).0.orientation_coord(),
            ud_slice_coord: get_cube_permutations(cube).0.ud_slice_coordinate(),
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

    fn phase_one_solve_length(&self, cube: &Cube, length: u32) -> Vec<Algorithm> {
        let start = P1State {
            corner_orientation_coord: get_cube_permutations(cube).1.orientation_coord(),
            edge_orientation_coord: get_cube_permutations(cube).0.orientation_coord(),
            ud_slice_coord: get_cube_permutations(cube).0.ud_slice_coordinate(),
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

    fn phase_two_solve(&self, cube: &Cube, max_length: u32) -> Algorithm {
        // 0. validate that phase 1 is solved
        let (edge_perm, corner_perm) = get_cube_permutations(cube);
        if edge_perm.orientation_coord() != 0 || corner_perm.orientation_coord() != 0 || edge_perm.ud_slice_coordinate() != 0 {
            return Algorithm::new();
        }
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
        let h = |state: &P2State| -> u32 {
            return self.p2_h(state);
        };
        let next_states = |state: &P2State, last_move: Option<u32>| -> Vec<Option<P2State>> {
            return self.p2_next(state, last_move);
        };
        let mut search = Search::new(start, goal, Box::new(h), Box::new(next_states));
        let sol = search.search(max_length, None); // TODO: pass last move from phase 1 here

        if sol.is_none() { return Algorithm::new(); }
        return alg_from_move_indexes(sol.unwrap());
    }

    fn search(&self, cube: &Cube, length: usize, max_time: usize) -> Solution{
        let start_time = Instant::now();
        let time_limit = std::time::Duration::from_secs(max_time as u64);

        let mut sol = Solution::new();
        let mut c = cube.clone();
        let p1_sol = self.phase_one_solve(&c);
        c.apply_algorithm(&p1_sol);
        let p2_sol = self.phase_two_solve(&c, 18);
        let mut min_length = p1_sol.moves.len() + p2_sol.moves.len();
        let mut besta1 = p1_sol;
        let mut besta2 = p2_sol;
        if min_length <= length {
            sol.add_phase("phase 1", &besta1);
            sol.add_phase("phase 2", &besta2);
            return sol;
        } else {
            // min_length = length+1;
        }

        let max_p1 = std::cmp::min((besta1.moves.len())+5, 13);

        for i in (besta1.moves.len())..max_p1 {
            if i >= min_length { break; }
            if besta1.moves.len() + besta2.moves.len() <= length { break; }
            if start_time.elapsed() >= time_limit { break; }
            let algs = self.phase_one_solve_length(&cube, i as u32);
            for a in algs {
                if besta1.moves.len() + besta2.moves.len() <= length { break; }
                if start_time.elapsed() >= time_limit { break; }
                if a == besta1 { continue; }
                let mut c2 = cube.clone();
                c2.apply_algorithm(&a);
                if c2.is_solved() {
                    let mut sol = Solution::new();
                    sol.add_phase("phase 1", &a);
                    sol.add_phase("phase 2", &Algorithm::new());
                }
                if (min_length as i32) - (a.moves.len() as i32) - 1 < 0 { continue; }
                let max_length = std::cmp::min(min_length - a.moves.len() - 1, 18);
                let a2 = self.phase_two_solve(&c2, max_length as u32);
                if a2.moves.len() > 0 {
                    let l = a.moves.len() + a2.moves.len();
                    if l < min_length { // redundant check
                        min_length = l;
                        besta1 = a;
                        besta2 = a2;
                    }
                }
            }
        }
        
        let mut sol = Solution::new();
        sol.add_phase("phase 1", &besta1);
        sol.add_phase("phase 2", &besta2);
        return sol;
    }
}
    
impl Solver for KociembaSolver {
    fn solve(&self, cube: &Cube, length: usize, max_time: usize) -> Solution {
        return self.search(cube, length, max_time);
    }   
}


use std::sync::Once;

static mut SOLVER: Option<KociembaSolver> = None;
static INIT: Once = Once::new();

fn get_solver() -> &'static KociembaSolver {
    unsafe {
        INIT.call_once(|| {
            SOLVER = Some(KociembaSolver::new());
        });
        SOLVER.as_ref().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_corner_orientation_movetable() {
        let solver = get_solver();
        let mut cube = Cube::new();
        for coord in 0..2187 {
            corner_orientation_coord_rev(&mut cube, coord);
            for m in 0..18 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(m as u8));
                let (_, corner_perm) = get_cube_permutations(&cube2);
                let coord2 = corner_perm.orientation_coord();
                assert_eq!(solver.corner_orientation_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_edge_orientation_movetable() {
        let solver = get_solver();
        let mut cube = Cube::new();
        for coord in 0..2048 {
            edge_orientation_coord_rev(&mut cube, coord);
            for m in 0..18 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(m as u8));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.orientation_coord();
                assert_eq!(solver.edge_orientation_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_ud_slice_movetable() {
        let solver = get_solver();
        let mut cube = Cube::new();
        for coord in 0..495 {
            ud_slice_coord_rev(&mut cube, coord);
            for m in 0..18 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(m as u8));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.ud_slice_coordinate();
                assert_eq!(solver.ud_slice_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_corner_permutation_movetable() {
        let solver = get_solver();
        let mut cube = Cube::new();
        for coord in 0..40320 {
            corner_permutation_coord_rev(&mut cube, coord);
            for m in 0..10 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(P2_MOVES[m] as u8));
                let (_, corner_perm) = get_cube_permutations(&cube2);
                let coord2 = corner_perm.permutation_coord();
                assert_eq!(solver.corner_permutation_mt.get(coord, P2_MOVES[m]), coord2);
            }
        }
    }

    #[test]
    fn test_p2_edge_permutation_movetable() {
        let solver = get_solver();
        let mut cube = Cube::new();
        for coord in 0..40320 {
            p2_edge_permutation_coord_rev(&mut cube, coord);
            for m in 0..10 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(P2_MOVES[m] as u8));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.p2_permutation_coordinate();
                assert_eq!(solver.p2_edge_permutation_mt.get(coord, P2_MOVES[m]), coord2);
            }
        }
    }

    #[test]
    fn test_p2_ud_slice_movetable() {
        let solver = get_solver();
        let mut cube = Cube::new();
        for coord in 0..24 {
            p2_ud_slice_coord_rev(&mut cube, coord);
            for m in 0..10 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(P2_MOVES[m] as u8));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.p2_ud_slice_coordinate();
                assert_eq!(solver.p2_ud_slice_mt.get(coord, P2_MOVES[m]), coord2);
            }
        }
    }

    #[test]
    fn test_prune_tables() {
        let solver = get_solver();
        // corner_orientation_pt
        for i in 0..2187 {
            for j in 0..495 {
                let coord = combine_coords(j, i, 495);
                let lb = solver.corner_orientation_pt.get(coord);
                assert!(lb <= 12, "coord: {}, lb: {}", coord, lb);  
            }
        }
        // edge_orientation_pt
        for i in 0..2048 {
            for j in 0..495 {
                let coord = combine_coords(j, i, 495);
                let lb = solver.edge_orientation_pt.get(coord);
                assert!(lb <= 12, "coord: {}, lb: {}", coord, lb);
            }
        }
        // corner_permutation_pt
        for i in 0..40320 {
            for j in 0..24 {
                let coord = combine_coords(j, i, 24);
                let lb = solver.corner_permutation_pt.get(coord);
                assert!(lb <= 18, "coord: {}, lb: {}", coord, lb);
            }
        }   
        // p2_edge_permutation_pt
        for i in 0..40320 {
            for j in 0..24 {
                let coord = combine_coords(j, i, 24);
                let lb = solver.p2_edge_permutation_pt.get(coord);
                assert!(lb <= 18, "coord: {}, lb: {}", coord, lb);
            }
        }
    }

    #[test]
    fn test_phase_one_solve() {
        let solver = get_solver();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' U'"));
        let alg = solver.phase_one_solve(&cube);
        // assert phase 1 coordinates are 0 after applying the solution
        cube.apply_algorithm(&alg);
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        assert_eq!(edge_perm.orientation_coord(), 0);
        assert_eq!(corner_perm.orientation_coord(), 0);
        assert_eq!(edge_perm.ud_slice_coordinate(), 0);
    }

    #[test]
    fn test_phase_one_solves() {
        let solver = get_solver();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' U'"));
        let alg = solver.phase_one_solve(&cube);
        let algs = solver.phase_one_solve_length(&cube, alg.moves.len() as u32);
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
        let solver = get_solver();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' U' F B2 R2 M2 S"));
        let alg = solver.phase_one_solve(&cube);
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
        let solver = get_solver();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' L' U' R2 D F B2 R2 F2 L B' U' R2 D' B U2 F D2 F"));
        let alg = solver.phase_one_solve(&cube);
        println!("P1 solution: {}", alg.to_string());
        // assert phase 1 coordinates are 0 after applying the solution
        cube.orientation = (Face::U, Face::F);
        cube.apply_algorithm(&alg);
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        assert_eq!(edge_perm.orientation_coord(), 0);
        assert_eq!(corner_perm.orientation_coord(), 0);
        assert_eq!(edge_perm.ud_slice_coordinate(), 0);
        // P2
        let alg2 = solver.phase_two_solve(&cube, 18);
        println!("P2 solution: {}", alg2.to_string());
        // assert phase 2 coordinates are 0 after applying the solution
        cube.apply_algorithm(&alg2);
        let (edge_perm, corner_perm) = get_cube_permutations(&cube);
        assert_eq!(corner_perm.permutation_coord(), 0);
        assert_eq!(edge_perm.p2_permutation_coordinate(), 0);
        assert_eq!(edge_perm.p2_ud_slice_coordinate(), 0);
        assert!(cube.is_solved(), "Cube is not solved after applying P2 solution");
    }

    #[test]
    fn test_solve() {
        let solver = get_solver();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("R U R' L' U' R2 D F B2 R2 F2 L B' U' R2 D' B U2 F D"));
        let sol = solver.solve(&cube, 20, 1);
        println!("Solution P1: {}", sol.algorithms[0].to_string());
        println!("Solution (1s): {}", sol.solution.to_string());
        println!("Solution length: {}", sol.solution.moves.len());
        assert!(sol.solution.moves.len() <= 23, "Solution length should be <= 23 in 1s");
        cube.apply_algorithm(&sol.solution);
        assert!(cube.is_solved(), "Cube is not solved after applying solution");
    }

    #[test]
    fn test_solve_2() {
        let solver = get_solver();
        let mut cube = Cube::new();
        cube.apply_algorithm(&Algorithm::from_string("U R U' R'"));
        let sol = solver.search(&cube, 4, 3);
        cube.apply_algorithm(&sol.solution);
        assert!(cube.is_solved(), "Cube is not solved after applying solution");
        println!("Solution (4): {}", sol.solution.to_string());
        assert!(sol.solution.moves.len() == 4, "Solution length should be 4");
    }
}
