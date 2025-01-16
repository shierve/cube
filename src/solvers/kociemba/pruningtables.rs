use crate::cube::*;
use crate::algorithm::*;
use crate::solvers::kociemba::movetables::move_from_index;

// declare constant for empty entry
pub const EMPTY: u8 = 100;

pub struct PruningTable<const S: usize>{
    depth: [u8; S],
}

impl<const S: usize> PruningTable<S> {
    pub fn new() -> Self {
        PruningTable {
            depth: [EMPTY; S],
        }
    }

    pub fn get(&self, index: usize) -> u8 {
        return self.depth[index];
    }

    pub fn set(&mut self, index: usize, value: u8) {
        self.depth[index] = value;
    }

    pub fn generate(make_move: impl Fn(usize, usize) -> usize) -> Self {
        println!("GENERATE PRUNING TABLE of size {}", S);
        let mut table = PruningTable::new();
        let mut filled: usize = 0;
        table.set(0, 0);
        filled += 1;
        // First move applied only to the solved state
        for j in 0..18 {
            let next = make_move(0, j);
            println!("0 -> {} -> next: {}", move_from_index(j as u8).to_string(), next);
            table.set(next, 1);
            filled += 1;
        }
        // Fill in values by forward search
        let mut depth: u8 = 1;
        while filled < (S/2) {
            println!("start search for depth {}", depth);
            for i in 1..S {
                if table.get(i) == depth && depth < EMPTY {
                    for j in 0..18 {
                        let next = make_move(i, j);
                        if table.get(next) == EMPTY {
                            println!("depth: {}", depth);
                            println!("prev: {}", i);
                            println!("next: {}", next);
                            table.set(next, depth + 1);
                            println!("value {} set to depth {}", next, depth + 1);
                            println!("depth in table: {}", table.get(next));
                            filled += 1;
                        }
                    }
                }
            }
            depth += 1;
        }
        println!("filled: {}", filled);
        // Fill in remaining values by reverse search
        while filled < S {
            for i in 0..S {
                if table.get(i) == EMPTY {
                    let mut mind = EMPTY;
                    for j in 0..18 {
                        let next = make_move(i, j);
                        let d = table.get(next);
                        if d != 100 {
                            mind = std::cmp::min(mind, d + 1);
                        }
                    }
                    if mind < EMPTY {
                        table.set(i, mind);
                        filled += 1;
                    }
                }
            }
            depth += 1;
        }
        return table;
    }
}

// TODO: define make_move for all needed coordinates (using move tables)