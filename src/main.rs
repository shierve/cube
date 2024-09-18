mod utils;
mod cube;
mod algorithm;
use crate::cube::*;

fn t_perm(c: &mut Cube) {
    c.r();
    c.u();
    c.r_prime();
    c.u_prime();

    c.r_prime();
    c.f();
    c.r2();
    c.u_prime();

    c.r_prime();
    c.u_prime();

    c.r();
    c.u();
    c.r_prime();
    c.f_prime();
}

fn main() {
    let mut c = Cube::new();
    println!("Hello, world!");
    // t_perm(&mut c);
    c.l();
    // let c = Cube::from_string("YYGWBRBGWORYYBWWOOOYWOYOYOGRBRRBRGWRWGGBOBWWBRGRBOYGGY".to_owned(), Cube::STANDARD_COLOR_SCHEME);
    let cube = Cube::from_string("GWRBRRBRRRBOYGGRGYWWWGGBOBBGWBRBGYYWWOYOYOOYGWOORYYBWO", Cube::STANDARD_COLOR_SCHEME);
    // let cube = Cube::from_string("GWRBRRBRG RBOYGGRGR WWWGGBOBW GWBRBGYYG WOYOYOOYW WOORYYBWW".to_owned(), Cube::STANDARD_COLOR_SCHEME);
    println!("{}", cube.to_string());
    println!("{}", cube.debug());
}
