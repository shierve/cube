//! Rubik's cube model and solvers.
//!
//! The main feature is a [Kociemba two-phase solver](solvers::kociemba::solver::KociembaSolver),
//! which finds near-optimal solutions (usually 20 moves or fewer) in a few milliseconds.
//!
//! ```no_run
//! use cube::{Algorithm, Cube};
//! use cube::solvers::kociemba::solver::KociembaSolver;
//! use cube::solvers::solver::Solver;
//!
//! let mut cube = Cube::new();
//! cube.apply_algorithm(&Algorithm::from_string("R U R' U' F2 D L2 B'"));
//! let solution = KociembaSolver::new().solve(&cube, Some(20), Some(100)).unwrap();
//! println!("{}", solution.solution);
//! ```

// Pieces and slots are named in cube notation (URF, UFL, ...), and the coordinate
// code indexes several arrays by position, which is clearer with index loops.
#![forbid(unsafe_code)]
#![allow(clippy::upper_case_acronyms, clippy::needless_range_loop)]

pub mod algorithm;
pub mod cube;
pub mod scramblers;
pub mod solvers;
mod utils;

pub use crate::algorithm::{Algorithm, Move, MoveBase, MoveSuffix, ParseMoveError};
pub use crate::cube::{Corner, Cube, Edge, Face};
