#[cfg(test)]
mod test {
    use short_uid::SuID;
    use uuid::Uuid;

    use std::time::Instant;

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
}
