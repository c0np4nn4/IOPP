use crate::field::FE;

pub type MerklePath = Vec<FE>;

// TODO: use ACTUAL hash function later
pub fn hash_two(left: FE, right: FE) -> FE {
    const LEFT_ELEM: u64 = 31u64;
    const RIGHT_ELEM: u64 = 17u64;
    const MASK_ELEM: u64 = 101u64;

    (left * FE(LEFT_ELEM)) + (right * FE(RIGHT_ELEM)) + FE(MASK_ELEM)
}

#[derive(Debug, Clone)]
pub struct MerkleTree {
    // every nodes
    // (nodes[2^{depth} - 1] is the first elements of depth-layer)
    // i.e.,
    //              0
    //         /         \
    //        1           2
    //      /  \         / \
    //     3   4        5   6
    //   / |   | \    / |   | \
    //  7  8   9 10  11 12 13 14
    pub(crate) nodes: Vec<FE>,

    // # of leafs
    pub(crate) leaf_count: usize,
}

impl MerkleTree {
    pub fn new(leaves: &[FE]) -> Self {
        assert!(
            leaves.len().is_power_of_two(),
            "Leaf count must be a power of 2"
        );

        let leaf_count = leaves.len();

        // nodes[0] == root
        let mut nodes = vec![FE::new(0); 2 * leaf_count - 1];

        // (1)
        // fill out the "Leaf" nodes
        // leaves occupy nodes[leaf_count - 1 .. 2*leaf_count - 1]
        for i in 0..leaf_count {
            nodes[leaf_count - 1 + i] = leaves[i];
        }

        // (2)
        // fill out the rest of the nodes
        for i in (0..leaf_count - 1).rev() {
            let left_child = 2 * i + 1;
            let right_child = 2 * i + 2;

            nodes[i] = hash_two(nodes[left_child], nodes[right_child]);
        }

        MerkleTree { nodes, leaf_count }
    }

    pub fn root(&self) -> FE {
        self.nodes[0]
    }

    // opening proof
    pub fn gen_proof(&self, leaf_index: usize) -> MerklePath {
        assert!(leaf_index < self.leaf_count);

        let mut proof = MerklePath::new();

        // leaf index
        let mut curr_idx = leaf_index + self.leaf_count - 1;

        while curr_idx > 0 {
            // if curr_idx is odd,  then take `right_sibling (+1)`
            // if curr_idx is even, then take `left_sibling(-1)`
            let sibling_idx = if curr_idx % 2 != 0 {
                curr_idx + 1
            } else {
                curr_idx - 1
            };

            proof.push(self.nodes[sibling_idx]);

            // move `curr_idx` to parent node idx (i.e., "climb-up")
            curr_idx = (curr_idx - 1) / 2;
        }

        proof
    }

    // verify proof (climb-up)
    pub fn verify_proof(
        root: FE,
        leaf: FE,
        leaf_idx: usize,
        proof: &[FE],
        leaf_count: usize,
    ) -> bool {
        let mut curr_hash = leaf;
        let mut curr_idx = leaf_idx + leaf_count - 1;

        for sibling in proof {
            if curr_idx % 2 != 0 {
                //          [node]
                //          /    \
                //      [me]     [sibling]
                curr_hash = hash_two(curr_hash, *sibling);
            } else {
                //          [node]
                //          /    \
                //   [sibling]   [me]
                curr_hash = hash_two(*sibling, curr_hash);
            }
            // move `curr_idx` to parent node idx
            curr_idx = (curr_idx - 1) / 2;
        }
        curr_hash == root
    }
}
