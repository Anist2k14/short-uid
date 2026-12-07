- [ ] Validate bit-field boundaries and prevent overflow
- [x] Benchmark bitwise encoding against mixed-radix encoding
- [x] Benchmark SuID generation against UUID v4 
    > UUID v4                 time:   [41.744 ns 41.878 ns 42.027 ns]
    > SuID v2                 time:   [10.639 ns 10.730 ns 10.852 ns]
- [x] Optimalization - Random NonZeroU64 generation in bits representation in one go - needs to be tested.
- [ ] Evaluate cryptographically secure random number generation (CSPRNG)
    > ChaCha12 (base of rand) should be CSPRNG
- [x] New - `#![no_std]` compability
- [ ] N-API integration
- [ ] Sorting feature on Arrays
- [x] Validating duplicates on Arrays
