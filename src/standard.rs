use std::hint::black_box;

const N: usize = 1 << 20; // ~1M elements

fn lower_bound(t: &[i32], x: i32) -> i32 {
    let (mut lo, mut hi) = (0usize, t.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if t[mid] < x {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    t[lo.min(t.len() - 1)]
}

fn main() {
    let t: Vec<i32> = (0..N as i32).collect();
    let queries: Vec<i32> = (0..10_000_000).map(|i| (i * 7 + 13) % N as i32).collect();
    for &q in &queries {
        black_box(lower_bound(&t, black_box(q)));
    }
}
