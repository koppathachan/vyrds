#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

use std::collections::BTreeSet;

use brotli::enc::BrotliEncoderParams;
use sha2::{Digest, Sha256};
use vyrds_lexicon::word_list::{FORMAT, MAGIC};
use vyrds_lexicon::{FormatError, ReportRequest, WordList, WordReport};
use vyrds_rules::{Generator, Seed};

/// A seeded source of test data: the same number gives the same data.
pub struct Dice(Generator);

impl Dice {
    pub fn new(number: u64) -> Dice {
        let mut bytes = [0u8; 32];
        bytes[..8].copy_from_slice(&number.to_le_bytes());
        Dice(Generator::new(&Seed(bytes)))
    }

    pub fn below(&mut self, n: usize) -> usize {
        let n = u32::try_from(n).expect("a small bound");
        usize::try_from(self.0.below(n)).expect("a small number")
    }

    pub fn number(&mut self) -> u32 {
        self.0.next_u32()
    }

    /// A word of 2 to 15 letters taken from the first `alphabet` letters.
    pub fn word(&mut self, alphabet: usize) -> String {
        let letters = 2 + self.below(14);
        (0..letters)
            .map(|_| char::from(b'A' + u8::try_from(self.below(alphabet)).expect("a letter")))
            .collect()
    }

    /// Up to `most` words in no order, some of them more than once. A small
    /// alphabet makes many of them share their first letters.
    pub fn words(&mut self, most: usize) -> Vec<String> {
        let alphabet = 1 + self.below(26);
        let count = self.below(most + 1);
        let mut words: Vec<String> = (0..count).map(|_| self.word(alphabet)).collect();
        for _ in 0..count / 8 {
            let again = words[self.below(count)].clone();
            words.push(again);
        }
        words
    }

    /// `count` letters, drawn six at a time.
    pub fn letters(&mut self, count: usize) -> String {
        let mut letters = String::with_capacity(count + 6);
        while letters.len() < count {
            let mut number = self.number();
            for _ in 0..6 {
                letters.push(char::from(
                    b'A' + u8::try_from(number % 26).expect("a letter"),
                ));
                number /= 26;
            }
        }
        letters.truncate(count);
        letters
    }

    pub fn hash(&mut self) -> [u8; 32] {
        let mut hash = [0u8; 32];
        for chunk in hash.chunks_mut(4) {
            chunk.copy_from_slice(&self.number().to_le_bytes());
        }
        hash
    }
}

/// The words as a list holds them: sorted, each once.
pub fn sorted(words: &[String]) -> Vec<String> {
    let set: BTreeSet<&String> = words.iter().collect();
    set.into_iter().cloned().collect()
}

pub fn list(version: u32, words: &[&str]) -> WordList {
    WordList::from_words(version, words).expect("the words make a list")
}

pub fn words_of(list: &WordList) -> Vec<String> {
    list.words().map(str::to_owned).collect()
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// The 17 bytes before the body of a compiled list.
pub fn header(format: u8, version: u32, count: u32) -> Vec<u8> {
    let mut header = MAGIC.to_vec();
    header.push(format);
    header.extend_from_slice(&version.to_le_bytes());
    header.extend_from_slice(&count.to_le_bytes());
    header
}

/// A Brotli stream of these bytes, made with settings other than the ones
/// the lexicon crate writes with.
pub fn compressed(body: &[u8]) -> Vec<u8> {
    let params = BrotliEncoderParams {
        quality: 2,
        lgwin: 20,
        ..BrotliEncoderParams::default()
    };
    let mut stream = Vec::new();
    brotli::BrotliCompress(&mut &*body, &mut stream, &params).expect("the body compresses");
    stream
}

pub fn decompressed(stream: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    brotli::BrotliDecompress(&mut &*stream, &mut body).expect("the body decompresses");
    body
}

/// A whole file of format 1 around a body that is given uncompressed, so a
/// test can write a body the lexicon crate never would.
pub fn file_from_body(version: u32, count: u32, body: &[u8]) -> Vec<u8> {
    let mut file = header(FORMAT, version, count);
    file.extend(compressed(body));
    file
}

/// An uncompressed body: each word as a prefix count and its other letters.
/// `words` are written as they come, in order or not.
pub fn body_of(words: &[&str]) -> Vec<u8> {
    let mut body = Vec::new();
    let mut previous = "";
    for word in words {
        let shared = previous
            .bytes()
            .zip(word.bytes())
            .take_while(|(before, now)| before == now)
            .count()
            .min(14);
        body.push(u8::try_from(shared).expect("a prefix count"));
        body.extend_from_slice(&word.as_bytes()[shared..]);
        previous = word;
    }
    body
}

/// An uncompressed body of `count` words of 15 letters, in order, each
/// written whole after a prefix count of 0: 16 bytes for each word.
pub fn long_body(count: u32) -> Vec<u8> {
    let mut body = Vec::new();
    for number in 0..count {
        body.push(0);
        let mut letters = [b'A'; 15];
        let mut rest = number;
        for letter in letters.iter_mut().rev() {
            *letter = b'A' + u8::try_from(rest % 26).expect("a letter");
            rest /= 26;
        }
        body.extend_from_slice(&letters);
    }
    body
}

/// Why a file is refused.
pub fn refusal(file: &[u8]) -> FormatError {
    WordList::from_bytes(file).expect_err("the file is refused")
}

/// Why a file of version 1 around this uncompressed body is refused.
pub fn body_refusal(count: u32, body: &[u8]) -> FormatError {
    refusal(&file_from_body(1, count, body))
}

pub fn report(request: ReportRequest, word: &str, list_version: u32) -> WordReport {
    WordReport::new(request, word, list_version).expect("the report is made")
}
