use super::*;

impl<const A: Precision, B> Q<A, B>
where
    B: ops::Int,
    B: ops::Prim,
    (): SupportedPrecision<A>,
    (): SupportedInt<B>,
    (): Supported<A, B> {
    #[inline]
    pub fn tan(self) -> Result<Q<A, B>> {
        let n: B = self.0;
        let n: B = tan::<A, B>(n)?;
        let n: Self = n.into();
        Ok(n)
    }

    #[inline]
    pub fn sin(self) -> Result<Q<A, B>> {
        let n: B = self.0;
        let n: B = sin::<A, B>(n)?;
        let n: Self = n.into();
        Ok(n)
    }

    #[inline]
    pub fn cos(self) -> Result<Q<A, B>> {
        let n: B = self.0;
        let n: B = cos::<A, B>(n)?;
        let n: Self = n.into();
        Ok(n)
    }
}

#[inline]
pub(super) fn tan<const A: Precision, B>(rad_angle: B) -> Result<B>
where
    B: ops::Int,
    B: ops::Prim,
    (): SupportedPrecision<A>,
    (): SupportedInt<B>,
    (): Supported<A, B> {
    let x: B = sin::<A, B>(rad_angle)?;
    let y: B = cos::<A, B>(rad_angle)?;
    let n: B = div::<A, B>(x, y)?;
    Ok(n)
}

#[inline]
pub(super) fn sin<const A: Precision, B>(rad_angle: B) -> Result<B>
where
    B: ops::Int,
    B: ops::Prim,
    (): SupportedPrecision<A>,
    (): SupportedInt<B>,
    (): Supported<A, B> {
    cos::<A, B>(sub(to_rad::<A, B>(deg_as_90::<A, B>()?)?, rad_angle)?)
}

#[inline]
pub(super) fn cos<const A: Precision, B>(rad_angle: B) -> Result<B>
where
    B: ops::Int,
    B: ops::Prim,
    (): SupportedPrecision<A>,
    (): SupportedInt<B>,
    (): Supported<A, B> {
    let scale: B = scale::<A, B>();
    let pi_0: B = pi::<A, B>();
    let pi_1: B = pi_0.checked_mul(B::AS_2).ok_or_else(overflow)?;
    let mut n: B = rad_angle % pi_1;
    if n < B::AS_0 {
        n = n.checked_add(pi_1).ok_or_else(overflow)?;
    }
    if n > pi_0 {
        n = n.checked_sub(pi_1).ok_or_else(underflow)?;
    }
    let mut ret: B = scale;
    let mut term: B = scale;
    let mut sign: bool = true;
    let mut k: B = B::AS_1;
    loop {
        let f: B = (B::AS_2 * k - B::AS_1) * (B::AS_2 * k);
        term = muldiv(term, n, scale)?;
        term = muldiv(term, n, scale)?;
        term = term.checked_div(f).ok_or_else(division_by_zero)?;
        if term == B::AS_0 {
            break
        }
        ret = if sign {
            ret.checked_sub(term).ok_or_else(underflow)?
        } else {
            ret.checked_add(term).ok_or_else(overflow)?
        };
        sign = !sign;
        k = k.checked_add(B::AS_1).ok_or_else(overflow)?;
    }
    Ok(ret)
}

pub(super) fn to_deg<const A: Precision, B>(rad_angle: B) -> Result<B>
where
    B: ops::Int,
    B: ops::Prim,
    (): SupportedPrecision<A>,
    (): SupportedInt<B>,
    (): Supported<A, B> {
    muldiv(rad_angle, as_180::<B>() * scale::<A, B>(), pi::<A, B>())
}

#[inline]
pub(super) fn to_rad<const A: Precision, B>(deg_angle: B) -> Result<B>
where
    B: ops::Int,
    B: ops::Prim,
    (): SupportedPrecision<A>,
    (): SupportedInt<B>,
    (): Supported<A, B> {
    muldiv(deg_angle, pi::<A, B>(), as_180::<B>() * scale::<A, B>())
}

#[inline]
fn deg_as_90<const A: Precision, B>() -> Result<B>
where
    B: ops::Int,
    B: ops::Prim,
    (): SupportedPrecision<A>,
    (): SupportedInt<B>,
    (): Supported<A, B> {
    let deg: B = if B::SIGNED {
        let n: i128 = 90;
        let n: B = unsafe {
            n.try_into().unwrap_unchecked()
        };
        n
    } else {
        let n: u128 = 90;
        let n: B = unsafe {
            n.try_into().unwrap_unchecked()
        };
        n
    };
    let ret: B = deg.checked_mul(scale::<A, B>()).ok_or(Error::Overflow)?;
    Ok(ret)
}
