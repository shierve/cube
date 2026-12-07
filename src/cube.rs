use std::fmt;

use rand::seq::SliceRandom;
use rand::Rng;

use crate::algorithm::*;
use crate::utils::*;

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Face {
    U,
    R,
    F,
    D,
    L,
    B,
}

impl Face {
    pub fn opposite(&self) -> Face {
        match self {
            Face::U => Face::D,
            Face::R => Face::L,
            Face::F => Face::B,
            Face::D => Face::U,
            Face::L => Face::R,
            Face::B => Face::F,
        }
    }

    pub fn from_index(i: usize) -> Face {
        match i {
            0 => Face::U,
            1 => Face::R,
            2 => Face::F,
            3 => Face::D,
            4 => Face::L,
            5 => Face::B,
            _ => Face::U,
        }
    }

    pub fn index(&self) -> usize {
        match self {
            Face::U => 0,
            Face::R => 1,
            Face::F => 2,
            Face::D => 3,
            Face::L => 4,
            Face::B => 5,
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub enum Edge {
    UR,
    UF,
    UL,
    UB,
    DR,
    DF,
    DL,
    DB,
    FR,
    FL,
    BL,
    BR,
}

impl Edge {
    pub fn index(&self) -> usize {
        *self as usize
    }

    pub fn from_index(i: usize) -> Edge {
        match i {
            0 => Edge::UR,
            1 => Edge::UF,
            2 => Edge::UL,
            3 => Edge::UB,
            4 => Edge::DR,
            5 => Edge::DF,
            6 => Edge::DL,
            7 => Edge::DB,
            8 => Edge::FR,
            9 => Edge::FL,
            10 => Edge::BL,
            11 => Edge::BR,
            _ => Edge::UR,
        }
    }

    pub fn iter() -> impl Iterator<Item = Edge> {
        [
            Edge::UR,
            Edge::UF,
            Edge::UL,
            Edge::UB,
            Edge::DR,
            Edge::DF,
            Edge::DL,
            Edge::DB,
            Edge::FR,
            Edge::FL,
            Edge::BL,
            Edge::BR,
        ]
        .iter()
        .copied()
    }

    pub fn string(&self) -> String {
        match self {
            Edge::UR => "UR",
            Edge::UF => "UF",
            Edge::UL => "UL",
            Edge::UB => "UB",
            Edge::DR => "DR",
            Edge::DF => "DF",
            Edge::DL => "DL",
            Edge::DB => "DB",
            Edge::FR => "FR",
            Edge::FL => "FL",
            Edge::BL => "BL",
            Edge::BR => "BR",
        }
        .to_string()
    }

    pub fn faces(&self) -> [Face; 2] {
        match self {
            // First face is the face shown on U/D or F/B when oriented
            Edge::UR => [Face::U, Face::R],
            Edge::UF => [Face::U, Face::F],
            Edge::UL => [Face::U, Face::L],
            Edge::UB => [Face::U, Face::B],
            Edge::DR => [Face::D, Face::R],
            Edge::DF => [Face::D, Face::F],
            Edge::DL => [Face::D, Face::L],
            Edge::DB => [Face::D, Face::B],
            Edge::FR => [Face::F, Face::R],
            Edge::FL => [Face::F, Face::L],
            Edge::BL => [Face::B, Face::L],
            Edge::BR => [Face::B, Face::R],
        }
    }

    pub fn from_faces(f1: Face, f2: Face) -> Edge {
        let mut f1 = f1;
        let mut f2 = f2;
        if f2 == Face::U || f2 == Face::D || f1 == Face::R || f1 == Face::L {
            std::mem::swap(&mut f1, &mut f2);
        }
        match (f1, f2) {
            (Face::U, Face::R) => Edge::UR,
            (Face::U, Face::F) => Edge::UF,
            (Face::U, Face::L) => Edge::UL,
            (Face::U, Face::B) => Edge::UB,
            (Face::D, Face::R) => Edge::DR,
            (Face::D, Face::F) => Edge::DF,
            (Face::D, Face::L) => Edge::DL,
            (Face::D, Face::B) => Edge::DB,
            (Face::F, Face::R) => Edge::FR,
            (Face::F, Face::L) => Edge::FL,
            (Face::B, Face::L) => Edge::BL,
            (Face::B, Face::R) => Edge::BR,
            _ => Edge::UF,
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub enum Corner {
    URF,
    UFL,
    ULB,
    UBR,
    DFR,
    DLF,
    DBL,
    DRB,
}

impl Corner {
    pub fn index(&self) -> usize {
        *self as usize
    }

    pub fn from_index(i: usize) -> Corner {
        match i {
            0 => Corner::URF,
            1 => Corner::UFL,
            2 => Corner::ULB,
            3 => Corner::UBR,
            4 => Corner::DFR,
            5 => Corner::DLF,
            6 => Corner::DBL,
            7 => Corner::DRB,
            _ => Corner::URF,
        }
    }

    pub fn faces(&self) -> [Face; 3] {
        match self {
            // First face is U / D
            // Second face is the one that U / D faces in orientation 1
            // Second face is the one that U / D faces in orientation 2
            Corner::URF => [Face::U, Face::R, Face::F],
            Corner::UFL => [Face::U, Face::F, Face::L],
            Corner::ULB => [Face::U, Face::L, Face::B],
            Corner::UBR => [Face::U, Face::B, Face::R],
            Corner::DFR => [Face::D, Face::F, Face::R],
            Corner::DLF => [Face::D, Face::L, Face::F],
            Corner::DBL => [Face::D, Face::B, Face::L],
            Corner::DRB => [Face::D, Face::R, Face::B],
        }
    }

    pub fn iter() -> impl Iterator<Item = Corner> {
        [
            Corner::URF,
            Corner::UFL,
            Corner::ULB,
            Corner::UBR,
            Corner::DFR,
            Corner::DLF,
            Corner::DBL,
            Corner::DRB,
        ]
        .iter()
        .copied()
    }

    pub fn string(&self) -> String {
        match self {
            Corner::URF => "URF",
            Corner::UFL => "UFL",
            Corner::UBR => "UBR",
            Corner::ULB => "ULB",
            Corner::DFR => "DFR",
            Corner::DLF => "DLF",
            Corner::DRB => "DRB",
            Corner::DBL => "DBL",
        }
        .to_string()
    }

    pub fn from_faces(f1: Face, f2: Face, f3: Face) -> Corner {
        let u = f1 == Face::U || f2 == Face::U || f3 == Face::U;
        let f = f1 == Face::F || f2 == Face::F || f3 == Face::F;
        let r = f1 == Face::R || f2 == Face::R || f3 == Face::R;
        match (u, f, r) {
            (true, true, true) => Corner::URF,
            (true, true, false) => Corner::UFL,
            (true, false, true) => Corner::UBR,
            (true, false, false) => Corner::ULB,
            (false, true, true) => Corner::DFR,
            (false, true, false) => Corner::DLF,
            (false, false, true) => Corner::DRB,
            (false, false, false) => Corner::DBL,
        }
    }

    // Useful functions for corner orientation twists (inefficient for big b values)
    pub fn sub_mod_3(a: u8, b: u8) -> u8 {
        let mut a = a;
        for _ in 0..b {
            a = match a {
                0 => 2,
                1 => 0,
                2 => 1,
                _ => 0,
            }
        }
        a
    }

    pub fn add_mod_3(a: u8, b: u8) -> u8 {
        let mut a = a;
        for _ in 0..b {
            a = match a {
                0 => 1,
                1 => 2,
                2 => 0,
                _ => 0,
            }
        }
        a
    }
}

#[derive(Debug, Copy, Clone)]
pub struct EdgePiece {
    pub id: Edge,
    pub oriented: bool,
}

impl EdgePiece {
    // Returns the face that the edge is showing to a particular face in a particular slot
    pub fn face_in_slot(&self, slot: Edge, face: Face) -> Face {
        let piece_faces = self.id.faces();
        // Is the face in the slot the oriented one? U/D or F/B
        let oriented_slot_face = slot.faces()[0] == face;
        let piece_face_index = if oriented_slot_face == self.oriented {
            0
        } else {
            1
        };
        piece_faces[piece_face_index]
    }
}

#[derive(Debug, Copy, Clone)]
pub struct CornerPiece {
    pub id: Corner,
    pub orientation: u8,
    // 0 -> U or D face is looking at U or D
    // 1 -> Twisted clockwise from 0 position
    // 2 -> Twisted counterclockwise from 0 position
}

impl CornerPiece {
    // Returns the face that the corner is showing to a particular face in a particular slot
    pub fn face_in_slot(&self, slot: Corner, face: Face) -> Face {
        let slot_faces = slot.faces();
        let piece_faces = self.id.faces();
        // find index of face in slot faces
        let mut slot_face_index = 0;
        for i in 0..3 {
            if slot_faces[i] == face {
                slot_face_index = i;
                break;
            }
        }
        let i = Corner::sub_mod_3(slot_face_index as u8, self.orientation);
        piece_faces[i as usize]
    }

    fn subtract_orientation(&mut self, n: u8) {
        self.orientation = Corner::sub_mod_3(self.orientation, n);
    }

    fn add_orientation(&mut self, n: u8) {
        self.orientation = Corner::add_mod_3(self.orientation, n);
    }
}

// ----- CUBE -----

#[derive(Debug, Copy, Clone)]
pub struct Cube {
    pub edges: [EdgePiece; 12], // Edge slots, in order: UR, UF, UL, UB, DR, DF, DL, DB, FR, FL, BL, BR
    pub corners: [CornerPiece; 8], // Corner slots, in order: URF, UFL, ULB, UBR, DFR, DLF, DBL, DRB
    pub orientation: (Face, Face), // Top and Front centers
    pub color_scheme: [char; 6], // Face colors, for display, in order U, R, F, D, L, B
}

impl Cube {
    pub const STANDARD_COLOR_SCHEME: [char; 6] = ['W', 'R', 'G', 'Y', 'O', 'B'];

    pub fn new() -> Self {
        Cube {
            edges: [
                EdgePiece {
                    id: Edge::UR,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::UF,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::UL,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::UB,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::DR,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::DF,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::DL,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::DB,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::FR,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::FL,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::BL,
                    oriented: true,
                },
                EdgePiece {
                    id: Edge::BR,
                    oriented: true,
                },
            ],
            corners: [
                CornerPiece {
                    id: Corner::URF,
                    orientation: 0,
                },
                CornerPiece {
                    id: Corner::UFL,
                    orientation: 0,
                },
                CornerPiece {
                    id: Corner::ULB,
                    orientation: 0,
                },
                CornerPiece {
                    id: Corner::UBR,
                    orientation: 0,
                },
                CornerPiece {
                    id: Corner::DFR,
                    orientation: 0,
                },
                CornerPiece {
                    id: Corner::DLF,
                    orientation: 0,
                },
                CornerPiece {
                    id: Corner::DBL,
                    orientation: 0,
                },
                CornerPiece {
                    id: Corner::DRB,
                    orientation: 0,
                },
            ],
            orientation: (Face::U, Face::F),
            color_scheme: Cube::STANDARD_COLOR_SCHEME,
        }
    }

    pub fn random() -> Self {
        let mut rng = rand::thread_rng();
        loop {
            let mut c = Cube::new();
            // Corner permutation
            let mut corners: Vec<Corner> = Corner::iter().collect();
            corners.shuffle(&mut rng);
            for (i, corner) in corners.iter().enumerate() {
                c.corners[i].id = *corner;
            }
            // Edge permutation
            let mut edges: Vec<Edge> = Edge::iter().collect();
            edges.shuffle(&mut rng);
            for (i, edge) in edges.iter().enumerate() {
                c.edges[i].id = *edge;
            }
            if !c.is_solvable() {
                continue;
            }
            // Corner orientation
            let mut t = 0;
            for i in 0..7 {
                let o = rng.gen_range(0..3);
                c.corners[i].orientation = o;
                t += o;
            }
            c.corners[7].orientation = if t % 3 == 0 { 0 } else { 3 - (t % 3) };
            if !c.is_solvable() {
                continue;
            }
            // Edge orientation
            t = 0;
            for i in 0..11 {
                let o = rng.gen_bool(0.5);
                c.edges[i].oriented = o;
                if o {
                    t += 1;
                }
            }
            c.edges[11].oriented = t % 2 != 0;

            if c.is_solvable() {
                return c;
            }
        }
    }

    // Reset cube to the solved state
    pub fn reset(&mut self) {
        self.edges = [
            EdgePiece {
                id: Edge::UR,
                oriented: true,
            },
            EdgePiece {
                id: Edge::UF,
                oriented: true,
            },
            EdgePiece {
                id: Edge::UL,
                oriented: true,
            },
            EdgePiece {
                id: Edge::UB,
                oriented: true,
            },
            EdgePiece {
                id: Edge::DR,
                oriented: true,
            },
            EdgePiece {
                id: Edge::DF,
                oriented: true,
            },
            EdgePiece {
                id: Edge::DL,
                oriented: true,
            },
            EdgePiece {
                id: Edge::DB,
                oriented: true,
            },
            EdgePiece {
                id: Edge::FR,
                oriented: true,
            },
            EdgePiece {
                id: Edge::FL,
                oriented: true,
            },
            EdgePiece {
                id: Edge::BL,
                oriented: true,
            },
            EdgePiece {
                id: Edge::BR,
                oriented: true,
            },
        ];
        self.corners = [
            CornerPiece {
                id: Corner::URF,
                orientation: 0,
            },
            CornerPiece {
                id: Corner::UFL,
                orientation: 0,
            },
            CornerPiece {
                id: Corner::ULB,
                orientation: 0,
            },
            CornerPiece {
                id: Corner::UBR,
                orientation: 0,
            },
            CornerPiece {
                id: Corner::DFR,
                orientation: 0,
            },
            CornerPiece {
                id: Corner::DLF,
                orientation: 0,
            },
            CornerPiece {
                id: Corner::DBL,
                orientation: 0,
            },
            CornerPiece {
                id: Corner::DRB,
                orientation: 0,
            },
        ];
        self.orientation = (Face::U, Face::F);
    }

    pub fn from_pieces(edges: [EdgePiece; 12], corners: [CornerPiece; 8]) -> Self {
        Cube {
            edges,
            corners,
            orientation: (Face::U, Face::F),
            color_scheme: Cube::STANDARD_COLOR_SCHEME,
        }
    }

    // Return the number of the sticker in a given face for a given slot
    fn sticker_in_face(face: Face, slot: Either<Corner, Edge>) -> u8 {
        match face {
            Face::U => match slot {
                Either::Left(corner) => match corner {
                    Corner::ULB => 0,
                    Corner::UBR => 2,
                    Corner::URF => 4,
                    Corner::UFL => 6,
                    _ => 0,
                },
                Either::Right(edge) => match edge {
                    Edge::UB => 1,
                    Edge::UR => 3,
                    Edge::UF => 5,
                    Edge::UL => 7,
                    _ => 0,
                },
            },
            Face::L => match slot {
                Either::Left(corner) => match corner {
                    Corner::ULB => 0,
                    Corner::UFL => 2,
                    Corner::DLF => 4,
                    Corner::DBL => 6,
                    _ => 0,
                },
                Either::Right(edge) => match edge {
                    Edge::UL => 1,
                    Edge::FL => 3,
                    Edge::DL => 5,
                    Edge::BL => 7,
                    _ => 0,
                },
            },
            Face::F => match slot {
                Either::Left(corner) => match corner {
                    Corner::UFL => 0,
                    Corner::URF => 2,
                    Corner::DFR => 4,
                    Corner::DLF => 6,
                    _ => 0,
                },
                Either::Right(edge) => match edge {
                    Edge::UF => 1,
                    Edge::FR => 3,
                    Edge::DF => 5,
                    Edge::FL => 7,
                    _ => 0,
                },
            },
            Face::R => match slot {
                Either::Left(corner) => match corner {
                    Corner::URF => 0,
                    Corner::UBR => 2,
                    Corner::DRB => 4,
                    Corner::DFR => 6,
                    _ => 0,
                },
                Either::Right(edge) => match edge {
                    Edge::UR => 1,
                    Edge::BR => 3,
                    Edge::DR => 5,
                    Edge::FR => 7,
                    _ => 0,
                },
            },
            Face::B => match slot {
                Either::Left(corner) => match corner {
                    Corner::UBR => 0,
                    Corner::ULB => 2,
                    Corner::DBL => 4,
                    Corner::DRB => 6,
                    _ => 0,
                },
                Either::Right(edge) => match edge {
                    Edge::UB => 1,
                    Edge::BL => 3,
                    Edge::DB => 5,
                    Edge::BR => 7,
                    _ => 0,
                },
            },
            Face::D => match slot {
                Either::Left(corner) => match corner {
                    Corner::DLF => 0,
                    Corner::DFR => 2,
                    Corner::DRB => 4,
                    Corner::DBL => 6,
                    _ => 0,
                },
                Either::Right(edge) => match edge {
                    Edge::DF => 1,
                    Edge::DR => 3,
                    Edge::DB => 5,
                    Edge::DL => 7,
                    _ => 0,
                },
            },
        }
    }

    pub fn from_string(s: &str, color_scheme: [char; 6]) -> Self {
        fn color_to_face(color: char, color_scheme: [char; 6]) -> Face {
            for i in 0..6 {
                if color_scheme[i] == color {
                    return Face::from_index(i);
                }
            }
            Face::U
        }
        fn face_order(face: Face) -> u8 {
            match face {
                Face::U => 0,
                Face::L => 1,
                Face::F => 2,
                Face::R => 3,
                Face::B => 4,
                Face::D => 5,
            }
        }
        fn get_face_at_sticker_rel(
            s: &str,
            face: Face,
            sticker: u8,
            color_scheme: [char; 6],
        ) -> Face {
            let sticker_pos = face_order(face) * 9 + sticker;
            let color = s.chars().nth(sticker_pos as usize).unwrap();
            color_to_face(color, color_scheme)
        }

        // Get Orientation
        let u_sticker = get_face_at_sticker_rel(s, Face::U, 8, color_scheme);
        let f_sticker = get_face_at_sticker_rel(s, Face::F, 8, color_scheme);
        // Create Cube in given orientation
        let mut cube = Cube::new();
        cube.orientation = (u_sticker, f_sticker);
        cube.color_scheme = color_scheme;

        // For each slot, find out the piece and orientation
        for slot in Corner::iter() {
            let slot_abs = cube.corner_slot_abs(slot);
            let ud_sticker = get_face_at_sticker_rel(
                s,
                slot.faces()[0],
                Cube::sticker_in_face(slot.faces()[0], Either::Left(slot)),
                color_scheme,
            );
            let o1_sticker = get_face_at_sticker_rel(
                s,
                slot.faces()[1],
                Cube::sticker_in_face(slot.faces()[1], Either::Left(slot)),
                color_scheme,
            );
            let o2_sticker = get_face_at_sticker_rel(
                s,
                slot.faces()[2],
                Cube::sticker_in_face(slot.faces()[2], Either::Left(slot)),
                color_scheme,
            );

            let corner_id = Corner::from_faces(ud_sticker, o1_sticker, o2_sticker);
            let oriented_face = corner_id.faces()[0];

            let oriented_face_faces: Face = if ud_sticker == oriented_face {
                cube.face_abs(slot.faces()[0])
            } else if o1_sticker == oriented_face {
                cube.face_abs(slot.faces()[1])
            } else {
                cube.face_abs(slot.faces()[2])
            };

            let orientation = if oriented_face_faces == slot_abs.faces()[0] {
                0
            } else if oriented_face_faces == slot_abs.faces()[1] {
                1
            } else {
                2
            };

            let corner = CornerPiece {
                id: corner_id,
                orientation,
            };
            cube.corners[slot_abs.index()] = corner;
        }

        for slot in Edge::iter() {
            let slot_abs = cube.edge_slot_abs(slot);
            let o_sticker = get_face_at_sticker_rel(
                s,
                slot.faces()[0],
                Cube::sticker_in_face(slot.faces()[0], Either::Right(slot)),
                color_scheme,
            );
            let no_sticker = get_face_at_sticker_rel(
                s,
                slot.faces()[1],
                Cube::sticker_in_face(slot.faces()[1], Either::Right(slot)),
                color_scheme,
            );

            let mut oriented = true;
            let edge_id = Edge::from_faces(o_sticker, no_sticker);
            let oriented_face = edge_id.faces()[0];

            let oriented_face_faces = if o_sticker == oriented_face {
                cube.face_abs(slot.faces()[0])
            } else {
                cube.face_abs(slot.faces()[1])
            };
            if oriented_face_faces != slot_abs.faces()[0] {
                oriented = false;
            }

            let edge = EdgePiece {
                id: edge_id,
                oriented,
            };
            cube.edges[slot_abs.index()] = edge;
        }
        cube
    }

    pub fn turn_face(&mut self, face: Face, dir: MoveSuffix) {
        let face = self.face_abs(face);
        match face {
            Face::U => match dir {
                MoveSuffix::None => self.u(),
                MoveSuffix::Prime => self.u_prime(),
                MoveSuffix::Double => self.u2(),
            },
            Face::D => match dir {
                MoveSuffix::None => self.d(),
                MoveSuffix::Prime => self.d_prime(),
                MoveSuffix::Double => self.d2(),
            },
            Face::F => match dir {
                MoveSuffix::None => self.f(),
                MoveSuffix::Prime => self.f_prime(),
                MoveSuffix::Double => self.f2(),
            },
            Face::B => match dir {
                MoveSuffix::None => self.b(),
                MoveSuffix::Prime => self.b_prime(),
                MoveSuffix::Double => self.b2(),
            },
            Face::R => match dir {
                MoveSuffix::None => self.r(),
                MoveSuffix::Prime => self.r_prime(),
                MoveSuffix::Double => self.r2(),
            },
            Face::L => match dir {
                MoveSuffix::None => self.l(),
                MoveSuffix::Prime => self.l_prime(),
                MoveSuffix::Double => self.l2(),
            },
        }
    }

    pub fn apply_move(&mut self, mv: &Move) {
        match mv.base {
            // Rotations
            MoveBase::X => match mv.suffix {
                MoveSuffix::None => {
                    self.x();
                }
                MoveSuffix::Prime => {
                    self.x_prime();
                }
                MoveSuffix::Double => {
                    self.x2();
                }
            },
            MoveBase::Y => match mv.suffix {
                MoveSuffix::None => {
                    self.y();
                }
                MoveSuffix::Prime => {
                    self.y_prime();
                }
                MoveSuffix::Double => {
                    self.y2();
                }
            },
            MoveBase::Z => match mv.suffix {
                MoveSuffix::None => {
                    self.z();
                }
                MoveSuffix::Prime => {
                    self.z_prime();
                }
                MoveSuffix::Double => {
                    self.z2();
                }
            },
            // Slices
            MoveBase::M => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::R, MoveSuffix::None);
                    self.turn_face(Face::L, MoveSuffix::Prime);
                    self.x_prime();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::R, MoveSuffix::Prime);
                    self.turn_face(Face::L, MoveSuffix::None);
                    self.x();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::R, MoveSuffix::Double);
                    self.turn_face(Face::L, MoveSuffix::Double);
                    self.x2();
                }
            },
            MoveBase::E => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::U, MoveSuffix::None);
                    self.turn_face(Face::D, MoveSuffix::Prime);
                    self.y_prime();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::U, MoveSuffix::Prime);
                    self.turn_face(Face::D, MoveSuffix::None);
                    self.y();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::U, MoveSuffix::Double);
                    self.turn_face(Face::D, MoveSuffix::Double);
                    self.y2();
                }
            },
            MoveBase::S => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::F, MoveSuffix::Prime);
                    self.turn_face(Face::B, MoveSuffix::None);
                    self.z();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::F, MoveSuffix::None);
                    self.turn_face(Face::B, MoveSuffix::Prime);
                    self.z_prime();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::F, MoveSuffix::Double);
                    self.turn_face(Face::B, MoveSuffix::Double);
                    self.z2();
                }
            },
            // Wide moves
            MoveBase::Uw => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::D, MoveSuffix::None);
                    self.y();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::D, MoveSuffix::Prime);
                    self.y_prime();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::D, MoveSuffix::Double);
                    self.y2();
                }
            },
            MoveBase::Dw => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::U, MoveSuffix::None);
                    self.y_prime();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::U, MoveSuffix::Prime);
                    self.y();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::U, MoveSuffix::Double);
                    self.y2();
                }
            },
            MoveBase::Rw => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::L, MoveSuffix::None);
                    self.x();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::L, MoveSuffix::Prime);
                    self.x_prime();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::L, MoveSuffix::Double);
                    self.x2();
                }
            },
            MoveBase::Lw => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::R, MoveSuffix::None);
                    self.x_prime();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::R, MoveSuffix::Prime);
                    self.x();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::R, MoveSuffix::Double);
                    self.x2();
                }
            },
            MoveBase::Fw => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::B, MoveSuffix::None);
                    self.z();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::B, MoveSuffix::Prime);
                    self.z_prime();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::B, MoveSuffix::Double);
                    self.z2();
                }
            },
            MoveBase::Bw => match mv.suffix {
                MoveSuffix::None => {
                    self.turn_face(Face::F, MoveSuffix::None);
                    self.z_prime();
                }
                MoveSuffix::Prime => {
                    self.turn_face(Face::F, MoveSuffix::Prime);
                    self.z();
                }
                MoveSuffix::Double => {
                    self.turn_face(Face::F, MoveSuffix::Double);
                    self.z2();
                }
            },
            // Single face moves
            MoveBase::U => {
                self.turn_face(Face::U, mv.suffix);
            }
            MoveBase::D => {
                self.turn_face(Face::D, mv.suffix);
            }
            MoveBase::F => {
                self.turn_face(Face::F, mv.suffix);
            }
            MoveBase::B => {
                self.turn_face(Face::B, mv.suffix);
            }
            MoveBase::R => {
                self.turn_face(Face::R, mv.suffix);
            }
            MoveBase::L => {
                self.turn_face(Face::L, mv.suffix);
            }
        }
    }

    pub fn apply_algorithm(&mut self, alg: &Algorithm) {
        for move_ in alg.moves.iter() {
            self.apply_move(move_);
        }
    }

    pub fn apply_algorithm_str(&mut self, alg: &str) {
        let alg = Algorithm::from_string(alg);
        self.apply_algorithm(&alg);
    }

    // ----- DISPLAY FUNCTIONS ----- //

    // Translates a face to the equivalent face on the standard orientation
    fn face_abs(&self, face: Face) -> Face {
        match face {
            Face::U => self.orientation.0,
            Face::D => self.orientation.0.opposite(),
            Face::F => self.orientation.1,
            Face::B => self.orientation.1.opposite(),
            Face::R => self.right_center(),
            Face::L => self.right_center().opposite(),
        }
    }

    /// Inverse of `face_abs`: the face which, in the cube's current orientation,
    /// is at the absolute face `abs`.
    pub fn face_rel(&self, abs: Face) -> Face {
        [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B]
            .into_iter()
            .find(|&f| self.face_abs(f) == abs)
            .expect("face_abs is a bijection for a valid orientation")
    }

    // Translates an edge slot to the equivalent slot in the standard orientation
    fn edge_slot_abs(&self, slot: Edge) -> Edge {
        let [f1, f2] = slot.faces();
        let f1_abs = self.face_abs(f1);
        let f2_abs = self.face_abs(f2);
        Edge::from_faces(f1_abs, f2_abs)
    }

    // Translates a corner slot to the equivalent slot in the standard orientation
    fn corner_slot_abs(&self, slot: Corner) -> Corner {
        let [f1, f2, f3] = slot.faces();
        let f1_abs = self.face_abs(f1);
        let f2_abs = self.face_abs(f2);
        let f3_abs = self.face_abs(f3);
        Corner::from_faces(f1_abs, f2_abs, f3_abs)
    }

    // Returns the color of a sticker in a face, in abs orientation
    pub fn color_at_sticker_abs(&self, face: Face, sticker: u8) -> char {
        // Stickers in a face are numbered from 0 to 8, starting from the top left corner:
        // 0 1 2
        // 7 8 3
        // 6 5 4
        if sticker == 8 {
            return self.color_scheme[face.index()];
        }
        let slot: Either<Corner, Edge> = match face {
            Face::U => [
                Either::Left(Corner::ULB),
                Either::Right(Edge::UB),
                Either::Left(Corner::UBR),
                Either::Right(Edge::UR),
                Either::Left(Corner::URF),
                Either::Right(Edge::UF),
                Either::Left(Corner::UFL),
                Either::Right(Edge::UL),
            ][sticker as usize],
            Face::D => [
                Either::Left(Corner::DLF),
                Either::Right(Edge::DF),
                Either::Left(Corner::DFR),
                Either::Right(Edge::DR),
                Either::Left(Corner::DRB),
                Either::Right(Edge::DB),
                Either::Left(Corner::DBL),
                Either::Right(Edge::DL),
            ][sticker as usize],
            Face::F => [
                Either::Left(Corner::UFL),
                Either::Right(Edge::UF),
                Either::Left(Corner::URF),
                Either::Right(Edge::FR),
                Either::Left(Corner::DFR),
                Either::Right(Edge::DF),
                Either::Left(Corner::DLF),
                Either::Right(Edge::FL),
            ][sticker as usize],
            Face::B => [
                Either::Left(Corner::UBR),
                Either::Right(Edge::UB),
                Either::Left(Corner::ULB),
                Either::Right(Edge::BL),
                Either::Left(Corner::DBL),
                Either::Right(Edge::DB),
                Either::Left(Corner::DRB),
                Either::Right(Edge::BR),
            ][sticker as usize],
            Face::R => [
                Either::Left(Corner::URF),
                Either::Right(Edge::UR),
                Either::Left(Corner::UBR),
                Either::Right(Edge::BR),
                Either::Left(Corner::DRB),
                Either::Right(Edge::DR),
                Either::Left(Corner::DFR),
                Either::Right(Edge::FR),
            ][sticker as usize],
            Face::L => [
                Either::Left(Corner::ULB),
                Either::Right(Edge::UL),
                Either::Left(Corner::UFL),
                Either::Right(Edge::FL),
                Either::Left(Corner::DLF),
                Either::Right(Edge::DL),
                Either::Left(Corner::DBL),
                Either::Right(Edge::BL),
            ][sticker as usize],
        };
        match slot {
            Either::Left(corner_slot) => {
                let corner = self.corners[corner_slot.index()];
                let face = corner.face_in_slot(corner_slot, face);
                self.color_scheme[face as usize]
            }
            Either::Right(edge_slot) => {
                let edge = self.edges[edge_slot.index()];
                let face = edge.face_in_slot(edge_slot, face);
                self.color_scheme[face.index()]
            }
        }
    }

    pub fn color_at_sticker(&self, face: Face, sticker: u8) -> char {
        // Translate a face, sticker to the abs orientation
        let face_abs = self.face_abs(face);
        if sticker == 8 {
            return self.color_scheme[face_abs as usize];
        }
        let face_at_top = match face {
            Face::U => Face::B,
            Face::D => Face::F,
            Face::F => Face::U,
            Face::B => Face::U,
            Face::R => Face::U,
            Face::L => Face::U,
        };
        let top_face = self.face_abs(face_at_top);
        let addition = match face_abs {
            Face::U => match top_face {
                Face::F => 4,
                Face::B => 0,
                Face::R => 2,
                Face::L => 6,
                _ => 0,
            },
            Face::D => match top_face {
                Face::F => 0,
                Face::B => 4,
                Face::R => 2,
                Face::L => 6,
                _ => 0,
            },
            Face::F => match top_face {
                Face::U => 0,
                Face::D => 4,
                Face::R => 2,
                Face::L => 6,
                _ => 0,
            },
            Face::B => match top_face {
                Face::U => 0,
                Face::D => 4,
                Face::R => 6,
                Face::L => 2,
                _ => 0,
            },
            Face::R => match top_face {
                Face::U => 0,
                Face::D => 4,
                Face::F => 6,
                Face::B => 2,
                _ => 0,
            },
            Face::L => match top_face {
                Face::U => 0,
                Face::D => 4,
                Face::F => 2,
                Face::B => 6,
                _ => 0,
            },
        };
        let sticker_abs = (sticker + addition) % 8;
        self.color_at_sticker_abs(face_abs, sticker_abs)
    }

    pub fn to_string_abs(&self) -> String {
        let mut s = String::new();
        for f in [Face::U, Face::L, Face::F, Face::R, Face::B, Face::D].iter() {
            for i in 0..9 {
                s.push(self.color_at_sticker_abs(*f, i));
            }
        }
        s
    }

    pub fn debug(&self) -> String {
        let mut s = String::new();
        s.push_str("Edges: \n");
        let mut slot = 0;
        for edge in self.edges.iter() {
            s.push_str(&format!(
                "slot {:?}: {:?} {:?}\n",
                Edge::from_index(slot),
                edge.id.string(),
                edge.oriented
            ));
            slot += 1;
        }
        s.push_str("Corners: \n");
        slot = 0;
        for corner in self.corners.iter() {
            s.push_str(&format!(
                "slot {:?}: {:?} {:?}\n",
                Corner::from_index(slot),
                corner.id.string(),
                corner.orientation
            ));
            slot += 1;
        }
        s
    }

    pub fn to_pretty_string(&self) -> String {
        todo!("to_pretty_string");
    }

    // ----- UTIL FUNCTIONS ----- //

    /// The face whose center has `color` in the cube's color scheme.
    pub fn color_to_face(&self, color: char) -> Face {
        for i in 0..6 {
            if self.color_scheme[i] == color {
                return Face::from_index(i);
            }
        }
        Face::U
    }

    // returns the face that is at the right with the current orientation
    fn right_center(&self) -> Face {
        match self.orientation.0 {
            Face::U => match self.orientation.1 {
                Face::F => Face::R,
                Face::B => Face::L,
                Face::R => Face::B,
                Face::L => Face::F,
                _ => Face::U,
            },
            Face::D => match self.orientation.1 {
                Face::F => Face::L,
                Face::B => Face::R,
                Face::R => Face::F,
                Face::L => Face::B,
                _ => Face::U,
            },
            Face::R => match self.orientation.1 {
                Face::U => Face::F,
                Face::D => Face::B,
                Face::F => Face::D,
                Face::B => Face::U,
                _ => Face::U,
            },
            Face::L => match self.orientation.1 {
                Face::U => Face::B,
                Face::D => Face::F,
                Face::F => Face::U,
                Face::B => Face::D,
                _ => Face::U,
            },
            Face::F => match self.orientation.1 {
                Face::U => Face::L,
                Face::D => Face::R,
                Face::R => Face::U,
                Face::L => Face::D,
                _ => Face::U,
            },
            Face::B => match self.orientation.1 {
                Face::U => Face::R,
                Face::D => Face::L,
                Face::R => Face::D,
                Face::L => Face::U,
                _ => Face::U,
            },
        }
    }

    pub fn is_solved(&self) -> bool {
        // Corners
        for n in 0..8 {
            if self.corners[n].orientation != 0 || self.corners[n].id as usize != n {
                return false;
            }
        }
        // Edges
        for n in 0..12 {
            if !self.edges[n].oriented || self.edges[n].id as usize != n {
                return false;
            }
        }
        true
    }

    // Is a valid cube
    pub fn is_valid(&self) -> bool {
        // check that all edges are somewhere
        let mut edge_count = [0; 12];
        for n in 0..12 {
            edge_count[self.edges[n].id.index()] += 1;
        }
        for n in 0..12 {
            if edge_count[n] != 1 {
                return false;
            }
        }
        // check that all corners are somewhere
        let mut corner_count = [0; 8];
        for n in 0..8 {
            corner_count[self.corners[n].id as usize] += 1;
        }
        for n in 0..8 {
            if corner_count[n] != 1 {
                return false;
            }
        }
        // check that the corner orientation values are valid
        for n in 0..8 {
            if self.corners[n].orientation > 2 {
                return false;
            }
        }
        // check that the cube orientation is valid
        if self.orientation.0 == self.orientation.1 {
            return false;
        }
        if self.orientation.1 == self.orientation.0.opposite() {
            return false;
        }

        true
    }

    pub fn is_solvable(&self) -> bool {
        if !self.is_valid() {
            return false;
        }
        // check edge parity
        let mut edge_orientations = 0;
        for n in 0..12 {
            if !self.edges[n].oriented {
                edge_orientations += 1;
            }
        }
        if edge_orientations % 2 != 0 {
            return false;
        }
        // check corner parity
        let mut corner_orientations = 0;
        for n in 0..8 {
            corner_orientations += match self.corners[n].orientation {
                0 => 0,
                1 => 1,
                2 => -1,
                _ => 0,
            };
        }
        if corner_orientations % 3 != 0 {
            return false;
        }
        // permutation parity
        let mut cube_copy = *self;
        let mut swaps = 0;
        let mut i: i16 = 0;
        while i < 8 {
            if cube_copy.corners[i as usize].id as usize != i as usize {
                let dst = cube_copy.corners[i as usize].id as usize;
                cube_copy.corners.swap(i as usize, dst);
                swaps += 1;
                i -= 1;
            }
            i += 1;
        }
        i = 0;
        while i < 12 {
            if cube_copy.edges[i as usize].id as usize != i as usize {
                let dst = cube_copy.edges[i as usize].id as usize;
                cube_copy.edges.swap(i as usize, dst);
                swaps += 1;
                i -= 1;
            }
            i += 1;
        }

        if swaps % 2 != 0 {
            return false;
        }

        true
    }

    pub fn equals(&self, c: Cube) -> bool {
        // Corners
        for n in 0..8 {
            if self.corners[n].orientation != c.corners[n].orientation
                || self.corners[n].id as usize != c.corners[n].id as usize
            {
                return false;
            }
        }
        // Edges
        for n in 0..12 {
            if self.edges[n].oriented != c.edges[n].oriented
                || self.edges[n].id as usize != c.edges[n].id as usize
            {
                return false;
            }
        }
        true
    }

    // ----- TURN FUNCTIONS ----- //
    // Not taking orientation into considerations, always from standard orientation

    // Shifts edge positions to the right e1 -> e2 -> e3 -> e4
    fn swap_4_edges(&mut self, e1: Edge, e2: Edge, e3: Edge, e4: Edge) {
        let temp = self.edges[e4.index()];
        self.edges[e4.index()] = self.edges[e3.index()];
        self.edges[e3.index()] = self.edges[e2.index()];
        self.edges[e2.index()] = self.edges[e1.index()];
        self.edges[e1.index()] = temp;
    }

    // Shifts corner positions to the right c1 -> c2 -> c3 -> c4
    fn swap_4_corners(&mut self, c1: Corner, c2: Corner, c3: Corner, c4: Corner) {
        let temp = self.corners[c4.index()];
        self.corners[c4.index()] = self.corners[c3.index()];
        self.corners[c3.index()] = self.corners[c2.index()];
        self.corners[c2.index()] = self.corners[c1.index()];
        self.corners[c1.index()] = temp;
    }

    // Shifts edge positions in pairs e1 <-> e3  e2 <-> e4
    fn swap_4_edges_180(&mut self, e1: Edge, e2: Edge, e3: Edge, e4: Edge) {
        let temp = self.edges[e1.index()];
        self.edges[e1.index()] = self.edges[e3.index()];
        self.edges[e3.index()] = temp;
        let temp = self.edges[e2.index()];
        self.edges[e2.index()] = self.edges[e4.index()];
        self.edges[e4.index()] = temp;
    }

    // Shifts corner positions in pairs c1 <-> c3  c2 <-> c4
    fn swap_4_corners_180(&mut self, c1: Corner, c2: Corner, c3: Corner, c4: Corner) {
        let temp = self.corners[c1.index()];
        self.corners[c1.index()] = self.corners[c3.index()];
        self.corners[c3.index()] = temp;
        let temp = self.corners[c2.index()];
        self.corners[c2.index()] = self.corners[c4.index()];
        self.corners[c4.index()] = temp;
    }

    fn swap_edge_orientations(&mut self, e1: Edge, e2: Edge, e3: Edge, e4: Edge) {
        for edge in [e1, e2, e3, e4] {
            self.edges[edge.index()].oriented = !self.edges[edge.index()].oriented;
        }
    }

    // Updates corner orientations for F R B L faces, called after a turn, after updating positions
    fn swap_corner_orientations(&mut self, c1: Corner, c2: Corner, c3: Corner, c4: Corner) {
        self.corners[c1.index()].subtract_orientation(1);
        self.corners[c2.index()].add_orientation(1);
        self.corners[c3.index()].subtract_orientation(1);
        self.corners[c4.index()].add_orientation(1);
    }

    // U
    pub fn u(&mut self) {
        // Edges
        self.swap_4_edges(Edge::UF, Edge::UL, Edge::UB, Edge::UR);
        // Corners
        self.swap_4_corners(Corner::UFL, Corner::ULB, Corner::UBR, Corner::URF);
    }
    pub fn u_prime(&mut self) {
        // Edges
        self.swap_4_edges(Edge::UR, Edge::UB, Edge::UL, Edge::UF);
        // Corners
        self.swap_4_corners(Corner::URF, Corner::UBR, Corner::ULB, Corner::UFL);
    }
    pub fn u2(&mut self) {
        // Edges
        self.swap_4_edges_180(Edge::UF, Edge::UL, Edge::UB, Edge::UR);
        // Corners
        self.swap_4_corners_180(Corner::UFL, Corner::ULB, Corner::UBR, Corner::URF);
    }

    // D
    pub fn d(&mut self) {
        // Edges
        self.swap_4_edges(Edge::DB, Edge::DL, Edge::DF, Edge::DR);
        // Corners
        self.swap_4_corners(Corner::DBL, Corner::DLF, Corner::DFR, Corner::DRB);
    }
    pub fn d_prime(&mut self) {
        // Edges
        self.swap_4_edges(Edge::DR, Edge::DF, Edge::DL, Edge::DB);
        // Corners
        self.swap_4_corners(Corner::DRB, Corner::DFR, Corner::DLF, Corner::DBL);
    }
    pub fn d2(&mut self) {
        // Edges
        self.swap_4_edges_180(Edge::DB, Edge::DL, Edge::DF, Edge::DR);
        // Corners
        self.swap_4_corners_180(Corner::DBL, Corner::DLF, Corner::DFR, Corner::DRB);
    }

    // F
    pub fn f(&mut self) {
        // Edges
        self.swap_4_edges(Edge::UF, Edge::FR, Edge::DF, Edge::FL);
        self.swap_edge_orientations(Edge::UF, Edge::FR, Edge::DF, Edge::FL);
        // Corners
        self.swap_4_corners(Corner::URF, Corner::DFR, Corner::DLF, Corner::UFL);
        self.swap_corner_orientations(Corner::UFL, Corner::URF, Corner::DFR, Corner::DLF);
    }
    pub fn f_prime(&mut self) {
        // Edges
        self.swap_4_edges(Edge::FL, Edge::DF, Edge::FR, Edge::UF);
        self.swap_edge_orientations(Edge::UF, Edge::FR, Edge::DF, Edge::FL);
        // Corners
        self.swap_4_corners(Corner::UFL, Corner::DLF, Corner::DFR, Corner::URF);
        self.swap_corner_orientations(Corner::UFL, Corner::URF, Corner::DFR, Corner::DLF);
    }
    pub fn f2(&mut self) {
        // Edges
        self.swap_4_edges_180(Edge::UF, Edge::FR, Edge::DF, Edge::FL);
        // Corners
        self.swap_4_corners_180(Corner::URF, Corner::DFR, Corner::DLF, Corner::UFL);
    }

    // B
    pub fn b(&mut self) {
        // Edges
        self.swap_4_edges(Edge::UB, Edge::BL, Edge::DB, Edge::BR);
        self.swap_edge_orientations(Edge::UB, Edge::BL, Edge::DB, Edge::BR);
        // Corners
        self.swap_4_corners(Corner::ULB, Corner::DBL, Corner::DRB, Corner::UBR);
        self.swap_corner_orientations(Corner::UBR, Corner::ULB, Corner::DBL, Corner::DRB);
    }
    pub fn b_prime(&mut self) {
        // Edges
        self.swap_4_edges(Edge::BR, Edge::DB, Edge::BL, Edge::UB);
        self.swap_edge_orientations(Edge::UB, Edge::BL, Edge::DB, Edge::BR);
        // Corners
        self.swap_4_corners(Corner::UBR, Corner::DRB, Corner::DBL, Corner::ULB);
        self.swap_corner_orientations(Corner::UBR, Corner::ULB, Corner::DBL, Corner::DRB);
    }
    pub fn b2(&mut self) {
        // Edges
        self.swap_4_edges_180(Edge::UB, Edge::BL, Edge::DB, Edge::BR);
        // Corners
        self.swap_4_corners_180(Corner::ULB, Corner::DBL, Corner::DRB, Corner::UBR);
    }

    // R
    pub fn r(&mut self) {
        // Edges
        self.swap_4_edges(Edge::UR, Edge::BR, Edge::DR, Edge::FR);
        // Corners
        self.swap_4_corners(Corner::URF, Corner::UBR, Corner::DRB, Corner::DFR);
        self.swap_corner_orientations(Corner::URF, Corner::UBR, Corner::DRB, Corner::DFR);
    }
    pub fn r_prime(&mut self) {
        // Edges
        self.swap_4_edges(Edge::FR, Edge::DR, Edge::BR, Edge::UR);
        // Corners
        self.swap_4_corners(Corner::DFR, Corner::DRB, Corner::UBR, Corner::URF);
        self.swap_corner_orientations(Corner::URF, Corner::UBR, Corner::DRB, Corner::DFR);
    }
    pub fn r2(&mut self) {
        // Edges
        self.swap_4_edges_180(Edge::UR, Edge::BR, Edge::DR, Edge::FR);
        // Corners
        self.swap_4_corners_180(Corner::URF, Corner::UBR, Corner::DRB, Corner::DFR);
    }

    // L
    pub fn l(&mut self) {
        // Edges
        self.swap_4_edges(Edge::UL, Edge::FL, Edge::DL, Edge::BL);
        // Corners
        self.swap_4_corners(Corner::UFL, Corner::DLF, Corner::DBL, Corner::ULB);
        self.swap_corner_orientations(Corner::ULB, Corner::UFL, Corner::DLF, Corner::DBL);
    }
    pub fn l_prime(&mut self) {
        // Edges
        self.swap_4_edges(Edge::BL, Edge::DL, Edge::FL, Edge::UL);
        // Corners
        self.swap_4_corners(Corner::ULB, Corner::DBL, Corner::DLF, Corner::UFL);
        self.swap_corner_orientations(Corner::ULB, Corner::UFL, Corner::DLF, Corner::DBL);
    }
    pub fn l2(&mut self) {
        // Edges
        self.swap_4_edges_180(Edge::UL, Edge::FL, Edge::DL, Edge::BL);
        // Corners
        self.swap_4_corners_180(Corner::UFL, Corner::DLF, Corner::DBL, Corner::ULB);
    }

    // ----- ROTATION FUNCTIONS ----- //

    // x (follows R)
    pub fn x(&mut self) {
        let bottom = self.orientation.0.opposite();
        self.orientation.0 = self.orientation.1;
        self.orientation.1 = bottom;
    }
    pub fn x_prime(&mut self) {
        let back = self.orientation.1.opposite();
        self.orientation.1 = self.orientation.0;
        self.orientation.0 = back;
    }
    pub fn x2(&mut self) {
        self.orientation.0 = self.orientation.0.opposite();
        self.orientation.1 = self.orientation.1.opposite();
    }

    // y (follows U)
    pub fn y(&mut self) {
        self.orientation.1 = self.right_center();
    }
    pub fn y_prime(&mut self) {
        self.orientation.1 = self.right_center().opposite();
    }
    pub fn y2(&mut self) {
        self.orientation.1 = self.orientation.1.opposite();
    }

    // z (follows F)
    pub fn z(&mut self) {
        self.orientation.0 = self.right_center().opposite();
    }
    pub fn z_prime(&mut self) {
        self.orientation.0 = self.right_center();
    }
    pub fn z2(&mut self) {
        self.orientation.0 = self.orientation.0.opposite();
    }
}

