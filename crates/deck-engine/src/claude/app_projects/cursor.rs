//! Reads bytes that came from a file: every step is checked, so that a
//! broken or cut file gives an error and never a panic.

/// The bytes are not what they should be.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Bad;

pub(super) struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    pub(super) fn new(data: &'a [u8]) -> Cursor<'a> {
        Cursor { data, at: 0 }
    }

    pub(super) fn done(&self) -> bool {
        self.at >= self.data.len()
    }

    pub(super) fn left(&self) -> usize {
        self.data.len().saturating_sub(self.at)
    }

    pub(super) fn peek(&self) -> Option<u8> {
        self.data.get(self.at).copied()
    }

    pub(super) fn byte(&mut self) -> Result<u8, Bad> {
        let byte = self.peek().ok_or(Bad)?;
        self.at += 1;
        Ok(byte)
    }

    pub(super) fn take(&mut self, count: usize) -> Result<&'a [u8], Bad> {
        let end = self.at.checked_add(count).ok_or(Bad)?;
        let part = self.data.get(self.at..end).ok_or(Bad)?;
        self.at = end;
        Ok(part)
    }

    /// A number in 7-bit groups, the lowest first.
    pub(super) fn varint(&mut self) -> Result<u64, Bad> {
        let mut number = 0u64;
        for shift in (0..64).step_by(7) {
            let byte = self.byte()?;
            number |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Ok(number);
            }
        }
        Err(Bad)
    }

    /// A varint that counts bytes or things in memory.
    pub(super) fn length(&mut self) -> Result<usize, Bad> {
        usize::try_from(self.varint()?).map_err(|_| Bad)
    }
}

/// Up to 8 bytes as a number, the lowest first.
pub(super) fn little_endian(bytes: &[u8]) -> Result<u64, Bad> {
    if bytes.len() > 8 {
        return Err(Bad);
    }
    Ok(bytes
        .iter()
        .rev()
        .fold(0, |number, &byte| (number << 8) | u64::from(byte)))
}
