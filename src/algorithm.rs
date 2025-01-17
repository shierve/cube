

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MoveBase {
    U, R, F, D, L, B, // Face moves
    M, E, S, // Slice moves
    Uw, Rw, Fw, Dw, Lw, Bw, // Wide moves
    X, Y, Z, // Cube rotations
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MoveSuffix {
    None,
    Double,
    Prime,
}

impl MoveSuffix {
    pub fn index(&self) -> usize {
        match self {
            MoveSuffix::None => 0,
            MoveSuffix::Double => 1,
            MoveSuffix::Prime => 2,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Move {
    pub base: MoveBase,
    pub suffix: MoveSuffix,
}

impl Move {
    pub fn new(base: MoveBase, suffix: MoveSuffix) -> Self {
        Move { base, suffix }
    }

    pub fn to_string(&self) -> String {
        let base_str = match self.base {
            MoveBase::U => "U",
            MoveBase::D => "D",
            MoveBase::F => "F",
            MoveBase::B => "B",
            MoveBase::R => "R",
            MoveBase::L => "L",
            MoveBase::M => "M",
            MoveBase::E => "E",
            MoveBase::S => "S",
            MoveBase::Uw => "Uw",
            MoveBase::Dw => "Dw",
            MoveBase::Fw => "Fw",
            MoveBase::Bw => "Bw",
            MoveBase::Rw => "Rw",
            MoveBase::Lw => "Lw",
            MoveBase::X => "x",
            MoveBase::Y => "y",
            MoveBase::Z => "z",
        };
        let suffix_str = match self.suffix {
            MoveSuffix::None => "",
            MoveSuffix::Prime => "'",
            MoveSuffix::Double => "2",
        };
        return format!("{}{}", base_str, suffix_str);
    }

    pub fn from_string(s: &str) -> Move {
        let base = match s.chars().nth(0) {
            Some('U') => if s.chars().nth(1) == Some('w') { MoveBase::Uw } else { MoveBase::U },
            Some('D') => if s.chars().nth(1) == Some('w') { MoveBase::Dw } else { MoveBase::D },
            Some('F') => if s.chars().nth(1) == Some('w') { MoveBase::Fw } else { MoveBase::F },
            Some('B') => if s.chars().nth(1) == Some('w') { MoveBase::Bw } else { MoveBase::B },
            Some('R') => if s.chars().nth(1) == Some('w') { MoveBase::Rw } else { MoveBase::R },
            Some('L') => if s.chars().nth(1) == Some('w') { MoveBase::Lw } else { MoveBase::L },
            Some('M') => MoveBase::M,
            Some('E') => MoveBase::E,
            Some('S') => MoveBase::S,
            Some('u') => MoveBase::Uw,
            Some('d') => MoveBase::Dw,
            Some('f') => MoveBase::Fw,
            Some('b') => MoveBase::Bw,
            Some('r') => MoveBase::Rw,
            Some('l') => MoveBase::Lw,
            Some('X') => MoveBase::X,
            Some('Y') => MoveBase::Y,
            Some('Z') => MoveBase::Z,
            Some('x') => MoveBase::X,
            Some('y') => MoveBase::Y,
            Some('z') => MoveBase::Z,
            _ => panic!("Invalid move string"),
        };
        let suffix = match s.chars().nth(s.len() - 1) {
            Some('\'') => {
                if s.chars().nth(s.len() - 2) == Some('2') {
                    MoveSuffix::Double
                } else {
                    MoveSuffix::Prime
                }
            },
            Some('2') => MoveSuffix::Double,
            _ => MoveSuffix::None,
        };
        return Move::new(base, suffix);
    }

    pub fn reverse(&self) -> Move {
        let suffix = match self.suffix {
            MoveSuffix::None => MoveSuffix::Prime,
            MoveSuffix::Prime => MoveSuffix::None,
            MoveSuffix::Double => MoveSuffix::Double,
        };
        return Move::new(self.base, suffix);
    }
}


// ----- ALGORITHM ----- //

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Algorithm {
    pub moves: Vec<Move>,
}

impl Algorithm {
    pub fn new() -> Self {
        Algorithm {
            moves: Vec::new(),
        }
    }

    pub fn add_move(&mut self, m: Move) {
        self.moves.push(m);
    }

    pub fn from_string(s: &str) -> Algorithm {
        // remove all parentheses from string
        let ss = s.trim().replace("(", "").replace(")", "");
        let mut moves = Vec::new();
        // split string by spaces
        for m in ss.split_whitespace() {
            moves.push(Move::from_string(m));
        }
        return Algorithm { moves };
    }

    pub fn to_string(&self) -> String {
        let mut s = String::new();
        for m in &self.moves {
            s.push_str(&m.to_string());
            s.push(' ');
        }
        if s.len() > 0 {
            s.pop();
        }
        return s;
    }

    pub fn reverse(&self) -> Algorithm {
        let mut moves = Vec::new();
        for m in self.moves.iter().rev() {
            moves.push(m.reverse());
        }
        return Algorithm { moves };
    }

    pub fn concat(&self, other: &Algorithm) -> Algorithm {
        let mut moves = self.moves.clone();
        moves.extend(other.moves.clone());
        return Algorithm { moves };
    }

}

#[cfg(test)] // This module is only included when running tests
mod tests {
    use super::*; // Bring the Cube and related types into scope for testing

    #[test]
    fn test_from_string() {
        let alg = Algorithm::from_string("x R L U F' B2 D2 y2 z' S M2 E' Fw Bw' r2' l'");
        assert_eq!(alg.moves.len(), 16);
        assert_eq!(alg.moves[0].base, MoveBase::X);
        assert_eq!(alg.moves[0].suffix, MoveSuffix::None);
        assert_eq!(alg.moves[1].base, MoveBase::R);
        assert_eq!(alg.moves[1].suffix, MoveSuffix::None);
        assert_eq!(alg.moves[2].base, MoveBase::L);
        assert_eq!(alg.moves[2].suffix, MoveSuffix::None);
        assert_eq!(alg.moves[3].base, MoveBase::U);
        assert_eq!(alg.moves[3].suffix, MoveSuffix::None);
        assert_eq!(alg.moves[4].base, MoveBase::F);
        assert_eq!(alg.moves[4].suffix, MoveSuffix::Prime);
        assert_eq!(alg.moves[5].base, MoveBase::B);
        assert_eq!(alg.moves[5].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[6].base, MoveBase::D);
        assert_eq!(alg.moves[6].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[7].base, MoveBase::Y);
        assert_eq!(alg.moves[7].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[8].base, MoveBase::Z);
        assert_eq!(alg.moves[8].suffix, MoveSuffix::Prime);
        assert_eq!(alg.moves[9].base, MoveBase::S);
        assert_eq!(alg.moves[9].suffix, MoveSuffix::None);
        assert_eq!(alg.moves[10].base, MoveBase::M);
        assert_eq!(alg.moves[10].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[11].base, MoveBase::E);
        assert_eq!(alg.moves[11].suffix, MoveSuffix::Prime);
        assert_eq!(alg.moves[12].base, MoveBase::Fw);
        assert_eq!(alg.moves[12].suffix, MoveSuffix::None);
        assert_eq!(alg.moves[13].base, MoveBase::Bw);
        assert_eq!(alg.moves[13].suffix, MoveSuffix::Prime);
        assert_eq!(alg.moves[14].base, MoveBase::Rw);
        assert_eq!(alg.moves[14].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[15].base, MoveBase::Lw);
        assert_eq!(alg.moves[15].suffix, MoveSuffix::Prime);

        let alg = Algorithm::from_string("R2' (M Rw2' r2') u2 R' Uw' (Dw' f2')");
        assert_eq!(alg.moves.len(), 9);
        assert_eq!(alg.moves[0].base, MoveBase::R);
        assert_eq!(alg.moves[0].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[2].base, MoveBase::Rw);
        assert_eq!(alg.moves[2].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[3].base, MoveBase::Rw);
        assert_eq!(alg.moves[3].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[4].base, MoveBase::Uw);
        assert_eq!(alg.moves[4].suffix, MoveSuffix::Double);
        assert_eq!(alg.moves[6].base, MoveBase::Uw);
        assert_eq!(alg.moves[6].suffix, MoveSuffix::Prime);
        assert_eq!(alg.moves[8].base, MoveBase::Fw);
        assert_eq!(alg.moves[8].suffix, MoveSuffix::Double);
    }

    #[test]
    fn test_to_string() {
        let alg = Algorithm::from_string("x R L U F' B2 D2 y2 z' S M2 E' Fw Bw' r2' l'");
        assert_eq!(alg.to_string(), "x R L U F' B2 D2 y2 z' S M2 E' Fw Bw' Rw2 Lw'");
        let alg = Algorithm::from_string("R2' (M Rw2' r2') u2 R' Uw' (Dw' f2')");
        assert_eq!(alg.to_string(), "R2 M Rw2 Rw2 Uw2 R' Uw' Dw' Fw2");
    }

    #[test]
    fn test_reverse() {
        let alg = Algorithm::from_string("x R L U F' B2 D2 y2 z' S M2 E' Fw Bw' r2' l'");
        let alg_rev = alg.reverse();
        assert_eq!(alg_rev.to_string(), "Lw Rw2 Bw Fw' E M2 S' z y2 D2 B2 F U' L' R' x'");
    }
}