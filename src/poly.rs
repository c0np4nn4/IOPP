use crate::field::FE;

#[derive(Debug, Clone, PartialEq)]
pub struct Poly {
    // coeffs
    // For polynomial p(x) = \sum_{i=1}^{n} c_i x^i, coeffs[i] == c_i
    pub coeffs: Vec<FE>,
}

impl Poly {
    pub fn new(mut coeffs: Vec<FE>) -> Self {
        // e.g., [0, 1, 0, 0] => [0, 1]
        while coeffs.len() > 1 && coeffs.last().unwrap().value() == 0 {
            coeffs.pop();
        }

        Poly { coeffs }
    }

    // degree
    pub fn degree(&self) -> usize {
        self.coeffs.len() - 1
    }

    // Algorithm: Horner's method
    pub fn evaluate(&self, x: FE) -> FE {
        let mut res = FE(0);

        // P(x) = c_0 + x(c_1 + x(c_2 + \cdots x(c_n)))
        //
        // e.g., c_0 + c_1x^1 + c_2x^2 + c_3x^3 == c_0 + x(c_1 + x(c_2 + x(c_3)))
        for coeff in self.coeffs.iter().rev() {
            res = x * res + *coeff;
        }

        res
    }

    pub fn evaluate_on_domain(&self, domain: &[FE]) -> Vec<FE> {
        domain.iter().map(|&x| self.evaluate(x)).collect()
    }
}
