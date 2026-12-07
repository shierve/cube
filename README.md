# cube

A Rubik's cube library in Rust with a fast solver based on
[Kociemba's two-phase algorithm](https://kociemba.org/math/twophase.htm). It
solves random cubes in 20 moves or fewer, usually in well under a second.

```rust
use cube::solvers::kociemba::solver::KociembaSolver;
use cube::solvers::solver::Solver;
use cube::{Algorithm, Cube};

let mut cube = Cube::new();
cube.apply_algorithm(&Algorithm::from_string("R U R' U' F2 D L2 B'"));

// Stop at the first solution of at most 20 moves, or after 100 ms.
let solution = KociembaSolver::new().solve(&cube, Some(20), Some(100)).unwrap();
println!("{}", solution.solution);
```

```sh
cargo run --release --example solve -- "R U R' U' F2 D L2 B'"
cargo run --release --example scramble 10   # random-state scrambles
cargo run --release                         # benchmark
```

## How it works

Phase 1 orients every piece and moves the middle-layer edges into the middle layer,
which puts the cube in the subgroup `<U, D, R2, L2, F2, B2>`. Phase 2 then solves it
using only those moves. Both phases are IDA* searches over small integer
coordinates, using precomputed move tables and pruning tables (built in about
0.1 s). The solver keeps looking for shorter solutions until it reaches the
target length or the time limit.
