use super::SuID;
use super::encoding::decode;
use std::fmt;

impl fmt::Display for SuID {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (number, mut letters) = decode(self.as_u64());

        let mut chars = ['a'; 5];

        for i in (0..5).rev() {
            chars[i] = (b'a' + (letters % 26) as u8) as char;
            letters /= 26;
        }

        write!(
            f,
            "{:02}{}-{:04}{}-{:05}",
            number / 1_000_000_000,
            String::from_iter(&chars[0..3]),
            number / 100_000 % 10_000,
            String::from_iter(&chars[3..5]),
            number % 100_000
        )
    }
}
