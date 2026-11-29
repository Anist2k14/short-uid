#[cfg(test)]
mod test {
    use short_uid::SuID;
    use std::time::Instant;
    use uuid::Uuid;

    const NUMBER_MAX: u64 = 99_999_999_999;

    fn measure<F: FnOnce()>(name: &str, f: F) {
        let start = Instant::now();

        f();

        println!("{name}: {:?}", start.elapsed());
    }

    #[test]
    pub fn speed_test_comparsion() {
        measure("UUID v4 (1M)", || {
            for _ in 0..1_000_000 {
                let _uuidv4 = Uuid::new_v4();
            }
        });

        measure("ShortUID (1M)", || {
            for _ in 0..1_000_000 {
                let _suid = SuID::new_v1();
            }
        });
        measure("SUID v2 (1M)", || {
            for _ in 0..1_000_000 {
                let _suid = SuID::new();
            }
        });

        measure("UUID v4 into Vec (1M)", || {
            let mut array = vec![];
            for _ in 0..1_000_000 {
                array.push(Uuid::new_v4());
            }
        });

        measure("ShortUID into Vec (1M)", || {
            let mut array = vec![];
            for _ in 0..1_000_000 {
                array.push(SuID::new_v1());
            }
            for &id in &array[0..10] {
                println!("{id}");
            }
        });
        measure("SUID v2 into Vec (1M)", || {
            let mut array = vec![];
            for _ in 0..1_000_000 {
                array.push(SuID::new());
            }
            for &id in &array[0..10] {
                println!("{id}");
            }
        });
    }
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
        assert!(SuID::validate("00abc-0000de-00000").is_none());
        assert!(SuID::validate("10000-0000aa-00000").is_none());
        assert!(SuID::validate("100abc-0000de-00000").is_none());
        assert!(SuID::validate("10abc-0000de-0000").is_none());
        assert!(SuID::validate("10abc-000de-00000").is_none());
        assert!(SuID::validate("100abc-000de-00000").is_none());
    }
}
