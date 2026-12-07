use crate::solvers::kociemba::movetables::*;
use std::sync::LazyLock;

pub static PRUNING_TABLES: LazyLock<KociembaPruningTables> =
    LazyLock::new(|| KociembaPruningTables::new(&MOVE_TABLES));

#[derive(Debug, Clone, PartialEq)]
pub struct KociembaPruningTables {
    // Phase 1
    pub corner_orientation_ud_slice_pt: PruningTable<{ CORNER_ORIENTATIONS * UD_SLICE_POSITIONS }>,
    pub edge_orientation_ud_slice_pt: PruningTable<{ EDGE_ORIENTATIONS * UD_SLICE_POSITIONS }>,
    // Phase 2
    pub corner_permutation_ud_slice_pt:
        PruningTable<{ CORNER_PERMUTATIONS * P2_UD_SLICE_PERMUTATIONS }>,
    pub corner_permutation_pt: PruningTable<CORNER_PERMUTATIONS>,
    pub p2_edge_permutation_ud_slice_pt:
        PruningTable<{ P2_EDGE_PERMUTATIONS * P2_UD_SLICE_PERMUTATIONS }>,
}

pub fn combine_coords(c1: usize, c2: usize, s1: usize) -> usize {
    c2 * s1 + c1
}

pub fn uncombine_coords(coord: usize, s1: usize) -> (usize, usize) {
    (coord % s1, coord / s1)
}