impl Default for Cube {
    fn default() -> Self {
        Self::new()
    }
}

/// Formats the cube as 54 sticker colors, face by face in the order U, L, F, R, B, D,
/// as seen in the cube's current orientation.
impl fmt::Display for Cube {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for face in [Face::U, Face::L, Face::F, Face::R, Face::B, Face::D] {
            for i in 0..9 {
                write!(f, "{}", self.color_at_sticker(face, i))?;
            }
        }
        Ok(())
    }
}

// ----- TESTS ----- //

#[cfg(test)] // This module is only included when running tests
mod tests {
    use super::*; // Bring the Cube and related types into scope for testing

    #[test]
    fn test_new_cube() {
        let cube = Cube::new();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");
    }

    #[test]
    fn test_reset() {
        let mut cube = Cube::new();
        cube.u();
        cube.r();
        cube.f2();
        cube.d();
        cube.u2();
        cube.r_prime();
        cube.f();
        cube.d_prime();
        cube.reset();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");
        assert!(
            cube.equals(Cube::new()),
            "Cube should be equal to a new cube"
        );
    }

    #[test]
    fn test_from_string() {
        let mut cube = Cube::new();
        let cube2 = Cube::from_string(cube.to_string().as_str(), cube.color_scheme);
        assert!(cube.equals(cube2), "Cube should be equal to expected cube");
        cube.u();
        cube.r();
        cube.f2();
        cube.d();
        cube.u2();
        cube.r_prime();
        cube.f();
        cube.d_prime();
        let cube2 = Cube::from_string(
            "YYGWBRBGWORYYBWWOOOYWOYOYOGRBRRBRGWRWGGBOBWWBRGRBOYGGY",
            cube.color_scheme,
        );
        assert!(cube.equals(cube2), "Cube should equal the expected cube");
        let cube2 = Cube::from_string(
            "GWRBRRBRRRBOYGGRGYWWWGGBOBBGWBRBGYYWWOYOYOOYGWOORYYBWO",
            cube.color_scheme,
        );
        assert!(
            cube.equals(cube2),
            "Cube should equal the expected cube when inputed with different orientations"
        );
        assert!(cube2.is_valid(), "Cube should be valid");
        assert!(cube2.is_solvable(), "Cube should be solvable");
        assert!(!cube2.is_solved(), "Cube should be unsolved");
    }

