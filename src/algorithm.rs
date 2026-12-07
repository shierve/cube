use std::fmt;
use std::str::FromStr;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MoveBase {
    U,
    R,
    F,
    D,
    L,
    B, // Face moves
    M,
    E,
    S, // Slice moves
    Uw,
    Rw,
    Fw,
    Dw,
    Lw,
    Bw, // Wide moves
    X,
    Y,
    Z, // Cube rotations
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

    /// Parses a move in standard notation, such as `R`, `U'`, `F2`, `Rw` or `x`.
    ///
    /// # Panics
    ///
    /// Panics if `s` is not a valid move. Use [`str::parse`] to handle errors.
    pub fn from_string(s: &str) -> Move {
        s.parse().unwrap_or_else(|e| panic!("{e}"))
    }

    pub fn reverse(&self) -> Move {
        let suffix = match self.suffix {
            MoveSuffix::None => MoveSuffix::Prime,
            MoveSuffix::Prime => MoveSuffix::None,
            MoveSuffix::Double => MoveSuffix::Double,
        };
        Move::new(self.base, suffix)
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let base = match self.base {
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
        let suffix = match self.suffix {
            MoveSuffix::None => "",
            MoveSuffix::Prime => "'",
            MoveSuffix::Double => "2",
        };
        write!(f, "{base}{suffix}")
    }
}

/// Error returned when parsing a move or an algorithm fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseMoveError(String);

impl fmt::Display for ParseMoveError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "invalid move: {:?}", self.0)
    }
}

impl std::error::Error for ParseMoveError {}

impl FromStr for Move {
    type Err = ParseMoveError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || ParseMoveError(s.to_string());
        let mut chars = s.chars();
        let first = chars.next().ok_or_else(error)?;
        let mut rest = chars.as_str();
        let wide = rest.starts_with('w');
        if wide {
            rest = &rest[1..];
        }
        let base = match (first, wide) {
            ('U', false) => MoveBase::U,
            ('D', false) => MoveBase::D,
            ('F', false) => MoveBase::F,
            ('B', false) => MoveBase::B,
            ('R', false) => MoveBase::R,
            ('L', false) => MoveBase::L,
            ('U', true) | ('u', false) => MoveBase::Uw,
            ('D', true) | ('d', false) => MoveBase::Dw,
            ('F', true) | ('f', false) => MoveBase::Fw,
            ('B', true) | ('b', false) => MoveBase::Bw,
            ('R', true) | ('r', false) => MoveBase::Rw,
            ('L', true) | ('l', false) => MoveBase::Lw,
            ('M', false) => MoveBase::M,
            ('E', false) => MoveBase::E,
            ('S', false) => MoveBase::S,
            ('x' | 'X', false) => MoveBase::X,
            ('y' | 'Y', false) => MoveBase::Y,
            ('z' | 'Z', false) => MoveBase::Z,
            _ => return Err(error()),
        };
        let suffix = match rest {
            "" => MoveSuffix::None,
            "'" => MoveSuffix::Prime,
            "2" | "2'" => MoveSuffix::Double,
            _ => return Err(error()),
        };
        Ok(Move::new(base, suffix))
    }
}

// ----- ALGORITHM ----- //

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Algorithm {
    pub moves: Vec<Move>,
}

impl Algorithm {
    pub fn new() -> Self {
        Algorithm { moves: Vec::new() }
    }

    pub fn add_move(&mut self, m: Move) {
        self.moves.push(m);
    }

    /// Parses moves separated by whitespace. Parentheses are ignored.
    ///
    /// # Panics
    ///
    /// Panics if a move is not valid. Use [`str::parse`] to handle errors.
    pub fn from_string(s: &str) -> Algorithm {
        s.parse().unwrap_or_else(|e| panic!("{e}"))
    }

    pub fn reverse(&self) -> Algorithm {
        let mut moves = Vec::new();
        for m in self.moves.iter().rev() {
            moves.push(m.reverse());
        }
        Algorithm { moves }
    }

    pub fn concat(&self, other: &Algorithm) -> Algorithm {
        let mut moves = self.moves.clone();
        moves.extend(other.moves.clone());
        Algorithm { moves }
    }
}

impl Default for Algorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Algorithm {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, m) in self.moves.iter().enumerate() {
            if i > 0 {
                f.write_str(" ")?;
            }
            write!(f, "{m}")?;
        }
        Ok(())
    }
}

impl FromStr for Algorithm {
    type Err = ParseMoveError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let moves = s
            .replace(['(', ')'], " ")
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        Ok(Algorithm { moves })
    }
}

#[cfg(test)]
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
        assert_eq!(
            alg.to_string(),
            "x R L U F' B2 D2 y2 z' S M2 E' Fw Bw' Rw2 Lw'"
        );
        let alg = Algorithm::from_string("R2' (M Rw2' r2') u2 R' Uw' (Dw' f2')");
        assert_eq!(alg.to_string(), "R2 M Rw2 Rw2 Uw2 R' Uw' Dw' Fw2");
    }

    #[test]
    fn test_reverse() {
        let alg = Algorithm::from_string("x R L U F' B2 D2 y2 z' S M2 E' Fw Bw' r2' l'");
        let alg_rev = alg.reverse();
        assert_eq!(
            alg_rev.to_string(),
            "Lw Rw2 Bw Fw' E M2 S' z y2 D2 B2 F U' L' R' x'"
        );
    }
}
