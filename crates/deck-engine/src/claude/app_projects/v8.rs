//! The values as the browser engine writes them (V8's structured clone).
//! Containers go into one list and refer to each other by place, so that an
//! object named twice is not copied. Texts stay where they are in the bytes
//! until someone asks for one.

use super::cursor::{Bad, Cursor};

const DEPTH_LIMIT: usize = 64;
const NODE_LIMIT: usize = 1_000_000;

#[derive(Clone, Copy)]
enum Text<'a> {
    Latin1(&'a [u8]),
    Utf16(&'a [u8]),
    Utf8(&'a [u8]),
}

impl Text<'_> {
    fn decode(self) -> String {
        match self {
            Text::Latin1(bytes) => bytes.iter().map(|&byte| char::from(byte)).collect(),
            Text::Utf16(bytes) => char::decode_utf16(
                bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| u16::from_le_bytes(*pair)),
            )
            .map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect(),
            Text::Utf8(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        }
    }

    fn is(self, ascii: &str) -> bool {
        match self {
            Text::Latin1(bytes) | Text::Utf8(bytes) => bytes == ascii.as_bytes(),
            Text::Utf16(_) => self.decode() == ascii,
        }
    }
}

enum Node<'a> {
    /// Nothing that is read: null, a boolean, a map, a set.
    Other,
    Number(f64),
    Text(Text<'a>),
    Object(Vec<(Text<'a>, usize)>),
    Array(Vec<usize>),
}

pub(super) struct Doc<'a> {
    nodes: Vec<Node<'a>>,
    root: usize,
}

/// One value of a `Doc`.
#[derive(Clone, Copy)]
pub(super) struct Value<'a, 'd> {
    doc: &'d Doc<'a>,
    at: usize,
}

impl<'a, 'd> Value<'a, 'd> {
    fn node(self) -> &'d Node<'a> {
        &self.doc.nodes[self.at]
    }

    /// The property `name` of an object.
    pub(super) fn get(self, name: &str) -> Option<Value<'a, 'd>> {
        let Node::Object(properties) = self.node() else {
            return None;
        };
        let (_, at) = properties.iter().find(|(key, _)| key.is(name))?;
        Some(Value { at: *at, ..self })
    }

    /// The elements of an array; `None` when it is no array.
    pub(super) fn items(self) -> Option<impl Iterator<Item = Value<'a, 'd>>> {
        let Node::Array(items) = self.node() else {
            return None;
        };
        Some(items.iter().map(move |&at| Value { at, ..self }))
    }

    pub(super) fn text(self) -> Option<String> {
        match self.node() {
            Node::Text(text) => Some(text.decode()),
            _ => None,
        }
    }

    pub(super) fn is(self, ascii: &str) -> bool {
        matches!(self.node(), Node::Text(text) if text.is(ascii))
    }

    pub(super) fn number(self) -> Option<f64> {
        match self.node() {
            Node::Number(number) => Some(*number),
            _ => None,
        }
    }
}

impl<'a> Doc<'a> {
    pub(super) fn root(&self) -> Value<'a, '_> {
        Value {
            doc: self,
            at: self.root,
        }
    }
}

pub(super) fn read(data: &[u8]) -> Result<Doc<'_>, Bad> {
    let mut reader = Reader {
        input: Cursor::new(data),
        nodes: Vec::new(),
        objects: Vec::new(),
    };
    let root = reader.value(0)?;
    Ok(Doc {
        nodes: reader.nodes,
        root,
    })
}

struct Reader<'a> {
    input: Cursor<'a>,
    nodes: Vec<Node<'a>>,
    /// The places of the objects in the order they began: a later value may
    /// name one of them by its number.
    objects: Vec<usize>,
}

impl<'a> Reader<'a> {
    fn push(&mut self, node: Node<'a>) -> Result<usize, Bad> {
        if self.nodes.len() >= NODE_LIMIT {
            return Err(Bad);
        }
        self.nodes.push(node);
        Ok(self.nodes.len() - 1)
    }

    /// A place for a container, taken before its content is read.
    fn begin(&mut self) -> Result<usize, Bad> {
        let at = self.push(Node::Other)?;
        self.objects.push(at);
        Ok(at)
    }

    /// The next tag, past padding and version headers; it is not taken.
    fn tag(&mut self) -> Result<u8, Bad> {
        loop {
            match self.input.peek().ok_or(Bad)? {
                0 => {
                    self.input.byte()?;
                }
                0xff => {
                    self.input.byte()?;
                    self.input.varint()?;
                    // Where the browser's trailer is: 8 and 4 bytes.
                    if self.input.peek() == Some(0xfe) {
                        self.input.take(13)?;
                    }
                }
                b'?' => {
                    self.input.byte()?;
                    self.input.varint()?;
                }
                tag => return Ok(tag),
            }
        }
    }

