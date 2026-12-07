use crate::algorithm::*;
use crate::cube::*;
use crate::solvers::kociemba::coordinates::*;
use std::sync::LazyLock;

// Number of values of each coordinate.
pub const CORNER_ORIENTATIONS: usize = 2187; // 3^7
pub const EDGE_ORIENTATIONS: usize = 2048; // 2^11
pub const UD_SLICE_POSITIONS: usize = 495; // 12 choose 4
pub const CORNER_PERMUTATIONS: usize = 40320; // 8!
pub const P2_EDGE_PERMUTATIONS: usize = 40320; // 8!
pub const P2_UD_SLICE_PERMUTATIONS: usize = 24; // 4!

/// All 18 face moves, as indexes: `3 * face + suffix` with faces U, R, F, D, L, B and
/// suffixes none, 2, prime.
pub const P1_MOVES: [u8; 18] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17];
/// The 10 moves that keep the cube in phase 2: U, D and half turns of the other faces.
pub const P2_MOVES: [u8; 10] = [0, 1, 2, 4, 7, 9, 10, 11, 13, 16];

pub static MOVE_TABLES: LazyLock<KociembaMoveTables> = LazyLock::new(KociembaMoveTables::new);

#[derive(Debug, Clone, PartialEq)]
pub struct KociembaMoveTables {
    // Phase 1
    pub corner_orientation_mt: MoveTable<CORNER_ORIENTATIONS>,
    pub edge_orientation_mt: MoveTable<EDGE_ORIENTATIONS>,
    pub ud_slice_mt: MoveTable<UD_SLICE_POSITIONS>,
    // Phase 2
    pub corner_permutation_mt: MoveTable<CORNER_PERMUTATIONS>,
    pub p2_edge_permutation_mt: MoveTable<P2_EDGE_PERMUTATIONS>,
    pub p2_ud_slice_mt: MoveTable<P2_UD_SLICE_PERMUTATIONS>,
}

impl KociembaMoveTables {
    pub fn new() -> Self {
        let corner_orientation_mt: MoveTable<CORNER_ORIENTATIONS> = MoveTable::generate(
            |cube: &Cube| -> usize { get_cube_permutations(cube).1.orientation_coord() },
            |cube: &mut Cube, coord: usize| {
                corner_orientation_coord_rev(cube, coord);
            },
        );
        let edge_orientation_mt: MoveTable<EDGE_ORIENTATIONS> = MoveTable::generate(
            |cube: &Cube| -> usize { get_cube_permutations(cube).0.orientation_coord() },
            |cube: &mut Cube, coord: usize| {
                edge_orientation_coord_rev(cube, coord);
            },
        );
        let ud_slice_mt: MoveTable<UD_SLICE_POSITIONS> = MoveTable::generate(
            |cube: &Cube| -> usize { get_cube_permutations(cube).0.ud_slice_coordinate() },
            |cube: &mut Cube, coord: usize| {
                ud_slice_coord_rev(cube, coord);
            },
        );
        let corner_permutation_mt: MoveTable<CORNER_PERMUTATIONS> = MoveTable::generate(
            |cube: &Cube| -> usize { get_cube_permutations(cube).1.permutation_coord() },
            |cube: &mut Cube, coord: usize| {
                corner_permutation_coord_rev(cube, coord);
            },
        );
        let p2_edge_permutation_mt: MoveTable<P2_EDGE_PERMUTATIONS> = MoveTable::generate(
            |cube: &Cube| -> usize { get_cube_permutations(cube).0.p2_permutation_coordinate() },
            |cube: &mut Cube, coord: usize| {
                p2_edge_permutation_coord_rev(cube, coord);
            },
        );
        let p2_ud_slice_mt: MoveTable<P2_UD_SLICE_PERMUTATIONS> = MoveTable::generate(
            |cube: &Cube| -> usize { get_cube_permutations(cube).0.p2_ud_slice_coordinate() },
            |cube: &mut Cube, coord: usize| {
                p2_ud_slice_coord_rev(cube, coord);
            },
        );
        KociembaMoveTables {
            corner_orientation_mt,
            edge_orientation_mt,
            ud_slice_mt,
            corner_permutation_mt,
            p2_edge_permutation_mt,
            p2_ud_slice_mt,
        }
    }
}

