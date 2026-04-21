use super::*;

impl<const A: Precision, B> Q<A, B> {
    #[inline]
    pub fn cast<const C: u8>(self) -> Result<Q<C, B>>
    where
        B: ops::Int,
        B: ops::Prim,
        (): SupportedPrecision<A>,
        (): SupportedPrecision<C>,
        (): SupportedInt<B>,
        (): Supported<A, B>,
        (): Supported<C, B> {
        let n: B = self.0;
        let old_scale: B = scale::<A, B>();
        let new_scale: B = scale::<C, B>();
        let n: B = muldiv(n, new_scale, old_scale)?;
        let n: Q<C, B> = n.into();
        Ok(n)
    }
}

#[inline]
pub(super) fn cast<const A: Precision, const B: Precision, C>(n: C) -> Result<C>
where
    C: ops::Int,
    C: ops::Prim,
    (): SupportedPrecision<A>,
    (): SupportedPrecision<B>,
    (): SupportedInt<C>,
    (): Supported<A, C>,
    (): Supported<B, C> {
    let old_scale: C = scale::<A, C>();
    let new_scale: C = scale::<B, C>();
    let n: C = muldiv(n, new_scale, old_scale)?;
    Ok(n)
}
