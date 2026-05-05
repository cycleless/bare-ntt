use crate::alias_enforcer::split_half_mut;
use crate::aot::TWIDDLES;
use crate::field_goldilocks::{add, mul, sub};

pub fn butterfly_layer(x: &[u64], y: &mut [u64], n: usize, s: usize, twiddle_stride: usize) {
    let half_n = n / 2;
    let (y_lo, y_hi) = split_half_mut(y);

    for i in 0..half_n {
        let j = i % s;
        let k = i / s;

        let twiddle = TWIDDLES[k * twiddle_stride];

        let idx0 = k * 2 * s + j;
        let idx1 = idx0 + s;

        let u = x[idx0];
        let v = mul(x[idx1], twiddle);

        y_lo[i] = add(u, v);
        y_hi[i] = sub(u, v);
    }
}
