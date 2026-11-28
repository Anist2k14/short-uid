- [ ] Validate bit-field boundaries and prevent overflow
- [ ] Benchmark bitwise encoding against mixed-radix encoding
- [x] Benchmark ShortUID generation against UUID v4
    > Far behind expectation, uuid_v4 is 25x faster in generation. Need optimalization.
- [ ] Optimalization - Random NonZeroU64 generation in bits representation in one go - needs to be tested.
- [ ] Evaluate cryptographically secure random number generation (CSPRNG)
