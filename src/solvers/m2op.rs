//! M2/OP blindfolded method. Work in progress: memo generation is not implemented yet.
#![allow(dead_code)]

use crate::cube::*;
use crate::solvers::solver::*;

// Declare sticker -> label mappings
// URF, UFL, ULB, UBR,
// DFR, DLF, DBL, DRB,
// UR, UF, UL, UB,
// DR, DF, DL, DB,
// FR, FL, BL, BR,

enum CornerSticker {
    ULB,
    UBR,
    URF,
    UFL,
    LUB,
    LUF,
    LDF,
    LDB,
    FUL,
    FUR,
    FDR,
    FDL,
    RUF,
    RUB,
    RDB,
    RDF,
    BUR,
    BUL,
    BDL,
    BDR,
    DLF,
    DFR,
    DRB,
    DBL,
}

enum EdgeSticker {
    UB,
    UR,
    UF,
    UL,
    LU,
    LF,
    LD,
    LB,
    FU,
    FR,
    FD,
    FL,
    RU,
    RB,
    RD,
    RF,
    BU,
    BL,
    BD,
    BR,
    DF,
    DR,
    DB,
    DL,
}

fn face_from_order(order: u8) -> Face {
    match order {
        0 => Face::U,
        1 => Face::L,
        2 => Face::F,
        3 => Face::R,
        4 => Face::B,
        5 => Face::D,
        _ => Face::U,
    }
}

fn corner_sticker_index(cs: &CornerSticker) -> u8 {
    match cs {
        CornerSticker::ULB => 0,
        CornerSticker::UBR => 1,
        CornerSticker::URF => 2,
        CornerSticker::UFL => 3,
        CornerSticker::LUB => 4,
        CornerSticker::LUF => 5,
        CornerSticker::LDF => 6,
        CornerSticker::LDB => 7,
        CornerSticker::FUL => 8,
        CornerSticker::FUR => 9,
        CornerSticker::FDR => 10,
        CornerSticker::FDL => 11,
        CornerSticker::RUF => 12,
        CornerSticker::RUB => 13,
        CornerSticker::RDB => 14,
        CornerSticker::RDF => 15,
        CornerSticker::BUR => 16,
        CornerSticker::BUL => 17,
        CornerSticker::BDL => 18,
        CornerSticker::BDR => 19,
        CornerSticker::DLF => 20,
        CornerSticker::DFR => 21,
        CornerSticker::DRB => 22,
        CornerSticker::DBL => 23,
    }
}

fn edge_sticker_index(es: &EdgeSticker) -> u8 {
    match es {
        EdgeSticker::UB => 0,
        EdgeSticker::UR => 1,
        EdgeSticker::UF => 2,
        EdgeSticker::UL => 3,
        EdgeSticker::LU => 4,
        EdgeSticker::LF => 5,
        EdgeSticker::LD => 6,
        EdgeSticker::LB => 7,
        EdgeSticker::FU => 8,
        EdgeSticker::FR => 9,
        EdgeSticker::FD => 10,
        EdgeSticker::FL => 11,
        EdgeSticker::RU => 12,
        EdgeSticker::RB => 13,
        EdgeSticker::RD => 14,
        EdgeSticker::RF => 15,
        EdgeSticker::BU => 16,
        EdgeSticker::BL => 17,
        EdgeSticker::BD => 18,
        EdgeSticker::BR => 19,
        EdgeSticker::DF => 20,
        EdgeSticker::DR => 21,
        EdgeSticker::DB => 22,
        EdgeSticker::DL => 23,
    }
}

fn edge_sticker_to_face_num(edge: &EdgeSticker) -> (Face, u8) {
    // get the edge integer value
    let edge_val = edge_sticker_index(edge);
    // get the face number
    let face = edge_val / 4;
    // get the sticker number
    let sticker = (edge_val % 4) * 2 + 1;
    (face_from_order(face), sticker)
}

fn corner_sticker_to_face_num(corner: &CornerSticker) -> (Face, u8) {
    // get the corner integer value
    let corner_val = corner_sticker_index(corner);
    // get the face number
    let face = corner_val / 4;
    // get the sticker number
    let sticker = (corner_val % 4) * 2;
    (face_from_order(face), sticker)
}

// fn get_label_at_label(cube: &Cube, label: char) -> char {
//     // TODO:
// }

pub struct M2OPSolver {
    corner_memo: Vec<char>,
    edge_memo: Vec<char>,
}

impl M2OPSolver {
    pub fn new() -> Self {
        M2OPSolver {
            corner_memo: Vec::new(),
            edge_memo: Vec::new(),
        }
    }

    pub fn get_corner_memo(&self) -> &Vec<char> {
        &self.corner_memo
    }

    pub fn get_edge_memo(&self) -> &Vec<char> {
        &self.edge_memo
    }

    pub fn memo(&mut self, _cube: &Cube) {
        self.corner_memo = Vec::new();
        self.edge_memo = Vec::new();
    }
}

impl Default for M2OPSolver {
    fn default() -> Self {
        Self::new()
    }
}

impl Solver for M2OPSolver {
    fn solve(
        &self,
        _cube: &Cube,
        _length: Option<usize>,
        _max_time_ms: Option<usize>,
    ) -> Option<Solution> {
        // TODO: memo -> execute
        None
    }
}
