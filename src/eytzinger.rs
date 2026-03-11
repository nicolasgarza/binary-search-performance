use std::hint::black_box;

const N: usize = 1 << 20;

fn build_eytzinger(sorted: &[i32], eyt: &mut [i32], k: usize, i: &mut usize) {
    if k < eyt.len() {
        build_eytzinger(sorted, eyt, 2 * k, i);
        eyt[k] = sorted[*i];
        *i += 1;
        build_eytzinger(sorted, eyt, 2 * k + 1, i);
    }
}

fn lower_bound_eytzinger(t: &[i32], n: usize, x: i32) -> i32 {
    let mut k = 1usize;
    while k <= n {
        k = 2 * k + (t[k] < x) as usize;
    }
    k >>= k.trailing_ones() + 1;
    t[k]
}

fn main() {
    let sorted: Vec<i32> = (0..N as i32).collect();
    let mut eyt = vec![i32::MIN; N + 1]; // 1-indexed, eyt[0] = sentinel
    let mut i = 0;
    build_eytzinger(&sorted, &mut eyt, 1, &mut i);

    let queries: Vec<i32> = (0..10_000_000).map(|i| (i * 7 + 13) % N as i32).collect();
    for &q in &queries {
        black_box(lower_bound_eytzinger(&eyt, N, black_box(q)));
    }
}
