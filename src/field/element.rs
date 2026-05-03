use std::ops::{Add, Div, Mul, Sub};

use crate::{
    field::{FE, MODULUS},
    utils::square_and_multiply,
};

impl FE {
    pub fn new(value: u64) -> Self {
        FE(value % MODULUS)
    }

    // get function
    pub fn value(&self) -> u64 {
        self.0
    }

    // opreation: x^{n} \pmod P
    // Algorithm: Square and Multiply
    pub fn pow(&self, exp: u64) -> Self {
        let base = self.0;

        let res = square_and_multiply(base, exp, MODULUS);

        FE(res)
    }

    // Inverse element
    // Algorithm: Fermat's Little Theorem, x^{P-2} \equiv x^{-1} \pmod P
    pub fn inv(&self) -> Self {
        assert!(self.0 != 0, "FE(0) has no inverse element");
        self.pow(MODULUS - 2)
    }
}

// Operation Overloading (Add, Sub, Mul, Div)
impl Add for FE {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        // prevent overflow
        let val = (self.0 + other.0) % MODULUS;

        FE(val)
    }
}

impl Sub for FE {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        // prevent underflow
        let val = ((self.0 + MODULUS) - other.0) % MODULUS;

        FE(val)
    }
}

impl Mul for FE {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        // prevent overflow
        let val = (self.0 as u128 * other.0 as u128) % (MODULUS as u128);

        FE(val as u64)
    }
}

impl Div for FE {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        self * other.inv()
    }
}
