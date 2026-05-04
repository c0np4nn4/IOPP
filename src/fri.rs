use crate::{
    field::FE,
    fs::FS,
    merkle::{MerklePath, MerkleTree},
    poly::{Poly, lagrange_evaluate},
};

pub struct FriLayer {
    pub tree: MerkleTree,
    pub domain: Vec<FE>,
    pub poly: Poly,
}

pub struct FriCommitResult {
    pub layers: Vec<FriLayer>,
    pub final_poly: Poly,
}

/// FRI Commit Phase with arbitrary folding factor `n`
pub fn commit_phase(
    mut poly: Poly,
    mut domain_size: usize,
    folding_factor: usize,
    fs: &mut FS,
) -> FriCommitResult {
    let mut layers = Vec::new();

    // folding
    while poly.degree() >= folding_factor {
        let domain = FE::generate_eval_domain(domain_size);
        let evals = poly.evaluate_on_domain(&domain);

        let tree = MerkleTree::new(&evals);

        // [IOP: P--->V] Sending oracle (i.e., merkle root).
        fs.absorb(tree.root());

        // [IOP: V--->P] Sending challenge.
        let alpha = fs.squeeze();

        layers.push(FriLayer {
            tree,
            domain,
            poly: poly.clone(),
        });

        poly = poly.fold(alpha, folding_factor);
        domain_size /= folding_factor;
    }

    FriCommitResult {
        layers,
        final_poly: poly,
    }
}

/// Structure for containing Query result in each layer
#[derive(Debug, Clone)]
pub struct FriLayerQuery {
    /// n evaluation values in a Coset
    pub coset_values: Vec<FE>,

    /// Merkle Proof for each index in a Coset
    pub coset_proofs: Vec<MerklePath>,
}

/// FRI Query Proof that Prover sends to Verifier at the final round
#[derive(Debug, Clone)]
pub struct FriQueryProof {
    /// Index at the base layer where starting the query
    pub initial_domain_index: usize,

    /// Query indices in each layer
    pub queries: Vec<FriLayerQuery>,
}

/// FRI Query Phase
pub fn query_phase(
    commit_result: &FriCommitResult,
    fs: &mut FS,
    folding_factor: usize,
) -> FriQueryProof {
    let initial_domain_size = commit_result.layers[0].domain.len();

    // 1. Get random index
    let random_challenge = fs.squeeze();
    let initial_domain_index = (random_challenge.value() as usize) % initial_domain_size;

    let mut curr_idx = initial_domain_index;
    let mut queries = Vec::new();

    // 2. Collecting Coset data
    for layer in &commit_result.layers {
        let domain_size = layer.domain.len();
        let next_domain_size = domain_size / folding_factor;

        let base_idx = curr_idx % next_domain_size;

        let mut coset_values = Vec::new();
        let mut coset_proofs = Vec::new();

        // 3. Open every merkle proofs on coset index
        for j in 0..folding_factor {
            //      i     +     D/n
            // (base_idx) +
            let target_idx = base_idx + j * next_domain_size;

            let val = layer.poly.evaluate(layer.domain[target_idx]);

            let proof = layer.tree.gen_proof(target_idx);

            coset_values.push(val);
            coset_proofs.push(proof);
        }

        queries.push(FriLayerQuery {
            coset_values,
            coset_proofs,
        });

        // 4. Index for next layer
        curr_idx = base_idx;
    }

    FriQueryProof {
        initial_domain_index,
        queries,
    }
}

pub fn verify_phase(
    proof: &FriQueryProof,
    commit_roots: &[FE],
    final_poly: &Poly,
    initial_domain_size: usize,
    folding_factor: usize,
) -> bool {
    // FS
    let mut fs = FS::new();
    let mut alphas = Vec::new();

    // Re-generate `challenge` alphas from roots of each layer
    for &root in commit_roots {
        fs.absorb(root);
        alphas.push(fs.squeeze());
    }

    let random_challenge = fs.squeeze();
    let expected_initial_index = (random_challenge.value() as usize) % initial_domain_size;

    if proof.initial_domain_index != expected_initial_index {
        println!("Verification Failed: Initial index was manipulated.");
        return false;
    }

    let mut current_idx = proof.initial_domain_index;
    let mut current_domain_size = initial_domain_size;
    let mut expected_v_next: Option<FE> = None;

    for (i, query) in proof.queries.iter().enumerate() {
        let next_domain_size = current_domain_size / folding_factor;
        let base_idx = current_idx % next_domain_size;
        let domain = FE::generate_eval_domain(current_domain_size);

        let mut xs = Vec::new();
        let mut ys = Vec::new();

        for j in 0..folding_factor {
            let target_idx = base_idx + j * next_domain_size;
            let val = query.coset_values[j];
            let merkle_proof = &query.coset_proofs[j];

            if !MerkleTree::verify_proof(
                commit_roots[i],
                val,
                target_idx,
                merkle_proof,
                current_domain_size,
            ) {
                println!("Verification Failed: Merkle proof invalid at layer {}.", i);
                return false;
            }

            if target_idx == current_idx {
                if let Some(expected) = expected_v_next {
                    if val.value() != expected.value() {
                        println!(
                            "Verification Failed: Algebraic consistency broken at layer {}.",
                            i
                        );
                        return false;
                    }
                }
            }

            xs.push(domain[target_idx]);
            ys.push(val);
        }

        expected_v_next = Some(lagrange_evaluate(&xs, &ys, alphas[i]));

        current_idx = base_idx;
        current_domain_size = next_domain_size;
    }

    if let Some(expected) = expected_v_next {
        let next_domain = FE::generate_eval_domain(current_domain_size);

        let final_eval = final_poly.evaluate(next_domain[current_idx]);

        if final_eval.value() != expected.value() {
            println!("Verification Failed: Final polynomial evaluation mismatch.");
            return false;
        }
    }

    println!("Verification Successful! The proof is mathematically sound.");
    true
}
