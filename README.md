# cube

A Rubik's cube library in Rust, with a fast implementation of
[Kociemba's two-phase algorithm](https://kociemba.org/math/twophase.htm) and a
random-state scramble generator.

- Solves random cubes in 20 moves or fewer, typically in well under a second
  after building the lookup tables (about 0.1 s).
- Full cube model: face turns, slice moves, wide moves and rotations, with
  parsing and printing in standard notation.
- No `unsafe` code, and a single dependency (`rand`).

## Usage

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

Examples:

```sh
cargo run --release --example solve -- "R U R' U' F2 D L2 B'"
cargo run --release --example scramble 10
cargo run --release            # benchmark
```

## How the solver works

Kociemba's algorithm splits solving into two searches:

1. **Phase 1** orients every piece and moves the four middle-layer edges into
   the middle layer. The cube is then in the subgroup
   `H = <U, D, R2, L2, F2, B2>`.
2. **Phase 2** solves the cube using only moves from `H`, which keep phase 1
   intact.

Each phase is an [IDA*](https://en.wikipedia.org/wiki/Iterative_deepening_A*)
search over *coordinates*: small integers that encode the relevant part of the
cube (for example, the orientation of the 8 corners is one of 3^7 = 2187
values).

- **Move tables** give the coordinate after each of the 18 moves, so the search
  never touches a full cube model.
- **Pruning tables** store, for pairs of coordinates, the exact number of moves
  needed to solve them. That number is a lower bound on the moves needed for
  the whole cube, which lets the search skip most branches.

The first solution found is usually a few moves longer than needed, so the
solver keeps trying longer phase-1 solutions, since a longer phase 1 often allows a much
shorter phase 2. It stops when it finds a solution short enough or runs out of
time.

| Module | Contents |
|---|---|
| [`cube`](src/cube.rs) | Cube model, moves, validity and solvability checks |
| [`algorithm`](src/algorithm.rs) | Moves and algorithms, notation parsing |
| [`solvers/kociemba`](src/solvers/kociemba) | Coordinates, move tables, pruning tables, two-phase search |
| [`scramblers`](src/scramblers) | Random-state scrambles |

## Development

```sh
cargo test        # tests are built with optimizations, as the tables are large
cargo clippy --all-targets
cargo fmt --check
```

## Roadmap

- CFOP solver
- M2/OP blindfolded memo generation
