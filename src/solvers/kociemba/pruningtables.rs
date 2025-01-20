use crate::solvers::kociemba::movetables::*;
use std::sync::LazyLock;

pub static PRUNING_TABLES: LazyLock<KociembaPruningTables> = LazyLock::new(|| KociembaPruningTables::new(&*MOVE_TABLES));

#[derive(Debug, Clone, PartialEq)]
pub struct KociembaPruningTables {
    // Phase 1
    pub corner_orientation_ud_slice_pt:  PruningTable<{2187 * 495}>,
    pub edge_orientation_ud_slice_pt:    PruningTable<{2048 * 495}>,
    // Phase 2
    pub corner_permutation_ud_slice_pt:  PruningTable<{40320 * 24}>,
    pub corner_permutation_pt:  PruningTable<40320>,
    pub p2_edge_permutation_ud_slice_pt: PruningTable<{40320 * 24}>,
}

pub fn combine_coords(c1: usize, c2: usize, s1: usize) -> usize{
    return c2 * s1 + c1;
}

pub fn uncombine_coords(coord: usize, s1: usize) -> (usize, usize) {
    return (coord % s1, coord / s1);
}

impl KociembaPruningTables {
    pub fn new(move_tables: &KociembaMoveTables) -> Self {
        let corner_orientation_ud_slice_pt: PruningTable<{2187 * 495}> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, 495);
                let corner_coord = move_tables.corner_orientation_mt.get(c2, mindex as u8);
                let ud_coord = move_tables.ud_slice_mt.get(c1, mindex as u8);
                return combine_coords(ud_coord, corner_coord, 495);
            },
            P1_MOVES.to_vec(),
        );
        let edge_orientation_ud_slice_pt: PruningTable<{2048 * 495}> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, 495);
                let edge_coord = move_tables.edge_orientation_mt.get(c2, mindex as u8);
                let ud_coord = move_tables.ud_slice_mt.get(c1, mindex as u8);
                return combine_coords(ud_coord, edge_coord, 495);
            },
            P1_MOVES.to_vec(),
        );
        let corner_permutation_ud_slice_pt: PruningTable<{40320 * 24}> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, 24);
                let corner_coord = move_tables.corner_permutation_mt.get(c2, mindex as u8);
                let ud_coord = move_tables.p2_ud_slice_mt.get(c1, mindex as u8);
                return combine_coords(ud_coord, corner_coord, 24);
            },
            P2_MOVES.to_vec(),
        );
        let corner_permutation_pt: PruningTable<40320> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                return move_tables.corner_permutation_mt.get(index, mindex as u8);
            },
            P2_MOVES.to_vec(),
        );
        let p2_edge_permutation_ud_slice_pt: PruningTable<{40320 * 24}> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, 24);
                let edge_coord = move_tables.p2_edge_permutation_mt.get(c2, mindex as u8);
                let ud_coord = move_tables.p2_ud_slice_mt.get(c1, mindex as u8);
                return combine_coords(ud_coord, edge_coord, 24);
            },
            P2_MOVES.to_vec(),
        );
        return KociembaPruningTables {
            corner_orientation_ud_slice_pt,
            edge_orientation_ud_slice_pt,
            corner_permutation_ud_slice_pt,
            corner_permutation_pt,
            p2_edge_permutation_ud_slice_pt,
        };
    }
}


#[derive(Debug, Clone, PartialEq)]
pub struct PruningTable<const S: usize>{
    depth: Vec<u8>,
}

pub const EMPTY: u8 = 100;

impl<const S: usize> PruningTable<S> {
    pub fn new() -> Self {
        PruningTable {
            depth: vec![EMPTY; S],
        }
    }

    pub fn get(&self, index: usize) -> u8 {
        return self.depth[index];
    }

    pub fn set(&mut self, index: usize, value: u8) {
        self.depth[index] = value;
    }

    pub fn generate(make_move: impl Fn(usize, usize) -> usize, moves: Vec<u8>) -> Self {
        let mut table = PruningTable::new();
        let mut filled: usize = 0;
        table.set(0, 0);
        filled += 1;
        // First move applied only to the solved state
        for j in moves.clone() {
            let next = make_move(0, j as usize);
            if table.get(next) == EMPTY {
                table.set(next, 1);
                filled += 1;
            }
        }
        // Fill in values by forward search
        let mut depth: u8 = 1;
        while filled < (S/2) {
            for i in 1..S {
                if table.get(i) == depth && depth < EMPTY {
                    for j in moves.clone() {
                        let next = make_move(i, j as usize);
                        if table.get(next) == EMPTY {
                            table.set(next, depth + 1);
                            filled += 1;
                        }
                    }
                }
            }
            depth += 1;
        }
        // Fill in remaining values by reverse search
        while filled < S {
            for i in 0..S {
                if table.get(i) == EMPTY {
                    let mut mind = EMPTY;
                    for j in moves.clone() {
                        let next = make_move(i, j as usize);
                        let d = table.get(next);
                        if d != 100 {
                            mind = std::cmp::min(mind, d + 1);
                        }
                    }
                    if mind < EMPTY {
                        table.set(i, mind);
                        filled += 1;
                    }
                }
            }
            depth += 1;
        }
        // println!("Pruning table of size {} generated", S);
        return table;
    }
}

// ----- TESTS ----- //

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prune_tables() {
        // corner_orientation_pt
        for i in 0..2187 {
            for j in 0..495 {
                let coord = combine_coords(j, i, 495);
                let lb = (&*PRUNING_TABLES).corner_orientation_ud_slice_pt.get(coord);
                assert!(lb <= 12, "coord: {}, lb: {}", coord, lb);  
            }
        }
        // edge_orientation_pt
        for i in 0..2048 {
            for j in 0..495 {
                let coord = combine_coords(j, i, 495);
                let lb = (&*PRUNING_TABLES).edge_orientation_ud_slice_pt.get(coord);
                assert!(lb <= 12, "coord: {}, lb: {}", coord, lb);
            }
        }
        // corner_permutation_pt
        for i in 0..40320 {
            for j in 0..24 {
                let coord = combine_coords(j, i, 24);
                let lb = (&*PRUNING_TABLES).corner_permutation_ud_slice_pt.get(coord);
                assert!(lb <= 18, "coord: {}, lb: {}", coord, lb);
            }
        }   
        // p2_edge_permutation_pt
        for i in 0..40320 {
            for j in 0..24 {
                let coord = combine_coords(j, i, 24);
                let lb = (&*PRUNING_TABLES).p2_edge_permutation_ud_slice_pt.get(coord);
                assert!(lb <= 18, "coord: {}, lb: {}", coord, lb);
            }
        }
    }
}