//! Snappy decompression, the only packing that the app's database uses.

use super::cursor::{little_endian, Bad, Cursor};

/// Unpacks `data`, which may not grow past `limit` bytes.
pub(super) fn decompress(data: &[u8], limit: usize) -> Result<Vec<u8>, Bad> {
    let mut input = Cursor::new(data);
    let size = input.length()?;
    if size > limit {
        return Err(Bad);
    }
    // The size is only claimed, so the room for it is not taken at once.
    let mut out = Vec::with_capacity(size.min(data.len().saturating_mul(4)));
    while !input.done() {
        let tag = input.byte()?;
        let high = usize::from(tag >> 2);
        let (length, back) = match tag & 3 {
            0 => {
                let length = if high < 60 {
                    high
                } else {
                    usize::try_from(little_endian(input.take(high - 59)?)?).map_err(|_| Bad)?
                };
                let length = length.checked_add(1).ok_or(Bad)?;
                let literal = input.take(length)?;
                if length > size - out.len() {
                    return Err(Bad);
                }
                out.extend_from_slice(literal);
                continue;
            }
            1 => (
                (high & 7) + 4,
                (usize::from(tag >> 5) << 8) | usize::from(input.byte()?),
            ),
            kind => {
                let width = if kind == 2 { 2 } else { 4 };
                let back = little_endian(input.take(width)?)?;
                (high + 1, usize::try_from(back).map_err(|_| Bad)?)
            }
        };
        if back == 0 || back > out.len() || length > size - out.len() {
            return Err(Bad);
        }
        // A copy may overlap what it writes, so it goes byte by byte.
        for _ in 0..length {
            out.push(out[out.len() - back]);
        }
    }
    if out.len() == size {
        Ok(out)
    } else {
        Err(Bad)
    }
}
