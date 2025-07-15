use std::cmp::Ordering;

use preserves::*;

#[test]
fn signed_integer_zero_equals_u128_zero() {
    let z1 = SignedInteger::from(0);
    let z2 = 0u128;
    assert_eq!(value_cmp::<IOValue, _, _>(&z1, &z2), Ordering::Equal);
}

#[test]
fn signed_integer_zero_equals_usize_zero() {
    let z1 = SignedInteger::from(0);
    let z2 = 0usize;
    assert_eq!(value_cmp::<IOValue, _, _>(&z1, &z2), Ordering::Equal);
}

#[test]
fn signed_integer_zero_equals_isize_zero() {
    let z1 = SignedInteger::from(0);
    let z2 = 0isize;
    assert_eq!(value_cmp::<IOValue, _, _>(&z1, &z2), Ordering::Equal);
}