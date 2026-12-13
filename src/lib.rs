#![no_std]
#![doc = include_str!("../README.md")]

mod encoding;
mod extension;
mod formatting;
mod generation;
mod generator;

/// Bulk action extensions module, works for slices and Vectors
///
/// import `SuID::ext::*`
///
/// # Functions:
/// - `has_duplicates()` for checking duplicates in given Slice &[`[SuID]`]
/// - `contains_id()` for checking if given id is in given Slice &[`[SuID]`]
/// - `remove_duplicates()` for removing all duplicates form given Slice &mut [`[SuID]`]
/// - `validate_all()` for validating all items in the given Slice &[`[&str]`]
///
pub mod ext {
    pub use crate::extension::{
        MutOptSuIDExtensions, MutSuIDExtensions, SuIDExtensions, SuIDstrValidation,
    };
}
pub use generation::SuID;
pub use generator::SuIDGenerator;
