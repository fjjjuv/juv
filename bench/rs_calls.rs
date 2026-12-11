use std::hint::black_box;
fn nop(x: i64) -> i64 { x }
fn main() {
    let t = std::time::Instant::now();
    let mut s = 0;
    for i in 0..2000000 { s = nop(black_box(i)); }
    println!("{} {:?}", s, t.elapsed());
}
