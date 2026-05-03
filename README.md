# FRI implementation

## TODO
### 1. Field
- [x] Define `GF(p)` struct
- [x] Implement arithmetic operators (`+`, `-`, `*`, `/`)
- [x] Implement `pow` (modular exponentiation)
- [x] Implement `inv` (modular inverse)
- [x] Implement primitive root search
- [x] Implement domain generator (2^k subgroup and coset shift)

### 2. Poly
- [x] Define `Poly` struct (array of `Field` elements)
- [x] Implement polynomial addition and scalar multiplication
- [x] Implement synthetic division by `x - c`
- [x] Implement single-point evaluation (Horner's method)
- [ ] Implement NTT (Number Theoretic Transform)
- [ ] Implement iNTT

### 3. Fiat-Shamir & Crypto
- [x] Define `FS` struct for Fiat-Shamir state
- [x] Implement `absorb` (hash inputs into state)
- [x] Implement `squeeze` (extract pseudo-random `Field` challenge)
- [x] Implement Merkle tree builder and root computation
- [x] Implement Merkle authentication path generator
- [x] Implement Merkle path verifier
- [ ] Use actual hash implementation (not affine transformation)

### 4. FRI Core
- [ ] Implement Commit Phase (polynomial folding and layer commitments)
- [ ] Implement Query Phase (pseudo-random index selection and path collection)
- [ ] Implement Verify Phase (path validation and final constant check)
