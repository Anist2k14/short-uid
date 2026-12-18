use super::encoding::{decode, encode};
use core::num::NonZeroU64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SuID(NonZeroU64);

impl SuID {
    const NUMBER_MAX: u64 = 99_999_999_999;

    const LETTERS_COUNT: usize = 5;
    const LETTERS_BASE: u64 = 26;
    const LETTERS_COMBINATIONS: u64 = Self::LETTERS_BASE.pow(Self::LETTERS_COUNT as u32);
    const RANDOM_RANGE: u64 = Self::NUMBER_MAX * Self::LETTERS_COMBINATIONS;

    /// Generates new SuID (Short unique ID)
    ///
    /// - Generate random unique 16-char 64b ID with ~1,188,137,600,000,000,000 diferent possibilities
    ///
    /// # Returns [`SuID`] in format NNlll-NNNNll-NNNNN
    /// - N - number
    /// - l - lowercase letter
    #[cfg(feature = "sys_rng")]
    pub fn new() -> Self {
        super::generator::SuIDGenerator::new().generate()
    }

    /// Creates a SuID from a random source.
    ///
    /// Rejection sampling guarantees a uniform distribution.
    pub(crate) fn from_random<F>(mut random: F) -> Self
    where
        F: FnMut() -> u64,
    {
        let threshold = Self::RANDOM_RANGE.wrapping_neg() % Self::RANDOM_RANGE;

        let value = loop {
            let value = random();

            if value >= threshold {
                break value % Self::RANDOM_RANGE;
            }
        };

        let value = value + Self::LETTERS_COMBINATIONS;

        let letters = value % Self::LETTERS_COMBINATIONS;
        let number = value / Self::LETTERS_COMBINATIONS;

        Self(NonZeroU64::new(encode(number, letters)).unwrap())
    }

    pub fn validate(value: &str) -> Option<Self> {
        let b = value.as_bytes();

        if b.len() != 18
            || b[5] != b'-'
            || b[12] != b'-'
            || !b[0..2].iter().all(u8::is_ascii_digit)
            || !b[2..5].iter().all(u8::is_ascii_lowercase)
            || !b[6..10].iter().all(u8::is_ascii_digit)
            || !b[10..12].iter().all(u8::is_ascii_lowercase)
            || !b[13..18].iter().all(u8::is_ascii_digit)
        {
            return None;
        }

        let number = [
            b[0], b[1], b[6], b[7], b[8], b[9], b[13], b[14], b[15], b[16], b[17],
        ]
        .iter()
        .fold(0_u64, |n, &d| n * 10 + (d - b'0') as u64);

        let letters = [b[2], b[3], b[4], b[10], b[11]]
            .iter()
            .fold(0_u64, |n, &c| n * 26 + (c - b'a') as u64);

        if number == 0 || number > Self::NUMBER_MAX {
            return None;
        }

        Some(Self(NonZeroU64::new(encode(number, letters)).unwrap()))
    }

    pub fn as_u64(&self) -> u64 {
        self.0.get()
    }

    pub fn as_bytes(&self) -> [u8; 8] {
        self.0.get().to_be_bytes()
    }

    pub fn number(&self) -> u64 {
        decode(self.0.get()).0
    }
}

#[cfg(feature = "sys_rng")]
impl Default for SuID {
    fn default() -> Self {
        Self::new()
    }
}
