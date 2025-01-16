use crate::cube::*;
use crate::utils::*;

pub struct EdgePermutation{
    edges: [u8; 12],
    orientations: [u8; 12], // 0 -> oriented, 1 -> not oriented
}

pub struct CornerPermutation{
    corners: [u8; 8],
    orientations: [u8; 8],
}

pub fn get_cube_permutations(cube: &Cube) -> (EdgePermutation, CornerPermutation) {
    let mut edges: [u8; 12] = [0; 12];
    let mut edge_orientations: [u8; 12] = [0; 12];
    let mut corners: [u8; 8] = [0; 8];
    let mut corner_orientations: [u8; 8] = [0; 8];
    for i in 0..12 {
        edges[i] = cube.edges[i].id.index() as u8;
        edge_orientations[i] = if cube.edges[i].oriented { 0 } else { 1 };
    }
    for i in 0..8 {
        corners[i] = cube.corners[i].id.index() as u8;
        corner_orientations[i] = cube.corners[i].orientation as u8;
    }
    return (EdgePermutation { edges, orientations: edge_orientations }, CornerPermutation { corners, orientations: corner_orientations });
}

fn set_cube_permutations(cube: &mut Cube, edge_perm: &EdgePermutation, corner_perm: &CornerPermutation) {
    for i in 0..12 {
        cube.edges[i].id = Edge::from_index(edge_perm.edges[i] as usize);
        cube.edges[i].oriented = edge_perm.orientations[i] == 0;
    }
    for i in 0..8 {
        cube.corners[i].id = Corner::from_index(corner_perm.corners[i] as usize);
        cube.corners[i].orientation = corner_perm.orientations[i];
    }
}

fn edge_perm_mult(a: &EdgePermutation, b: &EdgePermutation) -> EdgePermutation {
    let mut result = EdgePermutation {
        edges: [0; 12],
        orientations: [0; 12],
    };
    for i in 0..12 {
        result.edges[i] = a.edges[b.edges[i] as usize];
        result.orientations[i] = a.orientations[b.edges[i] as usize] ^ b.orientations[i];
    }
    return result;
}

fn corner_perm_mult(a: &CornerPermutation, b: &CornerPermutation) -> CornerPermutation {
    let mut result = CornerPermutation {
        corners: [0; 8],
        orientations: [0; 8],
    };
    for i in 0..8 {
        result.corners[i] = a.corners[b.corners[i] as usize];
        result.orientations[i] = (a.orientations[b.corners[i] as usize] + b.orientations[i]) % 3;
    }
    return result;
}

impl CornerPermutation {
    // Range: 0..2187
    pub fn orientation_coord(&self) -> usize {
        let mut coord = 0;
        for i in 0..7 {
            let orientation = self.orientations[i];
            coord = 3 * coord + orientation as usize;
        }
        return coord;
    }

    // Range: 0..40320
    pub fn permutation_coord(&self) -> usize {
        let mut x = 0;
        for i in (1..=7).rev() {
            // Count the number of elements in corners[..i-1] that are higher than corners[i]
            let mut s = 0;
            for j in 0..i {
                if self.corners[j] > self.corners[i] {
                    s += 1;
                }
            }
            // Multiply the count by the factorial of the position
            x = x + (s * fact(i));
        }
        return x;
    }
}

impl EdgePermutation {
    // Range: 0..2048
    pub fn orientation_coord(&self) -> usize {
        let mut coord = 0;
        for i in 0..11 {
            let orientation = self.orientations[i];
            coord = 2 * coord + orientation as usize;
        }
        return coord;
    }

    // Range: 0..495
    pub fn ud_slice_coordinate(&self) -> usize {
        let mut occupied = [false; 12];

        // Mark edges from `UR` to `BR` as occupied if they have an ID >= `FR`
        for i in 0..12 {
            if self.edges[i] >= Edge::FR.index() as u8 {
                occupied[i] = true;
            }
        }
        let mut s = 0;
        let mut k: i8 = 3;
        let mut n = 11;
        let mut o = 0;
        while k >= 0 && o < 4 {
            if occupied[n] {
                k -= 1;
                o += 1;
            } else {
                s += choose(n, k as usize);
            }
            if n == 0 {
                break;
            }
            n -= 1;
        }
        return s;
    }

