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
}
