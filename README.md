# short-uid

**Compact, memory-efficient 64-bit identifiers for Rust, with `#![no_std]` compatibility**

[![License](https://img.shields.io/crates/l/short-uid.svg)](https://crates.io/crates/short-uid#license)
[![Documentation](https://docs.rs/short-uid/badge.svg)](https://docs.rs/short-uid)
[![Crates.io](https://img.shields.io/crates/v/short-uid.svg)](https://crates.io/crates/short-uid)
[![`#![no_std]`](https://img.shields.io/badge/no__std-supported-brightgreen)](https://docs.rs/short-uid)
[![Preprod test](https://github.com/Anist2k14/short-uid/actions/workflows/tests.yml/badge.svg)](https://github.com/Anist2k14/short-uid/actions/workflows/tests.yml)

- `short-uid` was designed to minimize memory overhead when working with large numbers of identifiers, or performance critical systems.
- It provides compact, human-readable identifiers stored in a single NonZeroU64, without heap allocations or additional memory overhead for optional values.
- As those priorities are also very critical in embedded, this crate has **`#![no_std]` compatibility**

## Key-features

- **8 bytes per identifier** – compact `u64` representation.
- **Zero-cost `Option`** – `Option<SuID>` occupies exactly 8 bytes thanks to Rust's niche optimization.
- **1.188 quintillion possible identifiers** – a large identifier space for devices, users, entities, and other resources.
- **Human-readable format** – identifiers can be represented as a fixed-length string.
- **No per-identifier heap allocation** – identifiers are stored directly as integers.
- **`Copy`, `Clone`, `Hash`, `Eq`** – convenient integration with Rust collections and data structures.
- **Lightweight** – designed for memory-constrained and performance-sensitive applications.

## Example

```rust
use short_uid::SuID;
use short_uid::SuIDGenerator;
use short_uid::ext::*;

fn main() {
    let mut generator = SuIDGenerator::new();
    let id: SuID = generator.generate();

    // For production use, either use SuIDGenerator::new() on platforms 
    // supported by its default random source, or provide a seed obtained
    // from a suitable entropy source (e.g. CSPRNG or hardware RNG).
    // A fixed seed is suitable for reproducible examples and testing only.
    let seed: [u8; 32] = [42u8; 32];
    let mut generator_from_seed = SuIDGenerator::new_from_seed(seed);
    let id_from_seed: SuID = generator_from_seed.generate();
    
    let slice_of_ids: &[SuID; 2] = &[id, id_from_seed];
    
    let id_strings = [id.to_string(), id_from_seed.to_string()];
    let slice_of_ids_str: &[&str] = &[&id_strings[0],&id_strings[1]];
    
    assert_eq!(slice_of_ids_str.validate_all(), true, "All ids should be valid!");
    assert_eq!(slice_of_ids.has_duplicates(), false, "There shouldn't be any duplicates.");
    assert!(slice_of_ids.contains_id(id_from_seed));
    assert!(slice_of_ids.contains_id(id));
    
    assert_eq!(std::mem::size_of::<Option<SuID>>(), 8);
    
    // Human-readable representation
    println!("ID: {id}");
    // Binary representation
    let bytes: [u8; 8] = id.as_bytes();
    // Optional identifiers
    let optional: Option<SuID> = Some(id);

    
    // Still possible, but as mentioned above, it generates new instance of generator on each run, so not recommended due to overhead.
    let old_api_id:SuID = SuID::new();

    let mut example_of_array: [Option<SuID>; 16] = [None; 16];  

    for &suid in slice_of_ids {
        if let Some(index) = example_of_array.index_of_none() {
            example_of_array[index] = Some(suid);
        } else {
            panic!("Your array is already filled!");
        }
    }
    
    if let Some(index) = example_of_array.index_of_none() {
        example_of_array[index] = Some(old_api_id);
    } else {
        panic!("Your array is already filled!");
    }

    example_of_array.remove_duplicates();
    // has_duplicates() for [Option<SuID>] doesn't consider multiple None as duplicates! That's critical feature.
    assert_eq!(example_of_array.has_duplicates(), false, "There shouldn't be any duplicates.");
    
    
}
```

### Sort and deduplicate in place

Use `sort_and_dedup()` when you don't need to preserve the original order. It
sorts by the packed `SuID` value and returns the sorted, unique prefix without
allocating. For a plain slice, only that prefix is the result. For an optional
slice, the prefix contains only `Some` values and the remaining slots become
`None`. Use `remove_duplicates()` to preserve first-occurrence order.

```rust
use short_uid::{SuID, ext::*};

let a = SuID::validate("00aaa-0000aa-00001").unwrap();
let b = SuID::validate("00aaa-0000aa-00002").unwrap();

let mut ids = [b, a, b];
assert_eq!(ids.sort_and_dedup(), &[a, b]);

let mut slots = [Some(b), None, Some(a), Some(b)];
assert_eq!(slots.sort_and_dedup(), &[Some(a), Some(b)]);
assert_eq!(slots, [Some(a), Some(b), None, None]);
```

## Identifier Format

```text
NNlll-NNNNll-NNNNN
```

Where:
- `N` represents a decimal digit (`0-9`).
- `l` represents a lowercase ASCII letter (`a-z`).
- `-` is a visual separator.

Each identifier contains:
- 11 decimal digits
- 5 lowercase letters

The format provides:

```text
10^11 × 26^5
= 1,188,137,600,000,000,000
```

possible combinations, minus the single reserved zero representation used by `NonZeroU64`.

## Memory Footprint

| Type | Memory |
|---|---:|
| `SuID` | 8 bytes |
| `Option<SuID>` | 8 bytes |
| `Uuid` | 16 bytes |
| `Option<Uuid>` | Typically 17 bytes |

The compact representation can significantly reduce memory consumption in applications managing millions of entities.


## Performance Philosophy

`short-uid` prioritizes:

- Minimal memory footprint.
- Predictable data representation.
- Low allocation overhead.
- Efficient storage and comparison.
- Human-readable serialization when needed.

It is intended for systems where identifier overhead matters, especially when identifiers are stored in large collections or embedded in frequently accessed data structures.

## Security Considerations

`SuID` is designed for compact identification, not cryptographic security.

- It's not recomended as an authentication token, access credential, session secret, or cryptographic key.
- Generated identifiers are not guaranteed to be unpredictable or globally unique.
- Random generation alone does not provide a security guarantee.
- Applications requiring strict uniqueness must implement collision detection.
- Applications requiring cryptographic security should use dedicated cryptographically secure tokens or identifiers designed for that purpose.

`SuID` should be treated as an identifier, not as a security mechanism.

## Collision Considerations

Identifiers are generated using random values. A large identifier space reduces collision probability, but does not guarantee global uniqueness.

Applications requiring strict uniqueness should validate identifiers when registering or storing them.

## License

Licensed under the Apache License, Version 2.0.

See [LICENSE](LICENSE) for details.


## Disclaimer
This README was generated with the assistance of AI.
The source code and project design are maintained by the author.
