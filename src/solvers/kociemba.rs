pub struct KociembaSolver;


// fn get_corner_orientation_coord(cube: &Cube) -> u16 {
//     let mut coord = 0;
//     for i in 0..8 {
//         let corner = cube.get_corner(i);
//         let face = corner.face;
//         let orientation = corner.orientation;
//         coord = 3 * coord + orientation as u16;
//     }
//     return coord;
// }





// #[derive(Debug, Copy, Clone, PartialEq)]
// enum Moves {
//     U,  D,  F,  B,  R,  L,  // Clockwise moves
//     Up, Dp, Fp, Bp, Rp, Lp, // Counterclockwise moves
//     U2, D2, F2, B2, R2, L2, // Double moves
// }


// // In phase two, only quarter moves of U and D and double turns of
// // all the other faces are allowed, in order to keep the cube in
// // the phase two group G1.
// const phase_two_moves: [Moves; 10] = [
//     Moves::U, Moves::D,
//     Moves::Up, Moves::Dp,
//     Moves::U2, Moves::D2, Moves::F2, Moves::B2, Moves::R2, Moves::L2,
// ];


// impl Solver for KociembaSolver {
//     fn solve(&self, cube: &Cube) -> Solution {
//     }   
// }