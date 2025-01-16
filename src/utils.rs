#[derive(Debug, Copy, Clone)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

pub fn fact(n: usize) -> usize {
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