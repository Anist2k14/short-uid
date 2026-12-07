use super::SuID;
use super::encoding::decode;
use core::fmt;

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
            "{:02}{}{}{}-{:04}{}{}-{:05}",
            number / 1_000_000_000,
            chars[0],
            chars[1],
            chars[2],
            number / 100_000 % 10_000,
            chars[3],
            chars[4],
            number % 100_000
        )
    }
}
