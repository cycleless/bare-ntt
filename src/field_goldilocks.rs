pub const MODULUS: u64 = 0xFFFFFFFF00000001;

#[inline(always)]
pub const fn add(a: u64, b: u64) -> u64 {
    let (res, carry) = a.overflowing_add(b);

    let over = carry || res >= MODULUS;
    res.wrapping_sub(if over { MODULUS } else { 0 })
}

#[inline(always)]
pub const fn sub(a: u64, b: u64) -> u64 {
    let (res, borrow) = a.overflowing_sub(b);
    res.wrapping_add(if borrow { MODULUS } else { 0 })
}

#[inline(always)]
pub fn mul(a: u64, b: u64) -> u64 {
    let a_lo = (a as u32) as u64;
    let a_hi = a >> 32;
    let b_lo = (b as u32) as u64;
    let b_hi = b >> 32;

    let lo = a_lo * b_lo;
    let mid1 = a_hi * b_lo;
    let mid2 = a_lo * b_hi;
    let hi = a_hi * b_hi;

    let (mid_sum, carry_mid) = mid1.overflowing_add(mid2);
    let mid_lo = (mid_sum as u32) as u64;
    let mid_hi = mid_sum >> 32;

    let (res_lo, carry_lo) = lo.overflowing_add(mid_lo << 32);
    let res_hi = hi + mid_hi + ((carry_mid as u64) << 32) + (carry_lo as u64);

    let hi_32 = res_hi << 32;
    let (t0, borrow1) = res_lo.overflowing_sub(res_hi);
    let (t1, carry1) = t0.overflowing_add(hi_32);

    let under = 0u64.wrapping_sub(borrow1 as u64) & MODULUS;
    let over = 0u64.wrapping_sub(carry1 as u64) & MODULUS;

    let (t2, _) = t1.overflowing_add(under);
    let (res, _) = t2.overflowing_sub(over);

    if res >= MODULUS {
        res - MODULUS
    } else {
        res
    }
}
