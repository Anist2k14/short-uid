#[cfg(test)]
mod test {
    use short_uid::ShortUID;
    use uuid::Uuid;

    use std::{array, time::Instant};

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
                let _suid = ShortUID::new();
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
                array.push(ShortUID::new());
            }
        });
    }
}
