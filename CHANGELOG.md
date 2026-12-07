# Changelog of short-uid (SuID)
[0.2.2] - 2026-12-07

> All notable changes to this project are documented in this file.

## Added

- Added `#![no_std]` compatibility.
- Added bulk operations for validating and manipulating ID slices, addressing cases where ID uniqueness cannot be guaranteed.

### Trait SuIDExtensions
- Added `contains_id()` and `has_duplicates()` for slices of `SuID`.

### Trait MutSuIDExtensions
- Added `remove_duplicates()` for mutable slices of `SuID`.

### Trait SuIDstrValidation
- Added `validate_all()` for slices of `&str`.

## Changed

- Updated the `Display` implementation to use core-compatible formatting.
- Replaced selected `std` imports with `core` equivalents to support `#![no_std]`.
- Replaced rand dependencies relying on std

## Security

- SuID is not a cryptographic token and must not be used as a security credential.
