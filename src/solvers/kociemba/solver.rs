use crate::solvers::kociemba::coordinates::*;
use crate::solvers::kociemba::movetables::*;
use crate::solvers::kociemba::pruningtables::*;
use crate::solvers::kociemba::search::*;
use crate::cube::*;
use crate::algorithm::*;
use crate::solvers::solver::*;

pub struct KociembaSolver {
    corner_orientation_mt:  MoveTable<2187>,
    edge_orientation_mt:    MoveTable<2048>,
    ud_slice_mt:            MoveTable<495>,
    corner_orientation_pt:  PruningTable<2187>, // TODO: combine pruning tables? At least 2 of them
    edge_orientation_pt:    PruningTable<2048>,
    ud_slice_pt:            PruningTable<495>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct P1State {
    corner_orientation_coord: usize,
    edge_orientation_coord: usize,
    ud_slice_coord: usize,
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

        // 2. Generate pruning tables
        println!("Generating c orientation Pruning table");
        let corner_orientation_pt: PruningTable<2187> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                return corner_orientation_mt.get(index, mindex as u8);
            }
        );
        println!("Generating e orientation Pruning table");
        let edge_orientation_pt: PruningTable<2048> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                return edge_orientation_mt.get(index, mindex as u8);
            }
        );
        println!("Generating ud slice Pruning table");
        let ud_slice_pt: PruningTable<495> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                return ud_slice_mt.get(index, mindex as u8);
            }
        );


        KociembaSolver {
            corner_orientation_mt,
            edge_orientation_mt,
            ud_slice_mt,
            corner_orientation_pt,
            edge_orientation_pt,
            ud_slice_pt,
        }
    }

    fn p1_h(&self, state: &P1State) -> u32 {
        let lb1 = self.corner_orientation_pt.get(state.corner_orientation_coord);
        let lb2 = self.edge_orientation_pt.get(state.edge_orientation_coord);
        let lb3 = self.ud_slice_pt.get(state.ud_slice_coord);
        return std::cmp::max(lb1 as u32, std::cmp::max(lb2 as u32, lb3 as u32));
    }

    fn p1_next(&self, state: &P1State) -> Vec<P1State> {
            let mut states = Vec::new();
            for i in 0..18 {
                let mut next = state.clone();
                next.corner_orientation_coord = self.corner_orientation_mt.get(state.corner_orientation_coord, i as u8);
                next.edge_orientation_coord = self.edge_orientation_mt.get(state.edge_orientation_coord, i as u8);
                next.ud_slice_coord = self.ud_slice_mt.get(state.ud_slice_coord, i as u8);
                states.push(next);
            }
            return states;
    }

    // TODO: adapt to find all solutions of given length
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
        let next_states = |state: &P1State| -> Vec<P1State> {
            return self.p1_next(state);
        };

        let mut search = Search::new(start, goal, Box::new(h), Box::new(next_states));
        let sol = search.search(15);

        if sol.is_none() {
            return Algorithm::new();
        }
        return alg_from_move_indexes(sol.unwrap());
    }
}
    
impl Solver for KociembaSolver {
    fn solve(&self, cube: &Cube) -> Solution {
        let mut c = cube.clone();
        let mut sol = Solution::new();
        // Phase 1
        let alg1 = self.phase_one_solve(&c); // TODO: try different p1 solutions
        c.apply_algorithm(&alg1);
        sol.add_phase("phase 1", &alg1);
        // TODO: Phase 2


        return sol;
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
        let alg = solver.phase_one_solve(&cube);
        println!("{}", alg.to_string());
    }
}