    /// Takes `end` when it comes next.
    fn ends(&mut self, end: u8) -> Result<bool, Bad> {
        let found = self.tag()? == end;
        if found {
            self.input.byte()?;
        }
        Ok(found)
    }

    fn bytes(&mut self) -> Result<&'a [u8], Bad> {
        let length = self.input.length()?;
        self.input.take(length)
    }

    fn value(&mut self, depth: usize) -> Result<usize, Bad> {
        if depth > DEPTH_LIMIT {
            return Err(Bad);
        }
        self.tag()?;
        let node = match self.input.byte()? {
            b'_' | b'0' | b'T' | b'F' | b'-' => Node::Other,
            b'I' => {
                let zigzag = self.input.varint()?;
                let number = (zigzag >> 1) as i64 ^ -((zigzag & 1) as i64);
                Node::Number(number as f64)
            }
            b'U' => Node::Number(self.input.varint()? as f64),
            b'N' => Node::Number(self.double()?),
            b'Z' => {
                let bits = self.input.length()?;
                self.input.take(bits >> 1)?;
                Node::Other
            }
            b'D' => {
                let number = self.double()?;
                let at = self.push(Node::Number(number))?;
                self.objects.push(at);
                return Ok(at);
            }
            b'"' => Node::Text(Text::Latin1(self.bytes()?)),
            b'c' => Node::Text(Text::Utf16(self.bytes()?)),
            b'S' => Node::Text(Text::Utf8(self.bytes()?)),
            b'^' => {
                let number = self.input.length()?;
                return self.objects.get(number).copied().ok_or(Bad);
            }
            b'o' => return self.object(depth),
            b'A' => return self.dense(depth),
            b'a' => return self.sparse(depth),
            b';' => return self.collection(depth, b':'),
            b'\'' => return self.collection(depth, b','),
            _ => return Err(Bad),
        };
        self.push(node)
    }

    fn double(&mut self) -> Result<f64, Bad> {
        let bytes = self.input.take(8)?;
        Ok(f64::from_le_bytes(bytes.try_into().map_err(|_| Bad)?))
    }

    /// The name and value pairs up to `end`.
    fn properties(&mut self, depth: usize, end: u8) -> Result<Vec<(usize, usize)>, Bad> {
        let mut pairs = Vec::new();
        while !self.ends(end)? {
            let name = self.value(depth + 1)?;
            pairs.push((name, self.value(depth + 1)?));
        }
        Ok(pairs)
    }

    fn object(&mut self, depth: usize) -> Result<usize, Bad> {
        let at = self.begin()?;
        let properties = self
            .properties(depth, b'{')?
            .into_iter()
            .filter_map(|(name, value)| match self.nodes[name] {
                Node::Text(name) => Some((name, value)),
                _ => None,
            })
            .collect();
        self.input.varint()?;
        self.nodes[at] = Node::Object(properties);
        Ok(at)
    }

    fn dense(&mut self, depth: usize) -> Result<usize, Bad> {
        let at = self.begin()?;
        let length = self.input.varint()?;
        let mut items = Vec::new();
        for _ in 0..length {
            items.push(self.value(depth + 1)?);
        }
        self.properties(depth, b'$')?;
        self.input.varint()?;
        self.input.varint()?;
        self.nodes[at] = Node::Array(items);
        Ok(at)
    }

    /// An array with holes: written as the places that are filled.
    fn sparse(&mut self, depth: usize) -> Result<usize, Bad> {
        let at = self.begin()?;
        self.input.varint()?;
        let mut items: Vec<(f64, usize)> = self
            .properties(depth, b'@')?
            .into_iter()
            .filter_map(|(name, value)| match self.nodes[name] {
                Node::Number(place) => Some((place, value)),
                _ => None,
            })
            .collect();
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.input.varint()?;
        self.input.varint()?;
        self.nodes[at] = Node::Array(items.into_iter().map(|(_, value)| value).collect());
        Ok(at)
    }

    /// A map or a set: read past, nothing in it is wanted.
    fn collection(&mut self, depth: usize, end: u8) -> Result<usize, Bad> {
        let at = self.begin()?;
        while !self.ends(end)? {
            self.value(depth + 1)?;
        }
        self.input.varint()?;
        Ok(at)
    }
}
