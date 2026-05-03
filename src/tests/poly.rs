use crate::{field::FE, poly::Poly};

#[test]
fn polynomial() {
    let coeffs = vec![1, 237, 7, 2, 0, 24, 2, 1, 0, 0];
    let coeffs = coeffs.iter().map(|&c| FE(c)).collect::<Vec<FE>>();

    // p(x)
    let p = Poly::new(coeffs);

    assert_eq!(p.degree(), 7);
    assert_eq!(p.coeffs.len(), 8);
}

#[test]
fn poly_evaluation() {
    let coeffs = vec![2, 3, 1];
    let coeffs = coeffs.iter().map(|&c| FE(c)).collect::<Vec<FE>>();

    let p = Poly::new(coeffs);

    let x = FE::new(4);

    assert_eq!(p.evaluate(x).value(), 30);
}

#[test]
fn poly_evaluationon_domain() {
    // p(x) = 1 + x
    let p = Poly::new(vec![FE(1), FE(1)]);

    // evaluation domain: [1, w^1, w^2, w^3]
    let w = FE::get_root_of_unity(4);
    let domain = FE::generate_eval_domain(4);

    let evals = p.evaluate_on_domain(&domain);

    // println!("evals: {:?}", evals);

    // p(0) = 1 + w^0 = 1 + 1 = 2
    assert_eq!(evals[0], FE(2));

    // p(1) = 1 + w
    assert_eq!(evals[1], FE(1) + w);
}
