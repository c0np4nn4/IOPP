use crate::field::{FE, MODULUS};

impl FE {
    // Generator of BabyBear
    pub const GENERATOR: FE = FE(31);

    // For smooth domain of FRI protocol, n must be a power of 2 number.
    pub fn get_root_of_unity(n: u64) -> Self {
        assert!(n.is_power_of_two(), "Domain size must b e a power of 2");
        assert!(
            n <= 1 << 27,
            "Domain size must be less than 2^{{27}} for BabyBear"
        );

        // MODULUS - 1 == 2^{43} - 2^{27} == 2^{27} * (2^{15}-1)
        let exp = (MODULUS - 1) / n;
        Self::GENERATOR.pow(exp)
    }

    // Generate a vector of 'evaluation domain' size n.
    // [1, w, w^{2}, \dots, w^{n-1}]
    pub fn generate_eval_domain(n: usize) -> Vec<Self> {
        let mut domain = Vec::with_capacity(n);

        let w = Self::get_root_of_unity(n as u64);

        let mut cur = FE(1u64);

        // [1, w, w^{2}, \dots, w^{n-1}]
        for _ in 0..n {
            domain.push(cur);

            cur = cur * w;
        }

        domain
    }
}