    // Range: 0..40320
    pub fn p2_permutation_coordinate(&self) -> usize {
        // Only U and D edges are considered
        let mut x = 0;
        for i in (1..=7).rev() {
            // Count the number of elements in edges[..i-1] that are higher than edges[i]
            let mut s = 0;
            for j in 0..i {
                if self.edges[j] > self.edges[i] {
                    s += 1;
                }
            }
            // Multiply the count by the factorial of the position
            x = x + (s * fact(i));
        }
        return x;
    }

    // Range: 0..24
    pub fn p2_ud_slice_coordinate(&self) -> usize {
        // Only UD slice edges are considered
        let mut x = 0;
        for i in (9..=11).rev() {
            // Count the number of elements in edges[8..i-1] that are higher than edges[i]
            let mut s = 0;
            for j in 8..i {
                if self.edges[j] > self.edges[i] {
                    s += 1;
                }
            }
            // Multiply the count by the factorial of the position
            x = x + (s * fact(i - 8));
        }
        return x;
    }
}

// Reverse coordinate functions (Modifies a cube to match the given coordinate)

pub fn  corner_orientation_coord_rev(cube: &mut Cube, coord: usize) {
    let mut c = coord;
    let mut orientations = [0; 8];
    let mut sum = 0;
    for i in (0..7).rev() {
        orientations[i] = (c % 3) as u8;
        c /= 3;
        sum += orientations[i];
    }
    orientations[7] = (3 - (sum % 3)) % 3 as u8;
    for i in 0..8 {
        cube.corners[i].orientation = orientations[i];
    }
}

pub fn edge_orientation_coord_rev(cube: &mut Cube, coord: usize) {
    let mut c = coord;
    let mut orientations = [0; 12];
    let mut sum = 0;
    for i in (0..11).rev() {
        orientations[i] = (c % 2) as u8;
        c = c >> 1;
        sum += orientations[i];
    }
    orientations[11] = if sum % 2 == 0 { 0 } else { 1 };
    for i in 0..12 {
        cube.edges[i].oriented = orientations[i] == 0;
    }
}

pub fn ud_slice_coord_rev(cube: &mut Cube, coord: usize) {
    let mut c = coord;
    let mut occupied = [false; 12];
    let mut o = 0;
    // Start on the right
    let mut k = 3;
    let mut n = 11;
    while k >= 0 && o < 4 {
        if c >= choose(n, k as usize) {
            c -= choose(n, k as usize);
        } else {
            occupied[n] = true;
            k -= 1;
            o += 1;
        }
        if n == 0 {
            break;
        }
        n -= 1;
    }
    let mut swaps = 0;
    // 1. find edge that is occupied and should not be
    for i in 0..12 {
        if !occupied[i] && (cube.edges[i].id as  u8) >= (Edge::FR as u8) {
            // 2. find edge that should be occupied and is not
            for j in 0..12 {
                if occupied[j] && (cube.edges[j].id as u8) < (Edge::FR as u8) {
                    // 3. swap them
                    let temp = cube.edges[i].id;
                    cube.edges[i].id = cube.edges[j].id;
                    cube.edges[j].id = temp;
                    swaps += 1;
                    break;
                }
            }
        }
    }
    if (swaps % 2 != 0) {
        // Swap two non occ edges to generate a solvable cube
        for i in 0..12 {
            if !occupied[i] {
                for j in i+1..12 {
                    if !occupied[j] {
                        let temp = cube.edges[i].id;
                        cube.edges[i].id = cube.edges[j].id;
                        cube.edges[j].id = temp;
                        break;
                    }
                }
                break;
            }
        }
    }
}