    #[test]
    fn test_to_string() {
        let mut cube = Cube::new();
        cube.u();
        cube.r();
        cube.f2();
        cube.d();
        cube.u2();
        cube.r_prime();
        cube.f();
        cube.d_prime();
        assert!(
            cube.to_string() == "YYGWBRBGWORYYBWWOOOYWOYOYOGRBRRBRGWRWGGBOBWWBRGRBOYGGY",
            "Cube to_string should be equal to the expected string"
        );
        cube = Cube::from_string(
            "GWRBRRBRRRBOYGGRGYWWWGGBOBBGWBRBGYYWWOYOYOOYGWOORYYBWO",
            cube.color_scheme,
        );
        assert!(
            cube.to_string() == "GWRBRRBRRRBOYGGRGYWWWGGBOBBGWBRBGYYWWOYOYOOYGWOORYYBWO",
            "Cube to_string should be equal to the expected string, got {:?}",
            cube.to_string()
        );
        assert!(
            cube.to_string_abs() == "YYGWBRBGWORYYBWWOOOYWOYOYOGRBRRBRGWRWGGBOBWWBRGRBOYGGY",
            "Cube to_string_abs should equal the unoriented string"
        );
        cube.z();
        assert!(
            cube.to_string_abs() == "YYGWBRBGWORYYBWWOOOYWOYOYOGRBRRBRGWRWGGBOBWWBRGRBOYGGY",
            "Cube to_string_abs should equal the unoriented string"
        );
        cube.x2();
        assert!(
            cube.to_string_abs() == "YYGWBRBGWORYYBWWOOOYWOYOYOGRBRRBRGWRWGGBOBWWBRGRBOYGGY",
            "Cube to_string_abs should equal the unoriented string"
        );
    }

