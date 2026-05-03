// Field Element
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FE(pub u64);

// BabyBear Prime: 2^{43} - 2^{27} + 1
// \therefore Subgroup size == 2^{27}, deals with "smooth domain" for FRI
// MODULUS == P
pub(crate) const MODULUS: u64 = 2_013_265_921;

pub mod domain;
pub mod element;
