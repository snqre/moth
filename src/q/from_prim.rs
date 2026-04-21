use super::*;
use ops::ToPrimInt as _;

pub fn from_f32<const A: Precision, B>(x: f32) -> Result<Q<A, B>> 
where
    B: ops::Int,
    B: ops::Prim {
    let ret: f32 = 10f32.powi(A as i32);
    let ret: i32 = (x * ret).round() as i32;
    let ret: B = ret.to_int()?;
    let ret: q::Q<A, B> = ret.into();
    Ok(ret)
}