    #[test]
    fn test_u_moves() {
        let mut cube = Cube::new();
        cube.u();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(!cube.is_solved(), "Cube should be unsolved");

        let cube2 = Cube::from_string(
            "WWWWWWWWWGGGOOOOOORRRGGGGGGBBBRRRRRROOOBBBBBBYYYYYYYYY",
            cube.color_scheme,
        );
        assert!(cube.equals(cube2), "Cube should be equal to expected cube");

        // reverse move
        cube.u_prime();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        // double move
        cube.u_prime();
        cube.u2();
        assert!(
            cube.equals(cube2),
            "Cube should be equal to expected cube after U' U2"
        );
    }

    #[test]
    fn test_d_moves() {
        let mut cube = Cube::new();
        cube.d();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(!cube.is_solved(), "Cube should be unsolved");

        let cube2 = Cube::from_string(
            "WWWWWWWWWOOOOBBBOOGGGGOOOGGRRRRGGGRRBBBBRRRBBYYYYYYYYY",
            cube.color_scheme,
        );
        assert!(cube.equals(cube2), "Cube should be equal to expected cube");

        // reverse move
        cube.d_prime();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        // double move
        cube.d_prime();
        cube.d2();
        assert!(
            cube.equals(cube2),
            "Cube should be equal to expected cube after D' D2"
        );
    }

