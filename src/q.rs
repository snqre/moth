use super::*;

modwire::expose!(
	pub arithmetic
	pub r#as
	pub cast
	pub clone
	pub eq
	pub from
	pub from_prim
	pub lerp
	pub muldiv
	pub ord
	pub pi
	pub round
	pub scale
	pub sign
	pub sqrt
	pub supported
	pub to_prim
	pub trig
);

pub type Result<T = ()> = core::result::Result<T, Error>;

#[repr(u8)]
#[derive(Debug)]
#[derive(Clone)]
#[derive(PartialEq)]
#[derive(Eq)]
#[derive(PartialOrd)]
#[derive(Ord)]
#[derive(Hash)]
#[derive(thiserror::Error)]
#[derive(serde::Serialize)]
#[derive(serde::Deserialize)]
pub enum Error {
    #[error(transparent)]
    Ops(#[from] ops::Error),
    #[error("Overflow")]
    Overflow,
    #[error("Underflow")]
    Underflow,
    #[error("Division by zero")]
    DivisionByZero,
    #[error("Modulo by zero")]
    ModuloByZero,
    #[error("Unsupported conversion")]
    UnsupportedConversion,
    #[error("Out of bounds")]
    OutOfBounds
}

pub type Precision = u8;

#[derive(Hash)]
pub struct Q<const A: Precision, B>(B);

#[cold]
#[inline(never)]
fn division_by_zero_err<T>() -> Result<T> {
    Err(division_by_zero())
}

#[cold]
#[inline(never)]
fn division_by_zero() -> Error {
    Error::DivisionByZero
}

#[cold]
#[inline(never)]
fn overflow_err<T>() -> Result<T> {
    Err(overflow())
}

#[cold]
#[inline(never)]
fn overflow() -> Error {
    Error::Overflow
}

#[cold]
#[inline(never)]
fn underflow_err<T>() -> Result<T> {
    Err(underflow())
}

#[cold]
#[inline(never)]
fn underflow() -> Error {
    Error::Underflow
}
