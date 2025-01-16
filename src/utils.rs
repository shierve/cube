#[derive(Debug, Copy, Clone)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

pub const LOWFACTS: [usize; 13] = [1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880, 3628800, 39916800, 479001600];

pub fn fact(n: usize) -> usize {
    if n <= 12 {
        return LOWFACTS[n];
    }
    let mut f = n;
    for i in 2..n {
        f *= i;
    }
    return f;
}

pub fn choose(n: usize, k: usize)  -> usize {
    if (k == 0) || (k == n) {
        return 1;
    }
    let mut num = n;
    for i in 1..k {
        num *= n - i;
    }
    return num / fact(k);
}