    #[test]
    fn test_r_moves() {
        let mut cube = Cube::new();
        cube.r();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(!cube.is_solved(), "Cube should be unsolved");

        let cube2 = Cube::from_string(
            "WWGGGWWWWOOOOOOOOOGGYYYGGGGRRRRRRRRRWBBBBBWWBYYBBBYYYY",
            cube.color_scheme,
        );
        assert!(cube.equals(cube2), "Cube should be equal to expected cube");

        // reverse move
        cube.r_prime();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        // double move
        cube.r_prime();
        cube.r2();
        assert!(
            cube.equals(cube2),
            "Cube should be equal to expected cube after R' R2"
        );
    }

    #[test]
    fn test_l_moves() {
        let mut cube = Cube::new();
        cube.l();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(!cube.is_solved(), "Cube should be unsolved");

        let cube2 = Cube::from_string(
            "BWWWWWBBWOOOOOOOOOWGGGGGWWGRRRRRRRRRBBYYYBBBBGYYYYYGGY",
            cube.color_scheme,
        );
        assert!(cube.equals(cube2), "Cube should be equal to expected cube");

        // reverse move
        cube.l_prime();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        // double move
        cube.l_prime();
        cube.l2();
        assert!(
            cube.equals(cube2),
            "Cube should be equal to expected cube after L' L2"
        );
    }

