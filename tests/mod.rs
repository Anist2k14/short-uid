#[cfg(test)]
mod test {
    use short_uid::ShortUID;
    use uuid::{Uuid, uuid};

    use std::time::Instant;

    fn measure<F: FnOnce()>(name: &str, f: F) {
        let start = Instant::now();

        f();

        println!("{name}: {:?}", start.elapsed());
    }

    #[test]
    pub fn uuid_v4_speed_test() {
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
    }
}
