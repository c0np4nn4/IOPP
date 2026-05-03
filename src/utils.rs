/// Exponent e := (e_n, e_{n-1}, \dots, e_1) where e_i \in \lbrace 0, 1 \rbrace
/// If e_i == 1, then multiply 'base' one time
/// If e_i == 0, then simply square the 'base'
pub fn square_and_multiply(base: u64, exp: u64, modulus: u64) -> u64 {
    let mut base = base;
    let mut exp = exp;

    let mut res = 1u64;

    while exp > 0 {
        if exp % 2 == 1 {
            res = (res * base) % modulus;
        }

        base = (base * base) % modulus;

        exp /= 2;
    }

    res
}