    #[test]
    fn test_f_moves() {
        let mut cube = Cube::new();
        cube.f();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(!cube.is_solved(), "Cube should be unsolved");

        let cube2 = Cube::from_string(
            "WWWWOOOWWOOYYYOOOOGGGGGGGGGWRRRRRWWRBBBBBBBBBRRRYYYYYY",
            cube.color_scheme,
        );
        assert!(cube.equals(cube2), "Cube should be equal to expected cube");

        // reverse move
        cube.f_prime();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        // double move
        cube.f_prime();
        cube.f2();
        assert!(
            cube.equals(cube2),
            "Cube should be equal to expected cube after F' F2"
        );
    }

    #[test]
    fn test_b_moves() {
        let mut cube = Cube::new();
        cube.b();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(!cube.is_solved(), "Cube should be unsolved");

        let cube2 = Cube::from_string(
            "RRRWWWWWWWOOOOOWWOGGGGGGGGGRRYYYRRRRBBBBBBBBBYYYYOOOYY",
            cube.color_scheme,
        );
        assert!(cube.equals(cube2), "Cube should be equal to expected cube");

        // reverse move
        cube.b_prime();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        // double move
        cube.b_prime();
        cube.b2();
        assert!(
            cube.equals(cube2),
            "Cube should be equal to expected cube after B' B2"
        );
    }

