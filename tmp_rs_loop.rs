fn main() {
    let t = std::time::Instant::now();
    let mut s = 0;
    for i in 0..2000000 { s = i; }
    println!("{} {:?}", s, t.elapsed());
}
