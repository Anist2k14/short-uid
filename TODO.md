- [ ] Validate bit-field boundaries and prevent overflow
- [ ] Benchmark bitwise encoding against mixed-radix encoding
- [x] Benchmark ShortUID generation against UUID v4 
    > UUID v4                 time:   [98.303 ns 106.28 ns 114.28 ns]
    > ShortUID                time:   [87.054 ns 93.155 ns 99.133 ns]
- [ ] Optimalization - Random NonZeroU64 generation in bits representation in one go - needs to be tested.
- [ ] Evaluate cryptographically secure random number generation (CSPRNG)
    > ChaCha12 (base of rand) should be CSPRNG
- [x] New - `#![no_std]` compability