    #[test]
    fn test_x_rotations() {
        let mut cube = Cube::new();
        cube.x();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        assert!(
            cube.to_string() == "GGGGGGGGGOOOOOOOOOYYYYYYYYYRRRRRRRRRWWWWWWWWWBBBBBBBBB",
            "Cube should be equal to expected cube"
        );

        // reverse move
        cube.x_prime();
        assert!(
            cube.to_string() == Cube::new().to_string(),
            "Cube should be back to the standard orientation"
        );

        // double move
        cube.x2();
        assert!(
            cube.to_string() == "YYYYYYYYYOOOOOOOOOBBBBBBBBBRRRRRRRRRGGGGGGGGGWWWWWWWWW",
            "Cube should be equal to expected cube after X' X2"
        );
    }

    #[test]
    fn test_y_rotations() {
        let mut cube = Cube::new();
        cube.y();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        assert!(
            cube.to_string() == "WWWWWWWWWGGGGGGGGGRRRRRRRRRBBBBBBBBBOOOOOOOOOYYYYYYYYY",
            "Cube should be equal to expected cube"
        );

        // reverse move
        cube.y_prime();
        assert!(
            cube.to_string() == Cube::new().to_string(),
            "Cube should be back to the standard orientation"
        );

        // double move
        cube.y2();
        assert!(
            cube.to_string() == "WWWWWWWWWRRRRRRRRRBBBBBBBBBOOOOOOOOOGGGGGGGGGYYYYYYYYY",
            "Cube should be equal to expected cube after Y' Y2"
        );
    }

    #[test]
    fn test_z_rotations() {
        let mut cube = Cube::new();
        cube.z();
        assert!(cube.is_valid(), "Cube should be valid");
        assert!(cube.is_solvable(), "Cube should be solvable");
        assert!(cube.is_solved(), "Cube should be solved");

        assert!(
            cube.to_string() == "OOOOOOOOOYYYYYYYYYGGGGGGGGGWWWWWWWWWBBBBBBBBBRRRRRRRRR",
            "Cube should be equal to expected cube"
        );

        // reverse move
        cube.z_prime();
        assert!(
            cube.to_string() == Cube::new().to_string(),
            "Cube should be back to the standard orientation"
        );

        // double move
        cube.z2();
        assert!(
            cube.to_string() == "YYYYYYYYYRRRRRRRRRGGGGGGGGGOOOOOOOOOBBBBBBBBBWWWWWWWWW",
            "Cube should be equal to expected cube after Z' Z2"
        );
    }

