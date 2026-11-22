use std::{hint::black_box, time::Instant};

use noble_core::{EthiopianDate, GregorianDate};

fn main() {
    let start = GregorianDate::new(1900, 1, 1).unwrap().to_jdn();
    let end = GregorianDate::new(2100, 12, 31).unwrap().to_jdn();
    let count = (end - start + 1) as u64;

    let t0 = Instant::now();
    for jdn in start..=end {
        let g = GregorianDate::from_jdn(black_box(jdn)).unwrap();
        let e = g.to_ethiopian().unwrap();
        black_box(e);
    }
    let elapsed_g2e = t0.elapsed();

    let t1 = Instant::now();
    for jdn in start..=end {
        let e = EthiopianDate::from_jdn(black_box(jdn)).unwrap();
        let g = e.to_gregorian();
        black_box(g);
    }
    let elapsed_e2g = t1.elapsed();

    println!(
        "Gregorian->Ethiopian: {count} conversions in {:.2} ms ({:.1} ns/op)",
        elapsed_g2e.as_secs_f64() * 1000.0,
        elapsed_g2e.as_nanos() as f64 / count as f64
    );
    println!(
        "Ethiopian->Gregorian: {count} conversions in {:.2} ms ({:.1} ns/op)",
        elapsed_e2g.as_secs_f64() * 1000.0,
        elapsed_e2g.as_nanos() as f64 / count as f64
    );
}
