mod tests {
    use crate::field::{FE, MODULUS};

    #[test]
    fn fe_add() {
        let a = FE::new(MODULUS - 10);
        let b = FE::new(11);

        let sum = a + b;
        assert_eq!(sum, FE::new(1));
    }

    #[test]
    fn fe_sub() {
        let a = FE::new(MODULUS + 10);
        let b = FE::new(11);

        let sub = a - b;

        assert_eq!(sub, FE::new(MODULUS - 1));
    }

    #[test]
    fn fe_mul() {
        let a = FE::new(5);
        let b = FE::new(7);

        let mul = a * b;

        assert_eq!(mul, FE::new(35));
    }

    #[test]
    fn fe_div() {
        let a = FE::new(5);
        let b = FE::new(7);

        let inv_b = b.inv();

        let div = a / b;
        let val = a * inv_b;

        assert_eq!(div, val);
    }

    #[test]
    fn root_of_unit() {
        let n = 8; // 2^3
        let w = FE::get_root_of_unity(n);

        assert_eq!(w.pow(n), FE(1));

        // w^{n/2} == -1
        // \because \left(w^{n/2}\right)^2 = w^{n} \equiv 1 \pmod P
        assert_eq!(w.pow(n / 2), FE(MODULUS - 1))
    }

    #[test]
    fn domain_generation() {
        let n = 8;
        let eval_domain = FE::generate_eval_domain(n);

        assert_eq!(eval_domain.len(), n);
        assert_eq!(eval_domain[0].value(), 1);

        let w = FE::get_root_of_unity(n as u64);

        // w^{n-1} == w^{n-1}
        assert_eq!(eval_domain[n - 1], w.pow(n as u64 - 1));

        // w^{n-1} * w \equiv 1 \pmod P
        assert_eq!(eval_domain[n - 1] * w, FE(1));
    }
}
