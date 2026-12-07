#[path = "test_data.rs"]
mod test_data;
use short_uid::{SuID, ext::*};
use test_data::VALID_TEST_IDS;
fn get_test_ids() -> [SuID; 60] {
    VALID_TEST_IDS.map(|id| SuID::validate(id).expect("Test ID should be valid"))
}

// SuIDstrValidation

#[test]
fn validate_all_accepts_valid_ids() {
    assert!(VALID_TEST_IDS.validate_all());
}

#[test]
fn validate_all_rejects_invalid_ids() {
    let mut ids = VALID_TEST_IDS;
    ids[0] = "invalid-id";

    assert!(!ids.validate_all());
}

// SuIDExtensions

#[test]
fn contains_id_finds_existing_id() {
    let ids = get_test_ids();
    let suid: SuID = SuID::validate("48wxy-3456za-78912").unwrap();
    assert!(ids.contains_id(suid));
}

#[test]
fn contains_id_rejects_missing_id() {
    let ids = get_test_ids();
    let missing = SuID::new();

    assert!(!ids.contains_id(missing));
}

#[test]
fn has_duplicates_detects_duplicates() {
    let ids = get_test_ids();

    assert!(ids.has_duplicates());
}

// MutSuIDExtensions

#[test]
fn remove_duplicates_returns_54_unique_ids() {
    let mut ids = get_test_ids();

    let unique = ids.as_mut_slice().remove_duplicates();

    assert_eq!(unique.len(), 54);
    assert!(!unique.has_duplicates());
}

#[test]
fn remove_duplicates_preserves_first_occurrence_order() {
    let mut ids = get_test_ids();

    let expected: [SuID; 54] = {
        let mut result = [ids[0]; 54];
        let mut count = 0;

        for id in ids.iter() {
            if !result[..count].contains(id) {
                result[count] = *id;
                count += 1;
            }
        }

        result
    };

    let unique = ids.as_mut_slice().remove_duplicates();

    assert_eq!(unique, &expected);
}

#[test]
fn remove_duplicates_is_idempotent() {
    let mut ids = get_test_ids();

    let first = ids.as_mut_slice().remove_duplicates().len();
    let second = ids.as_mut_slice().remove_duplicates().len();

    assert_eq!(first, 54);
    assert_eq!(second, 54);
}

#[test]
fn remove_duplicates_handles_empty_slice() {
    let mut ids: [SuID; 0] = [];

    let unique = ids.as_mut_slice().remove_duplicates();

    assert!(unique.is_empty());
}
