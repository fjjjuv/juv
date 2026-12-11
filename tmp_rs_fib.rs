use std::hint::black_box;
fn fib(n: i64) -> i64 { if n < 2 { n } else { fib(n-1) + fib(n-2) } }
fn main() {
    let t = std::time::Instant::now();
    let mut r = 0;
    for _ in 0..8 { r = fib(black_box(25)); }
    println!("{} {:?}", r, t.elapsed());
}
