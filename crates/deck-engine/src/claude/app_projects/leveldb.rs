//! The two kinds of file of a LevelDB folder: the log of the last writes and
//! the sorted tables. Both are read whole, entry by entry. Checksums are not
//! checked: what is decoded from the bytes is checked instead.

use super::cursor::{little_endian, Bad, Cursor};
use super::snappy;

/// The largest block of a table once unpacked.
const BLOCK_LIMIT: usize = 32 << 20;
const LOG_BLOCK: usize = 32 * 1024;
const LOG_HEADER: usize = 7;
const FOOTER: usize = 48;
const MAGIC: u64 = 0xdb47_7524_8b80_fb57;

/// One write. The entry of a key with the highest `seq` counts.
pub(super) struct Entry<'a> {
    pub(super) seq: u64,
    pub(super) key: &'a [u8],
    /// `None`: the key was deleted.
    pub(super) value: Option<&'a [u8]>,
}

/// A `*.log` file. A last record that is still being written is left out.
pub(super) fn log(data: &[u8], each: &mut dyn FnMut(Entry<'_>)) -> Result<(), Bad> {
    let mut at = 0;
    let mut record: Option<Vec<u8>> = None;
    let mut result = Ok(());
    while data.len() - at >= LOG_HEADER {
        let left = LOG_BLOCK - at % LOG_BLOCK;
        if left < LOG_HEADER {
            at = data.len().min(at + left);
            continue;
        }
        let length = usize::from(u16::from_le_bytes([data[at + 4], data[at + 5]]));
        let kind = data[at + 6];
        if kind == 0 {
            at = data.len().min(at + left);
            continue;
        }
        if kind > 4 || LOG_HEADER + length > left {
            return Err(Bad);
        }
        let Some(part) = data.get(at + LOG_HEADER..at + LOG_HEADER + length) else {
            break;
        };
        at += LOG_HEADER + length;
        match kind {
            1 => {
                record = None;
                result = result.and(batch(part, each));
            }
            2 => record = Some(part.to_vec()),
            3 => {
                if let Some(record) = &mut record {
                    record.extend_from_slice(part);
                }
            }
            _ => {
                if let Some(mut whole) = record.take() {
                    whole.extend_from_slice(part);
                    result = result.and(batch(&whole, each));
                }
            }
        }
    }
    result
}

fn batch(record: &[u8], each: &mut dyn FnMut(Entry<'_>)) -> Result<(), Bad> {
    let mut input = Cursor::new(record);
    let first = little_endian(input.take(8)?)?;
    let count = little_endian(input.take(4)?)?;
    for index in 0..count {
        let kind = input.byte()?;
        let length = input.length()?;
        let key = input.take(length)?;
        let value = match kind {
            0 => None,
            1 => {
                let length = input.length()?;
                Some(input.take(length)?)
            }
            _ => return Err(Bad),
        };
        let seq = first.checked_add(index).ok_or(Bad)?;
        each(Entry { seq, key, value });
    }
    Ok(())
}

/// A `*.ldb` file.
pub(super) fn table(data: &[u8], each: &mut dyn FnMut(Entry<'_>)) -> Result<(), Bad> {
    let footer = data
        .len()
        .checked_sub(FOOTER)
        .map(|at| &data[at..])
        .ok_or(Bad)?;
    if little_endian(&footer[FOOTER - 8..])? != MAGIC {
        return Err(Bad);
    }
    let mut footer = Cursor::new(footer);
    handle(&mut footer)?;
    let (at, size) = handle(&mut footer)?;
    let index = block(data, at, size)?;
    let mut next = 0;
    entries(&index, &mut |_, value| {
        let (at, size) = handle(&mut Cursor::new(value))?;
        // Blocks follow one another. An index that goes back could make one
        // block be unpacked over and over.
        if at < next {
            return Err(Bad);
        }
        next = at.checked_add(size).ok_or(Bad)?;
        entries(&block(data, at, size)?, &mut |key, value| {
            let cut = key.len().checked_sub(8).ok_or(Bad)?;
            let tail = little_endian(&key[cut..])?;
            each(Entry {
                seq: tail >> 8,
                key: &key[..cut],
                value: (tail & 0xff != 0).then_some(value),
            });
            Ok(())
        })
    })
}

/// Where a block is: its offset and size.
fn handle(input: &mut Cursor<'_>) -> Result<(usize, usize), Bad> {
    Ok((input.length()?, input.length()?))
}

fn block(data: &[u8], at: usize, size: usize) -> Result<Vec<u8>, Bad> {
    let end = at.checked_add(size).ok_or(Bad)?;
    let bytes = data.get(at..end).ok_or(Bad)?;
    match data.get(end) {
        Some(0) => Ok(bytes.to_vec()),
        Some(1) => snappy::decompress(bytes, BLOCK_LIMIT),
        _ => Err(Bad),
    }
}

type Pair<'f> = dyn FnMut(&[u8], &[u8]) -> Result<(), Bad> + 'f;

/// The entries of a block, whose keys share their start with the key before.
fn entries(block: &[u8], each: &mut Pair<'_>) -> Result<(), Bad> {
    let tail = block.len().checked_sub(4).ok_or(Bad)?;
    let restarts = usize::try_from(little_endian(&block[tail..])?).map_err(|_| Bad)?;
    let end = restarts
        .checked_mul(4)
        .and_then(|size| tail.checked_sub(size))
        .ok_or(Bad)?;
    let mut input = Cursor::new(&block[..end]);
    let mut key = Vec::new();
    while !input.done() {
        let shared = input.length()?;
        let own = input.length()?;
        let length = input.length()?;
        if shared > key.len() {
            return Err(Bad);
        }
        key.truncate(shared);
        key.extend_from_slice(input.take(own)?);
        each(&key, input.take(length)?)?;
    }
    Ok(())
}
