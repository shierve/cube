use crate::cube::*;
use crate::algorithm::*;
use crate::solvers::kociemba::coordinates::*;
use std::sync::LazyLock;

pub const P1_MOVES: [u8; 18] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];
pub const P2_MOVES: [u8; 10] = [0, 1, 2, 4, 7, 9, 10, 11, 13, 16];

pub static MOVE_TABLES: LazyLock<KociembaMoveTables> = LazyLock::new(|| KociembaMoveTables::new());

#[derive(Debug, Clone, PartialEq)]
pub struct KociembaMoveTables {
    // Phase 1
    pub corner_orientation_mt:  MoveTable<2187>,
    pub edge_orientation_mt:    MoveTable<2048>,
    pub ud_slice_mt:            MoveTable<495>,
    // Phase 2
    pub corner_permutation_mt:  MoveTable<40320>,
    pub p2_edge_permutation_mt: MoveTable<40320>,
    pub p2_ud_slice_mt:         MoveTable<24>,
}

impl KociembaMoveTables {
    pub fn new() -> Self {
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
        return KociembaMoveTables {
            corner_orientation_mt,
            edge_orientation_mt,
            ud_slice_mt,
            corner_permutation_mt,
            p2_edge_permutation_mt,
            p2_ud_slice_mt,
        };
    }
}

pub fn move_index(m: &Move) -> u8 {
    match m.base {
        MoveBase::U => return m.suffix.index() as u8,
        MoveBase::R => return 3 + m.suffix.index() as u8,
        MoveBase::F => return 6 + m.suffix.index() as u8,
        MoveBase::D => return 9 + m.suffix.index() as u8,
        MoveBase::L => return 12 + m.suffix.index() as u8,
        MoveBase::B => return 15 + m.suffix.index() as u8,
        _ => return 100,
    }
}

pub fn move_from_index(index: u8) -> Move {
    let base = match index {
        0..=2 => MoveBase::U,
        3..=5 => MoveBase::R,
        6..=8 => MoveBase::F,
        9..=11 => MoveBase::D,
        12..=14 => MoveBase::L,
        15..=17 => MoveBase::B,
        _ => MoveBase::U,
    };
    let suffix = match index % 3 {
        0 => MoveSuffix::None,
        1 => MoveSuffix::Double,
        2 => MoveSuffix::Prime,
        _ => MoveSuffix::None,
    };
    return Move::new(base, suffix);
}

#[derive(Debug, Clone, PartialEq)]
pub struct MoveTable<const S: usize>{
    table: Vec<Vec<usize>>,
}

impl<const S: usize> MoveTable<S> {
    pub fn new() -> Self {
        MoveTable {
            table: vec![vec![0; 18]; S],
        }
    }

    fn get_move(&self, index: usize, m: &Move) -> usize {
        return self.table[index][move_index(m) as usize];
    }

    pub fn get(&self, index: usize, m: u8) -> usize {
        return self.table[index][m as usize];
    }

    pub fn set(&mut self, index: usize, mindex: u8, value: usize) {
        self.table[index][mindex as usize] = value;
    }

    pub fn generate(
        get_coord: impl Fn(&Cube) -> usize,
        set_cube: impl Fn(&mut Cube, usize)
    ) -> Self {
        let mut cube = Cube::new();
        let mut table = MoveTable::new();
        for i in 0..S {
            set_cube(&mut cube, i);
            for m in 0..18 {
                let mv = move_from_index(m as u8);
                cube.apply_move(&mv);
                table.set(i, m, get_coord(&cube));
                cube.apply_move(&mv.reverse());
            }
        }
        return table;
    }
}

// ----- TESTS ----- //

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate() {
        let table: MoveTable<3> = MoveTable::generate(
            |cube: &Cube| -> usize {
                return cube.corners[0].orientation as usize;
            },
            |cube: &mut Cube, coord: usize| {
                cube.reset();
                cube.corners[0].orientation = coord as u8;
            }
        );
        assert_eq!(table.get_move(0, &Move::from_string("R")), 2);
        assert_eq!(table.get_move(0, &Move::from_string("R'")), 2);
        assert_eq!(table.get_move(0, &Move::from_string("R2")), 0);
        assert_eq!(table.get_move(0, &Move::from_string("F'")), 1);
        assert_eq!(table.get_move(0, &Move::from_string("F2")), 0);
        assert_eq!(table.get_move(0, &Move::from_string("U'")), 0);
        assert_eq!(table.get_move(0, &Move::from_string("L'")), 0);
        assert_eq!(table.get_move(0, &Move::from_string("F'")), 1);
        assert_eq!(table.get_move(0, &Move::from_string("B'")), 0);
        assert_eq!(table.get_move(0, &Move::from_string("D")), 0);
    }

    #[test]
    fn test_corner_orientation_movetable() {
        let mut cube = Cube::new();
        for coord in 0..2187 {
            corner_orientation_coord_rev(&mut cube, coord);
            for m in 0..18 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(m as u8));
                let (_, corner_perm) = get_cube_permutations(&cube2);
                let coord2 = corner_perm.orientation_coord();
                assert_eq!((&*MOVE_TABLES).corner_orientation_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_edge_orientation_movetable() {
        let mut cube = Cube::new();
        for coord in 0..2048 {
            edge_orientation_coord_rev(&mut cube, coord);
            for m in 0..18 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(m as u8));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.orientation_coord();
                assert_eq!((&*MOVE_TABLES).edge_orientation_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_ud_slice_movetable() {
        let mut cube = Cube::new();
        for coord in 0..495 {
            ud_slice_coord_rev(&mut cube, coord);
            for m in 0..18 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(m as u8));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.ud_slice_coordinate();
                assert_eq!((&*MOVE_TABLES).ud_slice_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_corner_permutation_movetable() {
        let mut cube = Cube::new();
        for coord in 0..40320 {
            corner_permutation_coord_rev(&mut cube, coord);
            for m in 0..10 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(P2_MOVES[m] as u8));
                let (_, corner_perm) = get_cube_permutations(&cube2);
                let coord2 = corner_perm.permutation_coord();
                assert_eq!((&*MOVE_TABLES).corner_permutation_mt.get(coord, P2_MOVES[m]), coord2);
            }
        }
    }

    #[test]
    fn test_p2_edge_permutation_movetable() {
        let mut cube = Cube::new();
        for coord in 0..40320 {
            p2_edge_permutation_coord_rev(&mut cube, coord);
            for m in 0..10 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(P2_MOVES[m] as u8));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.p2_permutation_coordinate();
                assert_eq!((&*MOVE_TABLES).p2_edge_permutation_mt.get(coord, P2_MOVES[m]), coord2);
            }
        }
    }

    #[test]
    fn test_p2_ud_slice_movetable() {
        let mut cube = Cube::new();
        for coord in 0..24 {
            p2_ud_slice_coord_rev(&mut cube, coord);
            for m in 0..10 {
                let mut cube2 = cube.clone();
                cube2.apply_move(&move_from_index(P2_MOVES[m] as u8));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.p2_ud_slice_coordinate();
                assert_eq!((&*MOVE_TABLES).p2_ud_slice_mt.get(coord, P2_MOVES[m]), coord2);
            }
        }
    }
}