// declare constant for empty entry
pub const EMPTY: u8 = 100;

pub struct PruningTable<const S: usize>{
    depth: Vec<u8>,
}

impl<const S: usize> PruningTable<S> {
    pub fn new() -> Self {
        PruningTable {
            depth: vec![EMPTY; S],
        }
    }

    pub fn get(&self, index: usize) -> u8 {
        return self.depth[index];
    }

    pub fn set(&mut self, index: usize, value: u8) {
        self.depth[index] = value;
    }

    pub fn generate(make_move: impl Fn(usize, usize) -> usize, moves: Vec<u8>) -> Self {
        let mut table = PruningTable::new();
        let mut filled: usize = 0;
        table.set(0, 0);
        filled += 1;
        // First move applied only to the solved state
        for j in moves.clone() {
            let next = make_move(0, j as usize);
            if table.get(next) == EMPTY {
                table.set(next, 1);
                filled += 1;
            }
        }
        // Fill in values by forward search
        let mut depth: u8 = 1;
        while filled < (S/2) {
            for i in 1..S {
                if table.get(i) == depth && depth < EMPTY {
                    for j in moves.clone() {
                        let next = make_move(i, j as usize);
                        if table.get(next) == EMPTY {
                            table.set(next, depth + 1);
                            filled += 1;
                        }
                    }
                }
            }
            depth += 1;
        }
        // Fill in remaining values by reverse search
        while filled < S {
            for i in 0..S {
                if table.get(i) == EMPTY {
                    let mut mind = EMPTY;
                    for j in moves.clone() {
                        let next = make_move(i, j as usize);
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
        println!("Pruning table of size {} generated", S);
        println!("{} entries filled", filled);
        return table;
    }
}

// TODO: define make_move for all needed coordinates (using move tables)