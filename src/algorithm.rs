

#[derive(Debug, Copy, Clone)]
pub enum MoveBase {
    U, D, F, B, R, L, // Face moves
    M, E, S, // Slice moves
    Uw, Dw, Fw, Bw, Rw, Lw, // Wide moves
    X, Y, Z, // Cube rotations
}

#[derive(Debug, Copy, Clone)]
pub enum MoveSuffix {
    None,
    Prime,
    Double,
}

#[derive(Debug, Copy, Clone)]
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
            MoveBase::X => "X",
            MoveBase::Y => "Y",
            MoveBase::Z => "Z",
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

#[derive(Debug, Clone)]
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
        return s;
    }

    pub fn reverse(&self) -> Algorithm {
        let mut moves = Vec::new();
        for m in self.moves.iter().rev() {
            moves.push(m.reverse());
        }
        return Algorithm { moves };
    }

}