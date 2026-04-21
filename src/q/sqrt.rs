use super::*;

impl<const A: Precision, B> Q<A, B>
where
    B: ops::Int,
    B: ops::Prim,
    B: ops::Unsigned,
    (): SupportedPrecision<A>,
    (): SupportedInt<B>,
    (): Supported<A, B> {
    #[inline]
    pub fn sqrt(self) -> Result<Self> {
        let n: B = self.0;
        if n == B::AS_0 || n == B::AS_1 {
            let ret: Self = n.into();
            return Ok(ret)
        }
        let mut ret: B = n.checked_div(B::AS_2).ok_or_else(division_by_zero)?;
        let mut last: B;
        loop {
            last = ret;
            ret = add(ret, div::<A, _>(n, ret)?)?;
            ret = div::<A, _>(ret, B::AS_2)?;
            if ret == last || ret == last.checked_add(B::AS_1).unwrap_or(ret) {
                break
            }
        }
        let n: B = ret;
        let ret: Self = n.into();
        Ok(ret)
    }
}
