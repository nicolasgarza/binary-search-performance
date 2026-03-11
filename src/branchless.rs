use std::hint::black_box;

const N: usize = 1 << 20;

fn lower_bound_branchless(t: &[i32], x: i32) -> i32 {
    let mut base = 0usize;
    let mut len = t.len();
    while len > 1 {
        let half = len / 2;
        // This comparison-to-index pattern typically compiles to cmov
        base += (t[base + half - 1] < x) as usize * half;
        len -= half;
    }
    t[base]
}

fn main() {
    let t: Vec<i32> = (0..N as i32).collect();
    let queries: Vec<i32> = (0..10_000_000).map(|i| (i * 7 + 13) % N as i32).collect();
    for &q in &queries {
        black_box(lower_bound_branchless(&t, black_box(q)));
    }
}