    #[test]
    fn test_is_valid() {
        let mut cube = Cube::new();
        assert!(cube.is_valid(), "Solved cube should be valid");
        cube.edges[Edge::UF.index()].id = Edge::UB;
        assert!(
            !cube.is_valid(),
            "Cube with missing and duplicated edges should be invalid"
        );
        cube = Cube::new();
        cube.corners[Corner::URF.index()].id = Corner::ULB;
        assert!(
            !cube.is_valid(),
            "Cube with missing and duplicated corners should be invalid"
        );
        cube = Cube::new();
        cube.corners[Corner::URF.index()].orientation = 3;
        assert!(
            !cube.is_valid(),
            "Cube with invalid corner orientations should be invalid"
        );
        cube = Cube::new();
        cube.orientation = (Face::U, Face::U);
        assert!(
            !cube.is_valid(),
            "Cube with invalid orientation should be invalid"
        );
        cube = Cube::new();
        cube.orientation = (Face::U, Face::D);
        assert!(
            !cube.is_valid(),
            "Cube with invalid orientation should be invalid"
        );
    }

    #[test]
    fn test_is_solvable() {
        let mut cube = Cube::new();
        let scramble = Algorithm::from_string("U R F2 R L' D' B U2 R' U2 F' L F D'");
        assert!(cube.is_solvable(), "Solved cube should be solvable");
        cube.apply_algorithm(&scramble);
        assert!(cube.is_solvable(), "Scrambled cube should be solvable");
        cube.edges[Edge::UF.index()].oriented = false;
        assert!(
            !cube.is_solvable(),
            "Cube with odd edge parity should be unsolvable"
        );
        cube.apply_algorithm(&scramble);
        assert!(
            !cube.is_solvable(),
            "Cube with odd edge parity should be unsolvable"
        );
        cube = Cube::new();
        cube.corners[Corner::URF.index()].orientation = 1;
        assert!(
            !cube.is_solvable(),
            "Cube with odd corner parity should be unsolvable"
        );
        cube.apply_algorithm(&scramble);
        assert!(
            !cube.is_solvable(),
            "Cube with odd corner parity should be unsolvable"
        );
        cube = Cube::new();
        cube.corners[Corner::URF.index()].orientation = 2;
        assert!(
            !cube.is_solvable(),
            "Cube with odd corner parity should be unsolvable"
        );
        cube.apply_algorithm(&scramble);
        assert!(
            !cube.is_solvable(),
            "Cube with odd corner parity should be unsolvable"
        );
        cube = Cube::new();
        cube.corners[Corner::URF.index()].id = Corner::ULB;
        cube.corners[Corner::ULB.index()].id = Corner::URF;
        assert!(
            !cube.is_solvable(),
            "Cube with odd permutation parity should be unsolvable"
        );
        cube.apply_algorithm(&scramble);
        assert!(
            !cube.is_solvable(),
            "Cube with odd permutation parity should be unsolvable"
        );
        cube = Cube::new();
        cube.corners[Corner::URF.index()].id = Corner::ULB;
        cube.corners[Corner::ULB.index()].id = Corner::URF;
        assert!(
            !cube.is_solvable(),
            "Cube with odd permutation parity should be unsolvable"
        );
        cube.apply_algorithm(&scramble);
        assert!(
            !cube.is_solvable(),
            "Cube with odd permutation parity should be unsolvable"
        );
    }

    #[test]
    fn test_is_solved() {
        let mut cube = Cube::new();
        assert!(cube.is_solved(), "Solved cube should be solved");
        cube.edges[Edge::UF.index()].id = Edge::UB;
        assert!(
            !cube.is_solved(),
            "Cube with missing and duplicated edges should be unsolved"
        );

        cube = Cube::new();
        cube.u();
        assert!(!cube.is_solved(), "Cube after a move should be unsolved");

        cube = Cube::new();
        cube.x();
        assert!(cube.is_solved(), "Cube after a rotation should be solved");
        cube.z();
        assert!(cube.is_solved(), "Cube after a rotation should be solved");
        cube.y();
        assert!(cube.is_solved(), "Cube after a rotation should be solved");
    }

    #[test]
    fn test_apply_algorithm() {
        let mut cube = Cube::new();
        assert!(
            cube.is_solved(),
            "Cube should be solved before applying algorithm"
        );
        let h_perm = Algorithm::from_string("M2' U' M2' U2' M2' U' M2'");
        cube.apply_algorithm(&h_perm);
        assert!(
            !cube.is_solved(),
            "Cube should be unsolved after applying H perm"
        );
        assert!(
            cube.to_string() == "WWWWWWWWWOROOOOOOOGBGGGGGGGRORRRRRRRBGBBBBBBBYYYYYYYYY",
            "Cube should be equal to expected cube after applying H perm"
        );
        cube.apply_algorithm(&h_perm);
        assert!(
            cube.is_solved(),
            "Cube should be solved after applying H perm twice"
        );

        cube.z2();
        let ua_perm = Algorithm::from_string("R2 U' R' U' R U R U R U' R");
        cube.apply_algorithm(&ua_perm);
        assert!(
            cube.to_string() == "YYYYYYYYYRBRRRRRRRGGGGGGGGGOROOOOOOOBOBBBBBBBWWWWWWWWW",
            "Cube should be equal to expected cube after applying Ua perm"
        );
        cube.apply_algorithm(&ua_perm);
        cube.apply_algorithm(&ua_perm);
        assert!(
            cube.is_solved(),
            "Cube should be solved after applying Ua perm three times"
        );

        let e_perm =
            Algorithm::from_string("x' (R U' R' D) (R U R' D') (R U R' D) (R U'  R' D') x");
        cube.apply_algorithm(&e_perm);
        assert!(
            cube.to_string() == "YYYYYYYYYGRBRRRRRRRGOGGGGGGBOGOOOOOOOBRBBBBBBWWWWWWWWW",
            "Cube should be equal to expected cube after applying E perm"
        );

        let gc_perm = Algorithm::from_string("R2' u' (R U' R U R') u R2 (f R' f')");
        cube.apply_algorithm(&gc_perm);
        assert!(
            cube.to_string() == "YYYYYYYYYBGRRRRRRRGOBGGGGGGRRGOOOOOOOBOBBBBBBWWWWWWWWW",
            "Cube should be equal to expected cube after applying GC perm"
        );

        // Solve the cube
        cube.apply_algorithm_str("U'");
        cube.apply_algorithm(&gc_perm);
        cube.apply_algorithm_str("U'");
        assert!(
            cube.is_solved(),
            "Cube should be solved after applying GC perm"
        );

        // Algorithm with all slice moves and Dw moves
        let alg = Algorithm::from_string(
            "M U M' Dw2 M2 S B U' S' F2 M2 S2 L2 E2 R E' L2 U F' E Fw Dw' R L Dw",
        );
        cube.apply_algorithm(&alg);
        assert!(
            cube.to_string() == "OWOBOWRGOGYBRGYRGYWGBBBROBGYYWOGOYWWBRYOWBRYBWGRWYOGRR",
            "Cube should be equal to expected cube after applyng the algorithm"
        );
        cube.apply_algorithm(&alg.reverse());
        assert!(
            cube.is_solved(),
            "Cube should be solved after applying the algorithm and its reverse"
        );

        // Algorithm with Lw, Bw, Fw, Rw, Uw moves
        let alg = Algorithm::from_string("Lw Uw Bw E2 M Rw Fw U Lw' R Uw' Bw' D2 Rw' S' Fw' Lw2 F' Uw2 L Bw2 F2 S Rw2 Fw2 U2 Lw2");
        cube.apply_algorithm(&alg);
        assert!(
            cube.to_string() == "OGBOWYWOOYWGRYRWGYRBRWRBOBGBBORBYYRWWYBOOWYGBGWGORGGYR",
            "Cube should be equal to expected cube after applyng the algorithm"
        );
        cube.apply_algorithm(&alg.reverse());
        assert!(
            cube.is_solved(),
            "Cube should be solved after applying the algorithm and its reverse"
        );
    }
}
