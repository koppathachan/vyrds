use std::fmt;

use super::Seed;

const CONSTANTS: [u32; 4] = [0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574];
const BLOCK_WORDS: usize = 16;
const ZERO_NONCE: [u32; 3] = [0; 3];

/// The ChaCha20 block function of RFC 8439, section 2.3: 20 rounds, a 32-bit
/// block counter and a 96-bit nonce, giving 64 bytes of keystream.
///
/// Internal API, public so the tests can check it against reference values.
pub fn chacha20_block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let words = block_words(&le_words(key), counter, &le_words(nonce));
    let mut bytes = [0u8; 64];
    for (chunk, word) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(words) {
        *chunk = word.to_le_bytes();
    }
    bytes
}

fn le_words<const N: usize>(bytes: &[u8]) -> [u32; N] {
    let mut words = [0u32; N];
    for (word, chunk) in words.iter_mut().zip(bytes.as_chunks::<4>().0) {
        *word = u32::from_le_bytes(*chunk);
    }
    words
}

fn block_words(key: &[u32; 8], counter: u32, nonce: &[u32; 3]) -> [u32; BLOCK_WORDS] {
    let [c0, c1, c2, c3] = CONSTANTS;
    let [k0, k1, k2, k3, k4, k5, k6, k7] = *key;
    let [n0, n1, n2] = *nonce;
    let initial = [
        c0, c1, c2, c3, k0, k1, k2, k3, k4, k5, k6, k7, counter, n0, n1, n2,
    ];
    let mut state = initial;
    for _ in 0..10 {
        quarter_round(&mut state, 0, 4, 8, 12);
        quarter_round(&mut state, 1, 5, 9, 13);
        quarter_round(&mut state, 2, 6, 10, 14);
        quarter_round(&mut state, 3, 7, 11, 15);
        quarter_round(&mut state, 0, 5, 10, 15);
        quarter_round(&mut state, 1, 6, 11, 12);
        quarter_round(&mut state, 2, 7, 8, 13);
        quarter_round(&mut state, 3, 4, 9, 14);
    }
    for (word, start) in state.iter_mut().zip(initial) {
        *word = word.wrapping_add(start);
    }
    state
}

fn quarter_round(state: &mut [u32; BLOCK_WORDS], a: usize, b: usize, c: usize, d: usize) {
    state[a] = state[a].wrapping_add(state[b]);
    state[d] = (state[d] ^ state[a]).rotate_left(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_left(12);
    state[a] = state[a].wrapping_add(state[b]);
    state[d] = (state[d] ^ state[a]).rotate_left(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_left(7);
}

/// The seeded generator behind every shuffle of a game.
///
/// It reads the ChaCha20 keystream whose key is the seed, whose nonce is 12
/// zero bytes and whose block counter starts at 0, as 32-bit little-endian
/// words in order. This formula is frozen: stored games replay through it.
///
/// Two generators are equal when they have the same seed and have given the
/// same number of words.
#[derive(Clone, PartialEq, Eq)]
pub struct Generator {
    key: [u32; 8],
    next_block: u32,
    block: [u32; BLOCK_WORDS],
    used: usize,
}

impl Generator {
    pub fn new(seed: &Seed) -> Generator {
        Generator {
            key: le_words(&seed.0),
            next_block: 0,
            block: [0; BLOCK_WORDS],
            used: BLOCK_WORDS,
        }
    }

    /// The next word of the keystream.
    pub fn next_u32(&mut self) -> u32 {
        if self.used >= BLOCK_WORDS {
            self.block = block_words(&self.key, self.next_block, &ZERO_NONCE);
            self.next_block = self.next_block.wrapping_add(1);
            self.used = 0;
        }
        let word = self.block[self.used];
        self.used += 1;
        word
    }

    /// A number below `n`, every value equally likely.
    ///
    /// Words at or above the largest multiple of `n` that fits in 2^32 are
    /// thrown away and the next word is read; the result is the first kept
    /// word modulo `n`. For `n` of 0 the answer is 0 and no word is read.
    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        let span = 1u64 << 32;
        let limit = span - span % u64::from(n);
        loop {
            let word = self.next_u32();
            if u64::from(word) < limit {
                return word % n;
            }
        }
    }

    /// Fisher–Yates from the last position down to the second: position `i`
    /// is swapped with position `below(i + 1)`.
    ///
    /// Positions past `u32::MAX` are beyond what [`below`](Self::below) can
    /// name; such a slice is still shuffled, but not evenly.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let bound = u32::try_from(i).map_or(u32::MAX, |i| i.saturating_add(1));
            let j = usize::try_from(self.below(bound)).unwrap_or(0);
            items.swap(i, j);
        }
    }
}

impl fmt::Debug for Generator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Generator")
            .field("next_block", &self.next_block)
            .field("used", &self.used)
            .finish_non_exhaustive()
    }
}
