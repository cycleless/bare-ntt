#[inline(always)]
pub fn split_half_mut(slice: &mut [u64]) -> (&mut [u64], &mut [u64]) {
    let mid = slice.len() / 2;
    slice.split_at_mut(mid)
}
