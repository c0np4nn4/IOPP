use crate::{
    field::FE,
    fri::{commit_phase, query_phase, verify_phase},
    fs::FS,
    poly::Poly,
};

#[test]
fn fri_commit_phase_reduction() {
    // 1. polynomial
    let coeffs: Vec<FE> = (1..=16).map(|i| FE(i)).collect();

    let poly = Poly::new(coeffs);

    // 2. domain
    let base_domain_size = 64;
    let folding_factor = 2;
    let mut fs = FS::new();

    println!("=== FRI Commit Phase Star ===");
    println!("[+] Polynomial degree     : {:?}", poly.degree());
    println!("[+] Folding factor        : {:?}", folding_factor);
    println!("-----------------------------");
    println!("[-] Base polynomial       : {:?}", poly.to_latex());
    println!("-----------------------------");

    // 3. Commit Phase
    let result = commit_phase(poly, base_domain_size, folding_factor, &mut fs);

    // 4. Print each layer
    for (i, layer) in result.layers.iter().enumerate() {
        println!(
            "Layer {} (Degree {} -> Domain Size {}):",
            i,
            layer.poly.degree(),
            layer.domain.len()
        );
        println!("  ${}$", layer.poly.to_latex());
        println!("  Merkle Root: {}", layer.tree.root().value());
        println!();
    }

    // 5. Print final folded polynomial
    println!("-----------------------------");
    println!("Final Poly (Degree {}):", result.final_poly.degree());
    println!("  ${}$", result.final_poly.to_latex());
    println!("=== FRI Commit Phase End  ===");

    assert_eq!(result.layers.len(), 3);
    assert_eq!(result.final_poly.degree(), 1);
}

#[test]
fn test_fri_query_phase() {
    // 1. Init & Commit Phase
    let coeffs: Vec<FE> = (1..=16).map(|i| FE::new(i)).collect();
    let poly = Poly::new(coeffs);
    let initial_domain_size = 64;
    let folding_factor = 2;
    let mut fs = FS::new();

    let commit_result = commit_phase(poly, initial_domain_size, folding_factor, &mut fs);

    // 2. Query Phase
    let proof = query_phase(&commit_result, &mut fs, folding_factor);

    // 3. Results
    println!("=== FRI Query Phase Result ===");
    println!("Initial Random Index: {}", proof.initial_domain_index);
    println!("----------------------------------");

    for (i, query) in proof.queries.iter().enumerate() {
        let domain_size = commit_result.layers[i].domain.len();
        println!("Layer {} (Domain Size: {}):", i, domain_size);

        // Coset
        let values: Vec<u64> = query.coset_values.iter().map(|fe| fe.value()).collect();
        println!("  Coset Values: {:?}", values);
        println!("  Extracted Proofs: {}", query.coset_proofs.len());
        println!();
    }

    assert_eq!(proof.queries.len(), commit_result.layers.len());

    for query in proof.queries {
        assert_eq!(query.coset_values.len(), folding_factor);
        assert_eq!(query.coset_proofs.len(), folding_factor);
    }
}

#[test]
fn test_fri_end_to_end() {
    let initial_domain_size = 64;
    let folding_factor = 4;

    // ==========================================
    // [Prover] Generate Proof
    // ==========================================
    let mut prover_fs = FS::new();

    // polynomial
    let coeffs: Vec<FE> = (1..=16).map(|i| FE::new(i)).collect();
    let poly = Poly::new(coeffs);

    // 1. Commit Phase
    let commit_result = commit_phase(poly, initial_domain_size, folding_factor, &mut prover_fs);

    // merkle_roots for Verifier
    let commit_roots: Vec<FE> = commit_result.layers.iter().map(|l| l.tree.root()).collect();

    // 2. Query Phase
    let proof = query_phase(&commit_result, &mut prover_fs, folding_factor);

    // ==========================================
    // [Verifier] Verify Proof
    // ==========================================
    let is_valid = verify_phase(
        &proof,
        &commit_roots,
        &commit_result.final_poly,
        initial_domain_size,
        folding_factor,
    );

    assert!(is_valid, "FRI End-to-End verification failed!");
}
