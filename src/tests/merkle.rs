use crate::{field::FE, merkle::MerkleTree};

#[test]
fn merkle_tree() {
    // 1. leaf values
    let leaves: Vec<FE> = (0..8).map(|i| FE(i * 10)).collect();

    // 2. Build merkle tree
    let tree = MerkleTree::new(&leaves);
    let root = tree.root();

    // cargo test -- --no-capture
    tree.render();

    // 3. Verify
    let target_idx = 5;
    let target_leaf = leaves[target_idx];
    let proof = tree.gen_proof(target_idx);

    assert_eq!(
        MerkleTree::verify_proof(root, target_leaf, target_idx, &proof, leaves.len()),
        true
    );
}
