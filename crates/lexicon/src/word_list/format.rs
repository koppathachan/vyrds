use std::cmp::Ordering;
use std::io;

use brotli::enc::BrotliEncoderParams;
use brotli::enc::StandardAlloc;
use brotli::{BrotliCompress, BrotliDecompressStream, BrotliResult, BrotliState};

use super::buckets::Buckets;
use super::{FORMAT, FormatError, HEADER_LEN, MAGIC, MAX_BODY_BYTES, MAX_WORD_LEN, MIN_WORD_LEN};

/// The Brotli settings of every file this crate writes. Changing either one
/// changes the bytes, and so the hash, of a rebuilt list.
const QUALITY: i32 = 11;
const WINDOW_BITS: i32 = 22;

const MAX_PREFIX: u8 = 14;
const DECOMPRESS_CHUNK: usize = 1 << 16;

pub(super) struct Header {
    pub(super) version: u32,
    pub(super) count: u32,
}

/// Splits a file into its header and its compressed body.
pub(super) fn read_header(file: &[u8]) -> Result<(Header, &[u8]), FormatError> {
    let start = file.get(..MAGIC.len()).unwrap_or(file);
    if !MAGIC.starts_with(start) {
        return Err(FormatError::BadMagic);
    }
    let cut_short = FormatError::TruncatedHeader {
        need: HEADER_LEN,
        have: file.len(),
    };
    let Some((_magic, rest)) = file.split_first_chunk::<8>() else {
        return Err(cut_short);
    };
    let Some((&format, rest)) = rest.split_first() else {
        return Err(cut_short);
    };
    if format != FORMAT {
        return Err(FormatError::UnsupportedFormat { found: format });
    }
    let Some((version, rest)) = rest.split_first_chunk::<4>() else {
        return Err(cut_short);
    };
    let Some((count, body)) = rest.split_first_chunk::<4>() else {
        return Err(cut_short);
    };
    let header = Header {
        version: u32::from_le_bytes(*version),
        count: u32::from_le_bytes(*count),
    };
    Ok((header, body))
}

/// Decompresses a body and reads its words, never holding more than one
/// chunk of the decompressed bytes.
pub(super) fn read_body(body: &[u8]) -> Result<Buckets, FormatError> {
    let mut state = BrotliState::new_strict(
        StandardAlloc::default(),
        StandardAlloc::default(),
        StandardAlloc::default(),
    );
    let mut chunk = vec![0u8; DECOMPRESS_CHUNK];
    let mut input_left = body.len();
    let mut input_at = 0;
    let mut total_out = 0;
    let mut decompressed = 0usize;
    let mut words = WordReader::default();
    loop {
        let mut chunk_left = chunk.len();
        let mut chunk_at = 0;
        let result = BrotliDecompressStream(
            &mut input_left,
            &mut input_at,
            body,
            &mut chunk_left,
            &mut chunk_at,
            &mut chunk,
            &mut total_out,
            &mut state,
        );
        match result {
            BrotliResult::ResultFailure => return Err(FormatError::BadCompression),
            BrotliResult::NeedsMoreInput => return Err(FormatError::TruncatedBody),
            BrotliResult::NeedsMoreOutput | BrotliResult::ResultSuccess => {}
        }
        let produced = chunk.get(..chunk_at).ok_or(FormatError::BadCompression)?;
        decompressed = decompressed.saturating_add(produced.len());
        if decompressed > MAX_BODY_BYTES {
            return Err(FormatError::BodyTooLarge {
                limit: MAX_BODY_BYTES,
            });
        }
        words.read(produced)?;
        if matches!(result, BrotliResult::ResultSuccess) {
            if input_left > 0 {
                return Err(FormatError::TrailingBytes { count: input_left });
            }
            return words.finish();
        }
    }
}

/// Reads the decompressed body: for each word a prefix count, then the
/// letters it does not share with the word before it.
#[derive(Default)]
struct WordReader {
    buckets: Buckets,
    previous: Vec<u8>,
    current: Vec<u8>,
    in_word: bool,
    words: usize,
    position: usize,
}

impl WordReader {
    fn read(&mut self, bytes: &[u8]) -> Result<(), FormatError> {
        for &byte in bytes {
            match byte {
                0..=MAX_PREFIX => {
                    self.end_word()?;
                    self.start_word(usize::from(byte))?;
                }
                b'A'..=b'Z' => self.add_letter(byte)?,
                _ => {
                    return Err(FormatError::BadByte {
                        position: self.position,
                        byte,
                    });
                }
            }
            self.position = self.position.saturating_add(1);
        }
        Ok(())
    }

    fn start_word(&mut self, prefix: usize) -> Result<(), FormatError> {
        let shared = self
            .previous
            .get(..prefix)
            .ok_or(FormatError::PrefixTooLong {
                index: self.words.saturating_add(1),
                prefix,
                previous: self.previous.len(),
            })?;
        self.current.clear();
        self.current.extend_from_slice(shared);
        self.in_word = true;
        Ok(())
    }

    fn add_letter(&mut self, letter: u8) -> Result<(), FormatError> {
        if !self.in_word {
            return Err(FormatError::NoPrefix);
        }
        if self.current.len() >= MAX_WORD_LEN {
            return Err(FormatError::WordTooLong {
                index: self.words.saturating_add(1),
            });
        }
        self.current.push(letter);
        Ok(())
    }

    fn end_word(&mut self) -> Result<(), FormatError> {
        if !self.in_word {
            return Ok(());
        }
        let index = self.words.saturating_add(1);
        if self.current.len() < MIN_WORD_LEN {
            return Err(FormatError::WordTooShort {
                index,
                letters: self.current.len(),
            });
        }
        if self.words > 0 {
            match self.current.cmp(&self.previous) {
                Ordering::Less => return Err(FormatError::OutOfOrder { index }),
                Ordering::Equal => return Err(FormatError::Repeated { index }),
                Ordering::Greater => {}
            }
        }
        self.buckets.push(&self.current);
        std::mem::swap(&mut self.previous, &mut self.current);
        self.words = index;
        self.in_word = false;
        Ok(())
    }

    fn finish(mut self) -> Result<Buckets, FormatError> {
        self.end_word()?;
        Ok(self.buckets)
    }
}

/// Appends a word to an uncompressed body. `previous` is the word written
/// before it, empty for the first; the two differ and are in order.
pub(super) fn write_word(body: &mut Vec<u8>, previous: &[u8], word: &[u8]) {
    let shared = previous
        .iter()
        .zip(word)
        .take(usize::from(MAX_PREFIX))
        .take_while(|(before, now)| before == now)
        .count();
    body.push(u8::try_from(shared).unwrap_or(MAX_PREFIX));
    body.extend(word.iter().skip(shared));
}

/// The whole file: the header, then the body compressed.
pub(super) fn write_file(version: u32, count: u32, body: &[u8]) -> Result<Vec<u8>, io::ErrorKind> {
    let mut file = Vec::with_capacity(HEADER_LEN + body.len() / 2);
    file.extend_from_slice(&MAGIC);
    file.push(FORMAT);
    file.extend_from_slice(&version.to_le_bytes());
    file.extend_from_slice(&count.to_le_bytes());
    let params = BrotliEncoderParams {
        quality: QUALITY,
        lgwin: WINDOW_BITS,
        ..BrotliEncoderParams::default()
    };
    let mut input = body;
    BrotliCompress(&mut input, &mut file, &params).map_err(|error| error.kind())?;
    Ok(file)
}
