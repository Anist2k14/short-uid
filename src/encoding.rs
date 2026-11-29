/// 26 ASCII lowercase letters, 5 possitions > 26^5 = 11_881_376
const LETTERS_SPACE: u64 = 11_881_376;

const NUMBER_BITS: u32 = 37;
const LETTERS_BITS: u32 = 24;

pub(super) fn encode(number: u64, letters: u64) -> u64 {
    number << (u64::BITS - NUMBER_BITS) | (letters << (u64::BITS - NUMBER_BITS - LETTERS_BITS))
    // << 27 possitions | << 3 possitions
}

pub(super) fn decode(value: u64) -> (u64, u64) {
    let letters = value >> (u64::BITS - NUMBER_BITS - LETTERS_BITS) & ((1_u64 << LETTERS_BITS) - 1);
    let number = value >> (u64::BITS - NUMBER_BITS);

    (number, letters)
}
