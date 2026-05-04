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

    // FRI folding (generalized n-folding)
    //
    // P(x) = P_0(x^n) + xP_1(x^n) + x^{2}P_2(x^n) + \dots + x^{n-1}P_{n-1}(x^n)
    // P_{\mathcal{next}}(Y) = P_0(Y) + \alpha P_1(Y) + \alpha^2 P_2(Y) + \dots + \alpha^{n-1} P_{n-1}(Y)
    pub fn fold(&self, alpha: FE, n: usize) -> Self {
        //

        // next_len == \lceil \frac{deg(P)}{n} \rceil
        let next_len = (self.coeffs.len() + n - 1) / n;
        let mut next_coeffs = Vec::with_capacity(next_len);

        // P(x) = c_0x^{0} + c_1x^{1} + c_2x^{2} + c_3x^{3} + c_4x^{4} + c_5x^{5} + c_6x^{6} + c_7x^{7}
        // --> P(x) = (c_0 + c_4x^{4}) + x(c_1 + c_5 x^{4}) + x^{2}(c_2 + c_6 x^{4}) + x^{3}(c_3 + c_7^{4})
        // --> P(x) = (c_0 + c_4 Y) + x(c_1 + c_5 Y) + x^{2}(c_2 + c_6 Y) + x^{3}(c_3 + c_7 Y)
        //
        // Let \begin{cases}
        // P_0(Y) = (c_0 + c_4 Y) \\
        // P_1(Y) = (c_1 + c_5 Y) \\
        // P_2(Y) = (c_2 + c_6 Y) \\
        // P_3(Y) = (c_3 + c_7 Y)
        // \end{cases}
        //
        // --> P(x) = P_0(Y) + x P_1(Y) + x^{2} P_2(Y) + x^{3} P_3(Y), where Y = x^{4}
        //
        // Folding ends with putting `challenge` value \alpha into `x`.
        // --> P(\alpha) = P_0(Y) + \alpha P_1(Y) + \alpha^{2} P_2(Y) + \alpha^{3} P_3(Y)
        //               = P(Y)
        for i in 0..next_len {
            let mut combined_coeff = FE(0);
            let mut alpha_pow = FE(1);

            for j in 0..n {
                let coeff_idx = i * n + j;

                if coeff_idx < self.coeffs.len() {
                    combined_coeff = combined_coeff + self.coeffs[coeff_idx] * alpha_pow;
                }

                alpha_pow = alpha_pow * alpha;
            }
            next_coeffs.push(combined_coeff);
        }

        Poly::new(next_coeffs)
    }
}

/// Lagrange Interpolation + Evlauation on interpolated polynomial
pub fn lagrange_evaluate(xs: &[FE], ys: &[FE], eval_point: FE) -> FE {
    let mut res = FE(0);

    // length
    let n = xs.len();

    for i in 0..n {
        let mut term = ys[i];

        for j in 0..n {
            if i != j {
                // L_i(x) = \frac{num}{den}
                let num = eval_point - xs[j];
                let den = xs[i] - xs[j];

                // f(x) = \sum_{i=1}^{n} y_i * L_i(x)
                term = term * (num * den.inv());
            }
        }

        res = res + term;
    }

    res
}
