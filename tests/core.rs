#[path = "test_data.rs"]
mod test_data;

use test_data::INVALID_TEST_IDS;

use short_uid::SuID;

const NUMBER_MAX: u64 = 99_999_999_999;

#[test]
fn generated_id_is_valid() {
    for _ in 0..10_000 {
        let id = SuID::new();
        let formatted = id.to_string();

        assert_eq!(formatted.len(), 18);
        assert!(SuID::validate(&formatted).is_some());
    }
}
#[test]
fn generated_id_roundtrip() {
    for _ in 0..10_000 {
        let id = SuID::new();
        let formatted = id.to_string();

        let validated = SuID::validate(&formatted).expect("Generated ID should be valid");

        assert_eq!(id, validated);
        assert_eq!(id.as_u64(), validated.as_u64());
        assert_eq!(id.as_bytes(), validated.as_bytes());
    }
}
#[test]
fn generated_number_is_in_valid_range() {
    for _ in 0..10_000 {
        let id = SuID::new();
        let number = id.number();

        assert!((1..=NUMBER_MAX).contains(&number));
    }
}
#[test]
fn generated_id_is_nonzero() {
    for _ in 0..10_000 {
        assert_ne!(SuID::new().as_u64(), 0);
    }
}
#[test]
fn validate_rejects_invalid() {
    for item in INVALID_TEST_IDS {
        assert!(
            SuID::validate(item).is_none(),
            "SuID::validate() accepted invalid ID: {item:?}"
        );
    }
    // OG TEST
    assert!(SuID::validate("00abc-0000de-00000").is_none());
    assert!(SuID::validate("10000-0000aa-00000").is_none());
    assert!(SuID::validate("100abc-0000de-00000").is_none());
    assert!(SuID::validate("10abc-0000de-0000").is_none());
    assert!(SuID::validate("10abc-000de-00000").is_none());
    assert!(SuID::validate("100abc-000de-00000").is_none());
}

#[test]
fn suid_and_optional_suid_are_eight_bytes() {
    assert_eq!(std::mem::size_of::<SuID>(), 8);
    assert_eq!(std::mem::size_of::<Option<SuID>>(), 8);
}

#[test]
fn validate_accepts_numeric_boundaries_and_roundtrips() {
    for (text, number) in [
        ("00aaa-0000aa-00001", 1),
        ("99zzz-9999zz-99999", NUMBER_MAX),
    ] {
        let id = SuID::validate(text).unwrap();
        assert_eq!(id.number(), number);
        assert_eq!(id.to_string(), text);
    }

    let smallest = SuID::validate("00aaa-0000aa-00001").unwrap();
    assert_eq!(smallest.as_u64(), 1 << 27);
    assert_eq!(smallest.as_bytes(), [0, 0, 0, 0, 8, 0, 0, 0]);
}

#[test]
fn seeded_generators_produce_the_same_sequence() {
    let seed = [42; 32];
    let mut first = short_uid::SuIDGenerator::new_from_seed(seed);
    let mut second = short_uid::SuIDGenerator::new_from_seed(seed);

    for _ in 0..64 {
        assert_eq!(first.generate(), second.generate());
    }
}