#[cfg(test)]
pub fn move_index(m: &Move) -> u8 {
    match m.base {
        MoveBase::U => m.suffix.index() as u8,
        MoveBase::R => 3 + m.suffix.index() as u8,
        MoveBase::F => 6 + m.suffix.index() as u8,
        MoveBase::D => 9 + m.suffix.index() as u8,
        MoveBase::L => 12 + m.suffix.index() as u8,
        MoveBase::B => 15 + m.suffix.index() as u8,
        _ => 100,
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
    Move::new(base, suffix)
}

/// For each of the `S` values of a coordinate and each of the 18 face moves, the value
/// of the coordinate after the move. Stored flat, as every coordinate fits in a `u16`.
#[derive(Debug, Clone, PartialEq)]
pub struct MoveTable<const S: usize> {
    table: Vec<u16>,
}

impl<const S: usize> Default for MoveTable<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const S: usize> MoveTable<S> {
    pub fn new() -> Self {
        MoveTable {
            table: vec![0; S * 18],
        }
    }

    #[cfg(test)]
    fn get_move(&self, index: usize, m: &Move) -> usize {
        self.get(index, move_index(m))
    }

    pub fn get(&self, index: usize, m: u8) -> usize {
        self.table[index * 18 + m as usize] as usize
    }

    pub fn set(&mut self, index: usize, mindex: u8, value: usize) {
        self.table[index * 18 + mindex as usize] = value as u16;
    }

    pub fn generate(
        get_coord: impl Fn(&Cube) -> usize,
        set_cube: impl Fn(&mut Cube, usize),
    ) -> Self {
        let mut cube = Cube::new();
        let mut table = MoveTable::new();
        for i in 0..S {
            set_cube(&mut cube, i);
            for m in 0..18 {
                let mv = move_from_index(m);
                cube.apply_move(&mv);
                table.set(i, m, get_coord(&cube));
                cube.apply_move(&mv.reverse());
            }
        }
        table
    }
}

// ----- TESTS ----- //

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate() {
        let table: MoveTable<3> = MoveTable::generate(
            |cube: &Cube| -> usize { cube.corners[0].orientation as usize },
            |cube: &mut Cube, coord: usize| {
                cube.reset();
                cube.corners[0].orientation = coord as u8;
            },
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
                let mut cube2 = cube;
                cube2.apply_move(&move_from_index(m));
                let (_, corner_perm) = get_cube_permutations(&cube2);
                let coord2 = corner_perm.orientation_coord();
                assert_eq!(MOVE_TABLES.corner_orientation_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_edge_orientation_movetable() {
        let mut cube = Cube::new();
        for coord in 0..2048 {
            edge_orientation_coord_rev(&mut cube, coord);
            for m in 0..18 {
                let mut cube2 = cube;
                cube2.apply_move(&move_from_index(m));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.orientation_coord();
                assert_eq!(MOVE_TABLES.edge_orientation_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_ud_slice_movetable() {
        let mut cube = Cube::new();
        for coord in 0..495 {
            ud_slice_coord_rev(&mut cube, coord);
            for m in 0..18 {
                let mut cube2 = cube;
                cube2.apply_move(&move_from_index(m));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.ud_slice_coordinate();
                assert_eq!(MOVE_TABLES.ud_slice_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_corner_permutation_movetable() {
        let mut cube = Cube::new();
        for coord in 0..40320 {
            corner_permutation_coord_rev(&mut cube, coord);
            for m in P2_MOVES {
                let mut cube2 = cube;
                cube2.apply_move(&move_from_index(m));
                let (_, corner_perm) = get_cube_permutations(&cube2);
                let coord2 = corner_perm.permutation_coord();
                assert_eq!(MOVE_TABLES.corner_permutation_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_p2_edge_permutation_movetable() {
        let mut cube = Cube::new();
        for coord in 0..40320 {
            p2_edge_permutation_coord_rev(&mut cube, coord);
            for m in P2_MOVES {
                let mut cube2 = cube;
                cube2.apply_move(&move_from_index(m));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.p2_permutation_coordinate();
                assert_eq!(MOVE_TABLES.p2_edge_permutation_mt.get(coord, m), coord2);
            }
        }
    }

    #[test]
    fn test_p2_ud_slice_movetable() {
        let mut cube = Cube::new();
        for coord in 0..24 {
            p2_ud_slice_coord_rev(&mut cube, coord);
            for m in P2_MOVES {
                let mut cube2 = cube;
                cube2.apply_move(&move_from_index(m));
                let (edge_perm, _) = get_cube_permutations(&cube2);
                let coord2 = edge_perm.p2_ud_slice_coordinate();
                assert_eq!(MOVE_TABLES.p2_ud_slice_mt.get(coord, m), coord2);
            }
        }
    }
}