pub fn corner_permutation_coord_rev(cube: &mut Cube, coord: usize) {
    let mut remaining = [7, 6, 5, 4, 3, 2, 1, 0].to_vec(); // Mutable list for remaining corners
    let mut result = [0; 8]; // Resulting corner permutation
    let mut c = coord;
    let factorials = [5040, 720, 120, 24, 6, 2, 1];

    for (i, &factorial) in factorials.iter().enumerate() {
        let index = c / factorial;
        result[i] = remaining[index];
        remaining.remove(index); // Remove used corner
        c %= factorial; // Update the coordinate
    }
    result[7] = remaining[0];
    result.reverse();

    for i in 0..8 {
        cube.corners[i].id = Corner::from_index(result[i] as usize);
    }
}

pub fn p2_edge_permutation_coord_rev(cube: &mut Cube, coord: usize) {
    let mut remaining = [7, 6, 5, 4, 3, 2, 1, 0].to_vec(); // Mutable list for remaining edges
    let mut result = [0; 8]; // Resulting edge permutation
    let mut c = coord;
    let factorials = [5040, 720, 120, 24, 6, 2, 1];

    for (i, &factorial) in factorials.iter().enumerate() {
        let index = c / factorial;
        result[i] = remaining[index];
        remaining.remove(index); // Remove used edge
        c %= factorial; // Update the coordinate
    }
    result[7] = remaining[0];
    result.reverse();

    for i in 0..8 {
        cube.edges[i].id = Edge::from_index(result[i] as usize);
    }
}

pub fn p2_ud_slice_coord_rev(cube: &mut Cube, coord: usize) {
    let mut remaining = [11, 10, 9, 8].to_vec(); // Mutable list for remaining edges
    let mut result = [0; 4]; // Resulting edge permutation
    let mut c = coord;
    let factorials = [6, 2, 1];

    for (i, &factorial) in factorials.iter().enumerate() {
        let index = c / factorial;
        result[i] = remaining[index];
        remaining.remove(index); // Remove used edge
        c %= factorial; // Update the coordinate
    }
    result[3] = remaining[0];
    result.reverse();

    for i in 0..4 {
        cube.edges[i + 8].id = Edge::from_index(result[i] as usize);
    }
}


// ----- TESTS ----- //

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_corner_orientation_coord() {
        let mut cube = Cube::new();

        for coord in 0..2187 {
            corner_orientation_coord_rev(&mut cube, coord);
            let (_, corner_perm) = get_cube_permutations(&cube);
            assert_eq!(corner_perm.orientation_coord(), coord);
        }
    }

    #[test]
    fn test_edge_orientation_coord() {
        let mut cube = Cube::new();

        for coord in 0..2048 {
            edge_orientation_coord_rev(&mut cube, coord);
            let (edge_perm, _) = get_cube_permutations(&cube);
            assert_eq!(edge_perm.orientation_coord(), coord);
        }
    }

    #[test]
    fn test_ud_slice_coord() {
        let mut cube = Cube::new();

        for coord in 0..495 {
            ud_slice_coord_rev(&mut cube, coord);
            let (edge_perm, _) = get_cube_permutations(&cube);
            assert_eq!(edge_perm.ud_slice_coordinate(), coord);
        }
    }

    #[test]
    fn test_corner_permutation_coord() {
        let mut cube = Cube::new();

        for coord in 0..40320 {
            corner_permutation_coord_rev(&mut cube, coord);
            let (_, corner_perm) = get_cube_permutations(&cube);
            assert_eq!(corner_perm.permutation_coord(), coord);
        }
    }

    #[test]
    fn test_p2_edge_permutation_coord() {
        let mut cube = Cube::new();

        for coord in 0..40320 {
            p2_edge_permutation_coord_rev(&mut cube, coord);
            let (edge_perm, _) = get_cube_permutations(&cube);
            assert_eq!(edge_perm.p2_permutation_coordinate(), coord);
        }
    }

    #[test]
    fn test_p2_ud_slice_coord() {
        let mut cube = Cube::new();

        for coord in 0..24 {
            p2_ud_slice_coord_rev(&mut cube, coord);
            let (edge_perm, _) = get_cube_permutations(&cube);
            assert_eq!(edge_perm.p2_ud_slice_coordinate(), coord);
        }
    }

}
