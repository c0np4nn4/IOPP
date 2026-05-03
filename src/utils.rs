use crate::merkle::MerkleTree;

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

impl MerkleTree {
    pub fn render(&self) {
        println!(
            "Merkle Tree (Leaf Count: {}), (L: leaf, N: node)",
            self.leaf_count
        );
        self.print_node(0, 0, String::new(), false, true);
    }

    fn print_node(&self, index: usize, depth: usize, prefix: String, is_left: bool, is_root: bool) {
        if index >= self.nodes.len() {
            return;
        }

        let max_depth = 5;
        if depth >= max_depth {
            if 2 * index + 1 < self.nodes.len() {
                println!("{}   ...", prefix);
            }
            return;
        }

        let left_child = 2 * index + 1;
        let right_child = 2 * index + 2;

        if right_child < self.nodes.len() {
            let new_prefix = format!(
                "{}{}",
                prefix,
                if is_root {
                    "    "
                } else if is_left {
                    "│   "
                } else {
                    "    "
                }
            );
            self.print_node(right_child, depth + 1, new_prefix, false, false);
        }

        let marker = if is_root {
            "-─"
        } else if is_left {
            "\\--"
        } else {
            "/--"
        };

        let is_leaf = left_child >= self.nodes.len();
        let node_type = if is_leaf { "L" } else { "N" };

        println!(
            "{}{}[{}] {}",
            prefix,
            marker,
            self.nodes[index].value(),
            node_type
        );

        if left_child < self.nodes.len() {
            let new_prefix = format!(
                "{}{}",
                prefix,
                if is_root {
                    "    "
                } else if is_left {
                    "    "
                } else {
                    "│   "
                }
            );
            self.print_node(left_child, depth + 1, new_prefix, true, false);
        }
    }
}
