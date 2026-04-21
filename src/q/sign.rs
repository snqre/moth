use super::*;

impl<const A: Precision, B> Q<A, B>
where
    B: ops::Int,
    B: ops::Signed {
    #[inline]
    pub fn to_negative(self) -> Self {
        let n: B = self.0;
        if n == B::AS_0 {
            return self
        }
        let n: B = B::AS_0 - n;
        let ret: Self = n.into();
        ret
    }

    #[inline]
    pub fn to_positive(self) -> Self {
        let n: B = self.0;
        if n >= B::AS_0 {
            return self
        }
        let n: B = B::AS_0 - n;
        let ret: Self = n.into();
        ret
    }
}
