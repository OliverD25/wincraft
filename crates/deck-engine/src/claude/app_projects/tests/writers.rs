//! Writes the app's files as the tests need them: a log, a table, snappy,
//! the database's keys and the browser engine's values.

use std::collections::HashMap;

pub(super) fn varint(out: &mut Vec<u8>, mut number: u64) {
    while number >= 0x80 {
        out.push(number as u8 | 0x80);
        number >>= 7;
    }
    out.push(number as u8);
}

pub(super) fn snappy(data: &[u8]) -> Vec<u8> {
    fn literal(out: &mut Vec<u8>, part: &[u8]) {
        for chunk in part.chunks(65536) {
            out.push(61 << 2);
            out.extend_from_slice(&((chunk.len() - 1) as u16).to_le_bytes());
            out.extend_from_slice(chunk);
        }
    }
    let mut out = Vec::new();
    varint(&mut out, data.len() as u64);
    let mut seen: HashMap<&[u8], usize> = HashMap::new();
    let (mut at, mut from) = (0, 0);
    while at + 4 <= data.len() {
        match seen.insert(&data[at..at + 4], at) {
            Some(old) if at - old < 65536 => {
                let mut length = 4;
                while length < 64
                    && at + length < data.len()
                    && data[old + length] == data[at + length]
                {
                    length += 1;
                }
                literal(&mut out, &data[from..at]);
                out.push(((length - 1) << 2) as u8 | 2);
                out.extend_from_slice(&((at - old) as u16).to_le_bytes());
                at += length;
                from = at;
            }
            _ => at += 1,
        }
    }
    literal(&mut out, &data[from..]);
    out
}

/// A write: its number, the key, and the value or a deletion.
pub(super) type Write = (u64, Vec<u8>, Option<Vec<u8>>);

/// A log file with one batch for each write, cut into 32 KB blocks.
pub(super) fn log(writes: &[Write]) -> Vec<u8> {
    let mut out = Vec::new();
    for (seq, key, value) in writes {
        let mut batch = seq.to_le_bytes().to_vec();
        batch.extend_from_slice(&1u32.to_le_bytes());
        batch.push(u8::from(value.is_some()));
        varint(&mut batch, key.len() as u64);
        batch.extend_from_slice(key);
        if let Some(value) = value {
            varint(&mut batch, value.len() as u64);
            batch.extend_from_slice(value);
        }
        let mut rest = &batch[..];
        let mut first = true;
        loop {
            let left = 32768 - out.len() % 32768;
            if left < 7 {
                out.resize(out.len() + left, 0);
                continue;
            }
            let size = rest.len().min(left - 7);
            let last = size == rest.len();
            let kind = match (first, last) {
                (true, true) => 1,
                (true, false) => 2,
                (false, false) => 3,
                (false, true) => 4,
            };
            out.extend_from_slice(&[0; 4]);
            out.extend_from_slice(&(size as u16).to_le_bytes());
            out.push(kind);
            out.extend_from_slice(&rest[..size]);
            rest = &rest[size..];
            first = false;
            if last {
                break;
            }
        }
    }
    out
}

fn block(entries: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut before: &[u8] = &[];
    for (key, value) in entries {
        let shared = before.iter().zip(key).take_while(|(a, b)| a == b).count();
        varint(&mut out, shared as u64);
        varint(&mut out, (key.len() - shared) as u64);
        varint(&mut out, value.len() as u64);
        out.extend_from_slice(&key[shared..]);
        out.extend_from_slice(value);
        before = key;
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out
}

/// A table file: one packed data block for every two writes.
pub(super) fn table(writes: &[Write]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut index = Vec::new();
    let put = |out: &mut Vec<u8>, bytes: &[u8], packed: bool| {
        let mut handle = Vec::new();
        varint(&mut handle, out.len() as u64);
        varint(&mut handle, bytes.len() as u64);
        out.extend_from_slice(bytes);
        out.push(u8::from(packed));
        out.extend_from_slice(&[0; 4]);
        handle
    };
    for pair in writes.chunks(2) {
        let entries: Vec<(Vec<u8>, Vec<u8>)> = pair
            .iter()
            .map(|(seq, key, value)| {
                let mut full = key.clone();
                let tail = (seq << 8) | u64::from(value.is_some());
                full.extend_from_slice(&tail.to_le_bytes());
                (full, value.clone().unwrap_or_default())
            })
            .collect();
        let handle = put(&mut out, &snappy(&block(&entries)), true);
        index.push((entries[entries.len() - 1].0.clone(), handle));
    }
    let meta = put(&mut out, &block(&[]), false);
    let index = put(&mut out, &block(&index), false);
    let mut footer = [meta, index].concat();
    footer.resize(40, 0);
    footer.extend_from_slice(&0xdb47_7524_8b80_fb57u64.to_le_bytes());
    out.extend_from_slice(&footer);
    out
}

fn utf16be(out: &mut Vec<u8>, text: &str) {
    varint(out, text.encode_utf16().count() as u64);
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_be_bytes());
    }
}

