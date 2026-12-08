use rand_chacha::{
    ChaCha12Rng,
    rand_core::{Rng, SeedableRng},
};

use crate::SuID;

pub struct SuIDGenerator {
    rng: ChaCha12Rng,
}

impl SuIDGenerator {
    /// Creates a generator seeded from the operating system.
    #[cfg(feature = "sys_rng")]
    pub fn new() -> Self {
        let mut sys_rng = getrandom::SysRng;

        Self {
            rng: ChaCha12Rng::try_from_rng(&mut sys_rng).expect("Failed to initialize system RNG"),
        }
    }

    /// Creates a generator from a 32-byte seed.
    pub fn new_from_seed(seed: [u8; 32]) -> Self {
        Self {
            rng: ChaCha12Rng::from_seed(seed),
        }
    }

    /// Generates a new SuID.
    pub fn generate(&mut self) -> SuID {
        SuID::from_random(|| self.rng.next_u64())
    }
}

#[cfg(feature = "sys_rng")]
impl Default for SuIDGenerator {
    fn default() -> Self {
        Self::new()
    }
}
