use crate::field::FE;

#[derive(Debug, Clone)]
pub struct FS {
    state: FE,
}

impl FS {
    pub fn new() -> Self {
        FS { state: FE(0) }
    }

    // The terms "Absorb" and "Squeeze", which came from the `Sponge construction`,
    // are borrowed from the standard architecture for ZK-friendly cryptographic hashes
    // (e.g., Poseidon, Keccak).

    // TODO: use ACTUAL hash function later
    pub fn absorb(&mut self, value: FE) {
        self.state = (self.state * FE(123)) + value + FE(8)
    }

    pub fn absorb_slice(&mut self, values: &[FE]) {
        for &val in values {
            self.absorb(val);
        }
    }

    // TODO: use ACTUAL hash function later
    pub fn squeeze(&mut self) -> FE {
        let challenge = self.state;

        // make consecutive squeeze yeild different challenges
        self.state = (self.state * FE(7124)) + FE(24);

        challenge
    }
}