/// The global entry that gives the database its number.
pub(super) fn database_key(name: &str) -> Vec<u8> {
    let mut key = vec![0, 0, 0, 0, 201];
    utf16be(&mut key, "https_example.test_0@1");
    utf16be(&mut key, name);
    key
}

pub(super) fn entry_key(database: u8, user: &str) -> Vec<u8> {
    let mut key = vec![0, database, 1, 1, 1];
    utf16be(&mut key, user);
    key
}

/// A value of the browser engine.
#[derive(Clone)]
pub(super) enum J {
    Null,
    Bool(bool),
    Int(i32),
    Num(f64),
    Text(String),
    Object(Vec<(&'static str, J)>),
    Array(Vec<J>),
    /// An array with holes.
    Sparse(Vec<J>),
    /// The object that began as the n-th one.
    Ref(u32),
    Date(f64),
    Map(Vec<J>),
    Set(Vec<J>),
}

pub(super) fn text(words: &str) -> J {
    J::Text(words.to_string())
}

impl J {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            J::Null => out.push(b'0'),
            J::Bool(yes) => out.push(if *yes { b'T' } else { b'F' }),
            J::Int(number) => {
                out.push(b'I');
                varint(out, u64::from(((number << 1) ^ (number >> 31)) as u32));
            }
            J::Num(number) | J::Date(number) => {
                out.push(if matches!(self, J::Num(_)) {
                    b'N'
                } else {
                    b'D'
                });
                out.extend_from_slice(&number.to_le_bytes());
            }
            J::Text(words) => {
                if words.chars().all(|letter| u32::from(letter) < 256) {
                    out.push(b'"');
                    varint(out, words.chars().count() as u64);
                    out.extend(words.chars().map(|letter| letter as u8));
                } else {
                    out.push(0);
                    out.push(b'c');
                    varint(out, 2 * words.encode_utf16().count() as u64);
                    out.extend(words.encode_utf16().flat_map(u16::to_le_bytes));
                }
            }
            J::Object(properties) => {
                out.push(b'o');
                for (name, value) in properties {
                    text(name).write(out);
                    value.write(out);
                }
                out.push(b'{');
                varint(out, properties.len() as u64);
            }
            J::Array(items) => {
                out.push(b'A');
                varint(out, items.len() as u64);
                items.iter().for_each(|item| item.write(out));
                out.extend_from_slice(&[b'$', 0]);
                varint(out, items.len() as u64);
            }
            J::Sparse(items) => {
                out.push(b'a');
                varint(out, items.len() as u64 + 3);
                // Written from the last: the reader orders them by place.
                for (place, item) in items.iter().enumerate().rev() {
                    J::Int(place as i32).write(out);
                    item.write(out);
                }
                out.push(b'@');
                varint(out, items.len() as u64);
                varint(out, items.len() as u64 + 3);
            }
            J::Ref(number) => {
                out.push(b'^');
                varint(out, u64::from(*number));
            }
            J::Map(items) | J::Set(items) => {
                let (begin, end) = match self {
                    J::Map(_) => (b';', b':'),
                    _ => (b'\'', b','),
                };
                out.push(begin);
                items.iter().for_each(|item| item.write(out));
                out.push(end);
                varint(out, items.len() as u64);
            }
        }
    }
}

/// The engine's bytes with the two version headers and the browser's trailer.
pub(super) fn serialized(value: &J) -> Vec<u8> {
    let mut out = vec![0xff, 21, 0xfe];
    out.extend_from_slice(&[0; 12]);
    out.extend_from_slice(&[0xff, 16]);
    value.write(&mut out);
    out
}

/// The engine's bytes as a file or an entry holds them, packed or not.
pub(super) fn payload(value: &J, packed: bool) -> Vec<u8> {
    if packed {
        [vec![0xff, 0x11, 0x02], snappy(&serialized(value))].concat()
    } else {
        serialized(value)
    }
}

/// The note that stands where a moved value was.
pub(super) fn note(size: usize, index: u64) -> Vec<u8> {
    let mut out = Vec::new();
    varint(&mut out, 1234);
    out.extend_from_slice(&[0xff, 0x11, 0x01]);
    varint(&mut out, size as u64);
    varint(&mut out, index);
    out
}

/// The list of the objects moved out of an entry: number and size of each.
pub(super) fn objects(of: &[(u64, usize)]) -> Vec<u8> {
    let mut out = Vec::new();
    for &(number, size) in of {
        out.push(0);
        varint(&mut out, number);
        utf16be(&mut out, "application/x-made-up");
        varint(&mut out, size as u64);
    }
    out
}

/// A stored value: the database's version, the packing mark and the bytes.
pub(super) fn stored(value: &J) -> Vec<u8> {
    let mut out = Vec::new();
    varint(&mut out, 1234);
    out.extend_from_slice(&[0xff, 0x11, 0x02]);
    out.extend_from_slice(&snappy(&serialized(value)));
    out
}
