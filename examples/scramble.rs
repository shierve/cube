//! Generates random-state scrambles: a uniformly random cube, solved with the
//! Kociemba solver, gives a scramble by reversing the solution.
//!
//! Run with `cargo run --release --example scramble [count]`.

use cube::scramblers::kociemba::KociembaScrambler;
use cube::scramblers::scrambler::Scrambler;

fn main() {
    let count = std::env::args()
        .nth(1)
        .map(|n| n.parse().expect("count must be a number"))
        .unwrap_or(5);
    let scrambler = KociembaScrambler::new();
    for i in 1..=count {
        let scramble = scrambler.generate_scramble(Some(22), Some(1000));
        println!("{i:>3}. {scramble}");
    }
}