impl KociembaPruningTables {
    pub fn new(move_tables: &KociembaMoveTables) -> Self {
        let corner_orientation_ud_slice_pt: PruningTable<
            { CORNER_ORIENTATIONS * UD_SLICE_POSITIONS },
        > = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, UD_SLICE_POSITIONS);
                let corner_coord = move_tables.corner_orientation_mt.get(c2, mindex as u8);
                let ud_coord = move_tables.ud_slice_mt.get(c1, mindex as u8);
                combine_coords(ud_coord, corner_coord, UD_SLICE_POSITIONS)
            },
            &P1_MOVES,
        );
        let edge_orientation_ud_slice_pt: PruningTable<{ EDGE_ORIENTATIONS * UD_SLICE_POSITIONS }> =
            PruningTable::generate(
                |index: usize, mindex: usize| -> usize {
                    let (c1, c2) = uncombine_coords(index, UD_SLICE_POSITIONS);
                    let edge_coord = move_tables.edge_orientation_mt.get(c2, mindex as u8);
                    let ud_coord = move_tables.ud_slice_mt.get(c1, mindex as u8);
                    combine_coords(ud_coord, edge_coord, UD_SLICE_POSITIONS)
                },
                &P1_MOVES,
            );
        let corner_permutation_ud_slice_pt: PruningTable<
            { CORNER_PERMUTATIONS * P2_UD_SLICE_PERMUTATIONS },
        > = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, P2_UD_SLICE_PERMUTATIONS);
                let corner_coord = move_tables.corner_permutation_mt.get(c2, mindex as u8);
                let ud_coord = move_tables.p2_ud_slice_mt.get(c1, mindex as u8);
                combine_coords(ud_coord, corner_coord, P2_UD_SLICE_PERMUTATIONS)
            },
            &P2_MOVES,
        );
        let corner_permutation_pt: PruningTable<CORNER_PERMUTATIONS> = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                move_tables.corner_permutation_mt.get(index, mindex as u8)
            },
            &P2_MOVES,
        );
        let p2_edge_permutation_ud_slice_pt: PruningTable<
            { P2_EDGE_PERMUTATIONS * P2_UD_SLICE_PERMUTATIONS },
        > = PruningTable::generate(
            |index: usize, mindex: usize| -> usize {
                let (c1, c2) = uncombine_coords(index, P2_UD_SLICE_PERMUTATIONS);
                let edge_coord = move_tables.p2_edge_permutation_mt.get(c2, mindex as u8);
                let ud_coord = move_tables.p2_ud_slice_mt.get(c1, mindex as u8);
                combine_coords(ud_coord, edge_coord, P2_UD_SLICE_PERMUTATIONS)
            },
            &P2_MOVES,
        );
        KociembaPruningTables {
            corner_orientation_ud_slice_pt,
            edge_orientation_ud_slice_pt,
            corner_permutation_ud_slice_pt,
            corner_permutation_pt,
            p2_edge_permutation_ud_slice_pt,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PruningTable<const S: usize> {
    depth: Vec<u8>,
}

pub const EMPTY: u8 = 100;

impl<const S: usize> PruningTable<S> {
    pub fn new() -> Self {
        PruningTable {
            depth: vec![EMPTY; S],
        }
    }

    pub fn get(&self, index: usize) -> u8 {
        self.depth[index]
    }

    pub fn set(&mut self, index: usize, value: u8) {
        self.depth[index] = value;
    }

    /// Fills the table with the exact distance of every coordinate to the solved
    /// coordinate 0, one depth at a time. `make_move` must be closed under inverses
    /// (every move's inverse is also in `moves`), so that distances are symmetric.
    ///
    /// While less than half the table is filled, the next depth is found by expanding
    /// the current one (forward). After that, it is cheaper to check, for every empty
    /// entry, whether one of its neighbours is at the current depth (backward).
    pub fn generate(make_move: impl Fn(usize, usize) -> usize, moves: &[u8]) -> Self {
        let mut table = PruningTable::new();
        table.set(0, 0);
        let mut filled: usize = 1;
        let mut depth: u8 = 0;
        while filled < S {
            let filled_before = filled;
            let backward = filled > S / 2;
            for i in 0..S {
                if backward {
                    if table.get(i) == EMPTY
                        && moves
                            .iter()
                            .any(|&m| table.get(make_move(i, m as usize)) == depth)
                    {
                        table.set(i, depth + 1);
                        filled += 1;
                    }
                } else if table.get(i) == depth {
                    for &m in moves {
                        let next = make_move(i, m as usize);
                        if table.get(next) == EMPTY {
                            table.set(next, depth + 1);
                            filled += 1;
                        }
                    }
                }
            }
            assert!(filled > filled_before, "some coordinates are unreachable");
            depth += 1;
        }
        table
    }
}

// ----- TESTS ----- //

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::VecDeque;

    /// Exact distances computed with a plain breadth-first search.
    fn bfs(size: usize, moves: &[u8], make_move: impl Fn(usize, usize) -> usize) -> Vec<u8> {
        let mut dist = vec![EMPTY; size];
        dist[0] = 0;
        let mut queue = VecDeque::from([0]);
        while let Some(i) = queue.pop_front() {
            for &m in moves {
                let next = make_move(i, m as usize);
                if dist[next] == EMPTY {
                    dist[next] = dist[i] + 1;
                    queue.push_back(next);
                }
            }
        }
        dist
    }

    fn assert_exact<const S: usize>(
        table: &PruningTable<S>,
        moves: &[u8],
        make_move: impl Fn(usize, usize) -> usize,
    ) {
        let exact = bfs(S, moves, make_move);
        let wrong = (0..S).filter(|&i| table.get(i) != exact[i]).count();
        assert_eq!(wrong, 0, "{wrong} entries differ from the exact distance");
    }

    #[test]
    fn pruning_tables_are_exact() {
        // Regression: the backward fill used to overestimate some distances, which
        // made the heuristic inadmissible.
        let mt = &*MOVE_TABLES;
        let pt = &*PRUNING_TABLES;
        assert_exact(&pt.corner_orientation_ud_slice_pt, &P1_MOVES, |i, m| {
            let (u, c) = uncombine_coords(i, UD_SLICE_POSITIONS);
            combine_coords(
                mt.ud_slice_mt.get(u, m as u8),
                mt.corner_orientation_mt.get(c, m as u8),
                UD_SLICE_POSITIONS,
            )
        });
        assert_exact(&pt.edge_orientation_ud_slice_pt, &P1_MOVES, |i, m| {
            let (u, e) = uncombine_coords(i, UD_SLICE_POSITIONS);
            combine_coords(
                mt.ud_slice_mt.get(u, m as u8),
                mt.edge_orientation_mt.get(e, m as u8),
                UD_SLICE_POSITIONS,
            )
        });
        assert_exact(&pt.corner_permutation_ud_slice_pt, &P2_MOVES, |i, m| {
            let (u, c) = uncombine_coords(i, P2_UD_SLICE_PERMUTATIONS);
            combine_coords(
                mt.p2_ud_slice_mt.get(u, m as u8),
                mt.corner_permutation_mt.get(c, m as u8),
                P2_UD_SLICE_PERMUTATIONS,
            )
        });
        assert_exact(&pt.corner_permutation_pt, &P2_MOVES, |i, m| {
            mt.corner_permutation_mt.get(i, m as u8)
        });
        assert_exact(&pt.p2_edge_permutation_ud_slice_pt, &P2_MOVES, |i, m| {
            let (u, e) = uncombine_coords(i, P2_UD_SLICE_PERMUTATIONS);
            combine_coords(
                mt.p2_ud_slice_mt.get(u, m as u8),
                mt.p2_edge_permutation_mt.get(e, m as u8),
                P2_UD_SLICE_PERMUTATIONS,
            )
        });
    }
}
