# Changelog of short-uid (SuID)
[1.0.2] - 2026-12-13

> All notable changes to this project are documented in this file.

## Added

- New extension trait `MutOptSuIDExtensions` for working with `[Option<SuID>]`.
- `index_of_none()` for `[Option<SuID>]`, returning the index of the first encountered `None` value.
- `contains_id()` for `[Option<SuID>]`, checking whether a given `SuID` exists in the slice.
- `has_duplicates()` for `[Option<SuID>]`, checking whether the slice contains duplicate IDs.
- `remove_duplicates()` for `[Option<SuID>]`, removing duplicate IDs while preserving their original order and filling the remaining slice with `None`.

## Changed

- Extended the available slice extension methods to support `[Option<SuID>]` values.

### Example of use

```rust

use short_uid::SuID;
use short_uid::SuIDGenerator;
use short_uid::ext::*;

let mut generator = SuIDGenerator::new();

// For production use, either use SuIDGenerator::new() on platforms 
// supported by its default random source, or provide a seed obtained
// from a suitable entropy source (e.g. CSPRNG or hardware RNG).
// A fixed seed is suitable for reproducible examples and testing only.
let example_seed: [u8; 32] = [42_u8; 32];
let mut generator_from_seed = SuIDGenerator::new_from_seed(example_seed);

let id: SuID = generator.generate();
let id_from_seed: SuID = generator_from_seed.generate();

let slice_of_ids: &[SuID; 2] = &[id, id_from_seed];

let id_strings = [id.to_string(), id_from_seed.to_string()];
let slice_of_ids_str: &[&str] = &[&id_strings[0],&id_strings[1]];

assert_eq!(slice_of_ids_str.validate_all(), true, "All ids should be valid!");
assert_eq!(slice_of_ids.has_duplicates(), false, "There shouldn't be any duplicates.");

let mut example_of_array: [Option<SuID>; 16] = [None; 16];

if let Some(index) = example_of_array.index_of_none() {
    example_of_array[index] = Some(id);
}

// or

for &suid in slice_of_ids {
    if let Some(index) = example_of_array.index_of_none() {
        example_of_array[index] = Some(suid);
    } else {
        panic!("Your array is already filled!");
    }
}

example_of_array.remove_duplicates();
// has_duplicates() for [Option<SuID>] doesn't consider multiple None as duplicates! That's critical feature.
assert_eq!(example_of_array.has_duplicates(), false, "There shouldn't be any duplicates.");

```

## Security

- SuID is not a cryptographic token and must not be used as a security credential.
