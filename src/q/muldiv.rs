use super::*;

#[inline]
pub(super) fn muldiv<T>(
    x: T,
    y: T,
    z: T
) -> Result<T>
where
    T: ops::Int,
    T: ops::Prim {
    if z == T::AS_0 {
        return division_by_zero_err()
    }
    match (T::BITS_AS_U128, T::SIGNED) {
        (_, true) if T::BITS_AS_U128 <= 64 => {
            let n: T = x.checked_mul(y).ok_or_else(overflow)?;
            let n: T = n / z;
            Ok(n)
        },
        (_, false) if T::BITS_AS_U128 < 128 => {
            let (a, b) = wide_mul(x, y)?;
            if b >= z {
                return overflow_err()
            }
            let ret: T = if b == T::AS_0 {
                a
            } else {
                fold(a, b, z)?
            };
            let ret: T = ret / z;
            Ok(ret)
        },
        (128, _) => {
            let n: T = x.checked_mul(y).ok_or_else(overflow)?;
            Ok(n / z)
        },
        _ => unsafe {
            core::hint::unreachable_unchecked()
        }
    }
}

#[inline]
fn wide_mul<T>(x: T, y: T) -> Result<(T, T)>
where
    T: ops::Int {
    if T::SIGNED {
        signed_wide_mul(x, y)
    } else {
        unsigned_wide_mul(x, y)
    }
}

#[inline]
fn signed_wide_mul<T>(x: T, y: T) -> Result<(T, T)>
where
    T: ops::Int {
    debug_assert!(T::SIGNED);
    debug_assert!(T::BITS_AS_U128 <= 64);
    let a: T = T::BITS;
    let b: T = T::AS_2;
    let n: T = a / b;
    let mask: T = T::AS_1 << n;
    let mask: T = mask - T::AS_1;
    let (lo_lo, lo_hi, hi_lo, hi_hi) = {
        let x_lo: T = x & mask;
        let x_hi: T = x >> n;
        let y_lo: T = y & mask;
        let y_hi: T = y >> n;
        let lo_lo: T = x_lo.checked_mul(y_lo).ok_or_else(overflow)?;
        let lo_hi: T = x_lo.checked_mul(y_hi).ok_or_else(overflow)?;
        let hi_lo: T = x_hi.checked_mul(y_lo).ok_or_else(overflow)?;
        let hi_hi: T = x_hi.checked_mul(y_hi).ok_or_else(overflow)?;
        (lo_lo, lo_hi, hi_lo, hi_hi)
    };
    let a: T = lo_hi.checked_add(hi_lo).ok_or_else(overflow)?;
    let b: T = a << n;
    let hi: T = if lo_lo > lo_lo.wrapping_add(b) {
        T::AS_1
    } else {
        T::AS_0
    };
    let hi: T = hi_hi
        .checked_add(a >> n)
        .ok_or_else(overflow)?
        .checked_add(hi)
        .ok_or_else(overflow)?;
    let lo: T = lo_lo.wrapping_add(b);
    Ok((lo, hi))
}

#[inline]
fn unsigned_wide_mul<T>(x: T, y: T) -> Result<(T, T)>
where
    T: ops::Int {
    debug_assert!(!T::SIGNED);
    debug_assert!(T::BITS_AS_U128 <= 64);
    let (x, y) = unsafe {
        let x: u128 = x.try_into().unwrap_unchecked();
        let y: u128 = y.try_into().unwrap_unchecked();
        (x, y)
    };
    let (a, b) = {
        let x_hi: u128 = x >> 64;
        let x_lo: u128 = x & 0xFFFFFFFFFFFFFFFF;
        let y_hi: u128 = y >> 64;
        let y_lo: u128 = y & 0xFFFFFFFFFFFFFFFF;
        let lo_lo: u128 = x_lo * y_lo;
        let lo_hi: u128 = x_lo * y_hi;
        let hi_lo: u128 = x_hi * y_lo;
        let hi_hi: u128 = x_hi * y_hi;
        let m: u128 = lo_hi + hi_lo;
        let c: u128 = (m < lo_hi) as u128;
        let c: u128 = c << 64;
        let m_lo: u128 = m << 64;
        let m_hi: u128 = m >> 64;
        let a: u128 = lo_lo.wrapping_add(m_lo);
        let b: u128 = hi_hi + m_hi;
        let b: u128 = b + c;
        let b: u128 = b + (a < lo_lo) as u128;
        (a, b)
    };
    if T::BITS_AS_U128 == 128 {
        unsafe {
            let a: T = a.try_into().unwrap_unchecked();
            let b: T = b.try_into().unwrap_unchecked();
            return Ok((a, b))
        }
    }
    if a > T::MAX_AS_U128 || b > T::MAX_AS_U128 {
        return overflow_err()
    }
    let (a, b) = unsafe {
        let a: T = a.try_into().unwrap_unchecked();
        let b: T = b.try_into().unwrap_unchecked();
        (a, b)
    };
    Ok((a, b))
}

