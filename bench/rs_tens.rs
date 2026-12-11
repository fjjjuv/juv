fn main() {
    let t = std::time::Instant::now();
    let a = vec![1.5f64; 100000];
    let b = vec![2.5f64; 100000];
    let mut acc = 0.0;
    for _ in 0..20 {
        let c: Vec<f64> = a.iter().zip(&b).map(|(x,y)| x*y).collect();
        acc += c.iter().sum::<f64>();
    }
    println!("{} {:?}", acc, t.elapsed());
}
