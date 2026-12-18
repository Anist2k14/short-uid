# Changelog of short-uid (SuID)
[1.0.3] - 2026-12-18

> All notable changes to this project are documented in this file.

## Added

- `sort_and_dedup()` for `[SuID]` and `[Option<SuID>]`. It sorts and compacts the slice in place without heap allocation, returning the sorted, unique prefix in worst-case `O(n log n)` time. For optional slices, it skips `None` and fills the remaining slots with `None`.
- `PartialOrd` and `Ord` for `SuID`, comparing packed numeric values rather than formatted strings.

## Changed

- **Breaking for custom trait implementations:** `MutSuIDExtensions` and `MutOptSuIDExtensions` now require `sort_and_dedup()`. Existing slice callers can continue to use `remove_duplicates()` to preserve first-occurrence order.

### Example of use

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

## Security

- SuID is not a cryptographic token and must not be used as a security credential.