#[inline]
fn fold<T>(
    x: T,
    y: T,
    z: T
) -> Result<T>
where
    T: ops::Int {
    if T::SIGNED {
        signed_fold(x, y, z)
    } else {
        unsigned_fold(x, y, z)
    }
}

#[inline]
fn signed_fold<T>(
    x: T,
    y: T,
    z: T
) -> Result<T>
where
    T: ops::Int {
    debug_assert!(T::SIGNED);
    let (x, y, z) = unsafe {
        let x: i128 = x.try_into().unwrap_unchecked();
        let y: i128 = y.try_into().unwrap_unchecked();
        let z: i128 = z.try_into().unwrap_unchecked();
        (x, y, z)
    };
    let n: i128 = (((((y % z) << 64) | (x >> 64)) % z) << 64) | (x & 0xFFFFFFFFFFFFFFFF);
    if n > T::MAX_AS_I128 {
        overflow_err()
    } else if n < T::MIN_AS_I128 {
        underflow_err()
    } else {
        let n: T = unsafe {
            n.try_into().unwrap_unchecked()
        };
        Ok(n)
    }
}

#[inline]
fn unsigned_fold<T>(
    x: T,
    y: T,
    z: T
) -> Result<T>
where
    T: ops::Int {
    debug_assert!(!T::SIGNED);
    let (x, y, z) = unsafe {
        let x: u128 = x.try_into().unwrap_unchecked();
        let y: u128 = y.try_into().unwrap_unchecked();
        let z: u128 = z.try_into().unwrap_unchecked();
        (x, y, z)
    };
    let n: u128 = (((((y % z) << 64) | (x >> 64)) % z) << 64) | (x & 0xFFFFFFFFFFFFFFFF);
    if n > T::MAX_AS_U128 {
        overflow_err()
    } else {
        let n: T = unsafe {
            n.try_into().unwrap_unchecked()
        };
        Ok(n)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn ok<T>(outcome: Result<T>, v: T)
    where
        T: core::fmt::Debug,
        T: PartialEq {
        assert_eq!(outcome.unwrap(), v);
    }

    fn err<T>(outcome: Result<T>, e: Error)
    where
        T: core::fmt::Debug {
        assert_eq!(outcome.unwrap_err(), e);
    }

    #[test]
    fn div_by_zero_signed() {
        err(muldiv::<i32>(10, 20, 0), Error::DivisionByZero);
    }

    #[test]
    fn div_by_zero_unsigned() {
        err(muldiv::<u32>(10, 20, 0), Error::DivisionByZero);
    }

    #[test]
    fn simple_signed() {
        ok(muldiv::<i32>(6, 10, 3), 20);
        ok(muldiv::<i32>(-6, 10, 3), -20);
        ok(muldiv::<i32>(-6, -10, 3), 20);
    }

    #[test]
    fn simple_unsigned() {
        ok(muldiv::<u32>(6, 10, 3), 20);
        ok(muldiv::<u32>(0, 123, 7), 0);
    }

    #[test]
    fn signed_overflow_narrow() {
        err(muldiv::<i32>(i32::MAX, 2, 1), Error::Overflow);
    }

    #[test]
    fn unsigned_overflow_narrow() {
        err(muldiv::<u32>(u32::MAX, 2, 1), Error::Overflow);
    }

    #[test]
    fn unsigned_wide_mul_overflow_even_if_division_fits() {
        let x = u64::MAX;
        let y = 2;
        let z = 2;

        err(muldiv::<u64>(x, y, z), Error::Overflow);
    }

    #[test]
    fn unsigned_wide_mul_overflow() {
        let x: u64 = u64::MAX;
        let y: u64 = u64::MAX;
        let z: u64 = 1;
        err(muldiv::<u64>(x, y, z), Error::Overflow);
    }

    #[test]
    fn signed_wide_mul_overflow_even_if_division_fits() {
        let x = i64::MAX;
        let y = 2;
        let z = 2;

        err(muldiv::<i64>(x, y, z), Error::Overflow);
    }

    #[test]
    fn signed_wide_mul_overflow() {
        err(
            muldiv::<i64>(i64::MAX, i64::MAX, 1),
            Error::Overflow,
        );
    }

    #[test]
    fn signed_fold_overflow() {
        let x = i64::MIN;
        let y = 2;
        let z = 1;
        err(muldiv::<i64>(x, y, z), Error::Overflow);
    }

    #[test]
    fn i128_fast_path() {
        let x: i128 = i128::MAX / 2;
        let y: i128 = 2;
        let z: i128 = 1;

        ok(muldiv::<i128>(x, y, z), i128::MAX - (i128::MAX % 2));
    }

    #[test]
    fn u128_fast_path() {
        let x: u128 = u128::MAX / 2;
        let y: u128 = 2;
        let z: u128 = 1;

        ok(muldiv::<u128>(x, y, z), u128::MAX - (u128::MAX % 2));
    }

    #[test]
    fn identity_cases() {
        ok(muldiv::<i64>(5, 1, 1), 5);
        ok(muldiv::<u64>(5, 1, 1), 5);
        ok(muldiv::<i64>(0, 999, 7), 0);
    }
}
