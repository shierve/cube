use crate::cube::*;
use crate::algorithm::*;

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

pub struct MoveTable<const S: usize>{
    table: [[usize; 18]; S],
}

impl<const S: usize> MoveTable<S> {
    pub fn new() -> Self {
        MoveTable {
            table: [[0; 18]; S],
        }
    }

    // fn get(&self, index: usize, m: &Move) -> usize {
    //     return self.table[index][move_index(m)];
    // }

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
            for j in 0..5 {
                let face = Face::from_index(j as usize);
                for k in 0..4 {
                    cube.turn_face(face, MoveSuffix::None);
                    table.set(i, (3 * j) + k, get_coord(&cube));
                }
            }
        }
        return table;
    }
}

// TODO: define get_cube functions for all needed coordinates