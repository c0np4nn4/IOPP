# FRI implementation

## TODO
### 1. Field
- [ ] Define `GF(p)` struct
- [ ] Implement arithmetic operators (`+`, `-`, `*`, `/`)
- [ ] Implement `pow` (modular exponentiation)
- [ ] Implement `inv` (modular inverse)
- [ ] Implement primitive root search
- [ ] Implement domain generator (2^k subgroup and coset shift)

### 2. Poly
- [ ] Define `Poly` struct (array of `Field` elements)
- [ ] Implement polynomial addition and scalar multiplication
- [ ] Implement synthetic division by `x - c`
- [ ] Implement single-point evaluation (Horner's method)
- [ ] Implement NTT (Number Theoretic Transform)
- [ ] Implement iNTT

### 3. Transcript & Crypto
- [ ] Define `Transcript` struct for Fiat-Shamir state
- [ ] Implement `absorb` (hash inputs into state)
- [ ] Implement `squeeze` (extract pseudo-random `Field` challenge)
- [ ] Implement Merkle tree builder and root computation
- [ ] Implement Merkle authentication path generator
- [ ] Implement Merkle path verifier

### 4. FRI Core
- [ ] Implement Commit Phase (polynomial folding and layer commitments)
- [ ] Implement Query Phase (pseudo-random index selection and path collection)
- [ ] Implement Verify Phase (path validation and final constant check)
