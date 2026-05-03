use crate::{
    field::FE,
    fs::FS,
    merkle::{MerklePath, MerkleTree},
    poly::Poly,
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
