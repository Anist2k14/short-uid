# Changelog of short-uid (SuID)
[1.0.0] - 2026-12-08

> All notable changes to this project are documented in this file.
- Since @0.2.2, when I brought `#![no_std]` compatibility, it made some regres in generation performance. To address this issue I had to redo the generation.
- Newly the generator uses crate `rand_chacha` v0.10 with `#![no_std]` compability.
- The generator's instance needs to be initialized before generating new `SuID`
- Even tho the new generator is `#![no_std]` compatible, it doesn't make it run on embedded. There is still need for seed for embedded developement.

## Added

- Generator based on chacha12 - `rand_chacha` v0.10

### Struct SuIDGenerator
- fn `new()` - Creating new Instance of generator
- fn `new_from_seed(seed: [u8; 32])` - Creating new Instance of generator from seed
- fn `generate()` - Generates new SuID

## Changed

- `SuID::new()` - Still possible, but creates new instance of generator on each run, so generates unwanted overhead. Not recommanded.
### Example of use

```rust

use short_uid::SuID;
use short_uid::SuIDGenerator;
use short_uid::ext::*;

let mut generator = SuIDGenerator::new();
let mut generator_from_seed = SuIDGenerator::new_from_seed(/* seed: [u8; 32] */);

let id: SuID = generator.generate();
let id_from_seed: SuID = generator_from_seed.generate();

let slice_of_ids: &[SuID; 2] = &[id, id_from_seed];
assert_eq!(slice_of_ids.validate_all(), true, "All ids should be valid!");
assert_eq!(slice_of_ids.has_duplicates(), false, "There shouldn't be any duplicates.");

// Still possible, but as mentioned above, it generates new instance of generator on each run, so not recommended due to overhead.
let old_api_id:SuID = SuID::new();

```

## Security

- SuID is not a cryptographic token and must not be used as a security credential.
