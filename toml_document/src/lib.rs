// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! TOML 1.0 document reader. This layer is tested against toml-test.
//! The grammar decisions implemented in the .rt dependencies have their
//! own contracts. They do not establish correctness of the whole reader.

/// A table or array refers to its children by index in the same document.
/// Strings and keys are decoded UTF-8. Floats retain their spelling except
/// for underscores. Temporal values preserve the original bytes.
pub enum Value {
    String(Vec<u8>),
    Integer(i64),
    Float(Vec<u8>),
    Boolean(bool),
    Date(Vec<u8>),
    Time(Vec<u8>),
    LocalDateTime(Vec<u8>),
    OffsetDateTime(Vec<u8>),
    Array(Vec<usize>),
    Table(Vec<(Vec<u8>, usize)>),
}

pub struct Error {
    /// Byte position at detection. May equal input length at EOF.
    pub offset: usize,
}

// The states and actions are specified in toml_rules/specs/Lib.antt.
// Only header-created arrays accept another table. Inline tables and
// ordinary arrays are closed to subsequent declarations.
const ABSENT: u8 = 0;
const CLOSED: u8 = 1;
const IMPLICIT: u8 = 2;
const DOTTED: u8 = 3;
const EXPLICIT: u8 = 4;
const TABLE_ARRAY: u8 = 5;
const DESCEND: u8 = 6;
const LAST: u8 = 7;

/// Maximum number of edges from the root, including array elements.
pub const MAX_DEPTH: usize = 256;

struct Node {
    value: Value,
    state: u8,
    depth: usize,
    // For a table, its place in `Document::tables`.
    keys: usize,
}

/// Index zero is always the root table. All indices belong to this document.
pub struct Document {
    nodes: Vec<Node>,
    // A copy of each table's entries with an index, so that a lookup takes O(log n) comparisons.
    tables: Vec<toml_rules::Table>,
}

impl Document {
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Use an index obtained from this document. An out-of-range index panics.
    pub fn value(&self, index: usize) -> &Value {
        &self.nodes[index].value
    }

    /// Look up one literal key. A period here is a character, not a path.
    pub fn get(&self, table: usize, key: &str) -> Option<usize> {
        self.find(table, key.as_bytes())
    }

    fn find(&self, table: usize, key: &[u8]) -> Option<usize> {
        if table >= self.nodes.len() { return None; }
        let node = &self.nodes[table];
        if let Value::Table(_) = &node.value {
            return self.tables[node.keys].find(key);
        }
        None
    }

    fn add(&mut self, value: Value, state: u8, depth: usize) -> Option<usize> {
        if depth > MAX_DEPTH { return None; }
        let index = self.nodes.len();
        let keys = self.tables.len();
        if let Value::Table(_) = &value { self.tables.push(toml_rules::Table::new()); }
        self.nodes.push(Node { value, state, depth, keys });
        Some(index)
    }

    fn link(&mut self, table: usize, key: Vec<u8>, child: usize) -> Option<()> {
        let node = &mut self.nodes[table];
        if let Value::Table(entries) = &mut node.value {
            if self.tables[node.keys].insert(key.clone(), child) {
                entries.push((key, child));
                return Some(());
            }
        }
        None
    }

    fn state(&self, existing: Option<usize>) -> u8 {
        match existing {
            None => ABSENT,
            Some(index) => self.nodes[index].state,
        }
    }

    fn descend(&mut self, parent: usize, key: Vec<u8>, header: bool) -> Option<usize> {
        let existing = self.find(parent, &key);
        let action = toml_rules::prefix(header, self.state(existing));
        if action == LAST {
            if let Value::Array(items) = self.value(existing?) {
                return items.last().copied();
            }
            return None;
        }
        if action == DESCEND { return existing; }
        if action != IMPLICIT && action != DOTTED { return None; }
        if let Some(index) = existing {
            self.nodes[index].state = action;
            return Some(index);
        }
        let depth = self.nodes[parent].depth + 1;
        let index = self.add(Value::Table(Vec::new()), action, depth)?;
        self.link(parent, key, index)?;
        Some(index)
    }

    fn declare(&mut self, parent: usize, key: Vec<u8>, array: bool) -> Option<usize> {
        let existing = self.find(parent, &key);
        if !toml_rules::declare(array, self.state(existing)) { return None; }
        let depth = self.nodes[parent].depth + 1;
        if !array {
            if let Some(index) = existing {
                self.nodes[index].state = EXPLICIT;
                return Some(index);
            }
            let index = self.add(Value::Table(Vec::new()), EXPLICIT, depth)?;
            self.link(parent, key, index)?;
            return Some(index);
        }
        let list = match existing {
            Some(index) => index,
            None => {
                let index = self.add(Value::Array(Vec::new()), TABLE_ARRAY, depth)?;
                self.link(parent, key, index)?;
                index
            }
        };
        let element = self.add(Value::Table(Vec::new()), EXPLICIT, depth + 1)?;
        if let Value::Array(items) = &mut self.nodes[list].value {
            items.push(element);
            return Some(element);
        }
        None
    }
}

struct Reader<'a> {
    input: &'a [u8],
    pos: usize,
    doc: Document,
}

impl<'a> Reader<'a> {
    fn at(&self, b: u8) -> bool {
        self.pos < self.input.len() && self.input[self.pos] == b
    }

    fn eat(&mut self, b: u8) -> bool {
        if !self.at(b) { return false; }
        self.pos += 1;
        true
    }

    fn ws(&mut self) {
        while self.at(b' ') || self.at(b'\t') { self.pos += 1; }
    }

    // Used between statements and between array elements. A bare CR
    // must be rejected even immediately after a comment.
    fn layout(&mut self) -> Option<()> {
        loop {
            self.ws();
            if self.eat(b'#') {
                while self.pos < self.input.len() && !self.at(b'\n') && !self.at(b'\r') {
                    if !toml_rules::comment(self.input[self.pos]) { return None; }
                    self.pos += 1;
                }
            }
            let cr = self.eat(b'\r');
            if !self.eat(b'\n') {
                if cr { return None; }
                return Some(());
            }
        }
    }

    fn quoted(&mut self, multiline: bool) -> Option<Vec<u8>> {
        let (bytes, end) = toml_text::quoted(self.input, self.pos, multiline)?;
        self.pos = end;
        Some(bytes)
    }

    fn key(&mut self) -> Option<Vec<u8>> {
        if self.at(b'\'') || self.at(b'"') { return self.quoted(false); }
        let start = self.pos;
        while self.pos < self.input.len() && toml_rules::bare(self.input[self.pos]) {
            self.pos += 1;
        }
        if start == self.pos { return None; }
        Some(self.input[start..self.pos].to_vec())
    }

    // Resolve every prefix as we read it. A failure discards the whole
    // document, so partially introduced keys cannot escape.
    fn path(&mut self, start: usize, header: bool) -> Option<(usize, Vec<u8>)> {
        let mut table = start;
        loop {
            self.ws();
            let key = self.key()?;
            self.ws();
            if !self.eat(b'.') { return Some((table, key)); }
            table = self.doc.descend(table, key, header)?;
        }
    }

    fn header(&mut self) -> Option<usize> {
        let array = self.eat(b'[');
        let (parent, key) = self.path(0, true)?;
        if !self.eat(b']') || (array && !self.eat(b']')) { return None; }
        self.doc.declare(parent, key, array)
    }

    fn pair(&mut self, start: usize) -> Option<()> {
        let (parent, key) = self.path(start, false)?;
        if !self.eat(b'=') { return None; }
        let existing = self.doc.find(parent, &key);
        if !toml_rules::assign(self.doc.state(existing)) { return None; }
        self.ws();
        let depth = self.doc.nodes[parent].depth + 1;
        let child = self.item(depth)?;
        self.doc.link(parent, key, child)
    }

    fn array(&mut self, depth: usize) -> Option<usize> {
        let mut items = Vec::new();
        self.layout()?;
        while !self.eat(b']') {
            items.push(self.item(depth + 1)?);
            self.layout()?;
            if self.eat(b']') { break; }
            if !self.eat(b',') { return None; }
            self.layout()?;
        }
        self.doc.add(Value::Array(items), CLOSED, depth)
    }

    fn inline(&mut self, depth: usize) -> Option<usize> {
        let table = self.doc.add(Value::Table(Vec::new()), CLOSED, depth)?;
        self.ws();
        if self.eat(b'}') { return Some(table); }
        loop {
            self.pair(table)?;
            self.ws();
            if self.eat(b'}') { return Some(table); }
            if !self.eat(b',') { return None; }
        }
    }

    fn scalar(&mut self) -> Option<Value> {
        let start = self.pos;
        while self.pos < self.input.len() {
            let b = self.input[self.pos];
            // A space between a full date and a time belongs to the token.
            if b == b' ' && self.pos - start == 10 && self.input[start + 4] == b'-'
                && self.input[start + 7] == b'-' && self.pos + 1 < self.input.len()
                && self.input[self.pos + 1].is_ascii_digit() {
                self.pos += 1;
                continue;
            }
            if b <= 32 || b == b',' || b == b']' || b == b'}' || b == b'#' { break; }
            self.pos += 1;
        }
        if start == self.pos { return None; }
        let token = &self.input[start..self.pos];
        if token == b"true" { return Some(Value::Boolean(true)); }
        if token == b"false" { return Some(Value::Boolean(false)); }
        if let Some(n) = toml::from_slice(token) { return Some(Value::Integer(n)); }
        match toml_scalars::temporal(token) {
            1 => return Some(Value::Date(token.to_vec())),
            2 => return Some(Value::Time(token.to_vec())),
            3 => return Some(Value::LocalDateTime(token.to_vec())),
            4 => return Some(Value::OffsetDateTime(token.to_vec())),
            _ => {}
        }
        if !toml_scalars::float(token) { return None; }
        let mut digits = Vec::new();
        for &b in token {
            if b != b'_' { digits.push(b); }
        }
        Some(Value::Float(digits))
    }

    fn item(&mut self, depth: usize) -> Option<usize> {
        if depth > MAX_DEPTH { return None; }
        if self.eat(b'[') { return self.array(depth); }
        if self.eat(b'{') { return self.inline(depth); }
        let value = if self.at(b'"') || self.at(b'\'') {
            Value::String(self.quoted(true)?)
        } else {
            self.scalar()?
        };
        self.doc.add(value, CLOSED, depth)
    }

    fn read(&mut self) -> Option<()> {
        if self.input.starts_with(&[0xef, 0xbb, 0xbf]) { self.pos = 3; }
        let mut table = self.doc.add(Value::Table(Vec::new()), EXPLICIT, 0)?;
        self.layout()?;
        while self.pos < self.input.len() {
            if self.eat(b'[') { table = self.header()?; }
            else { self.pair(table)?; }
            self.ws();
            if self.pos < self.input.len() && !self.at(b'#') &&
                !self.at(b'\n') && !self.at(b'\r') { return None; }
            self.layout()?;
        }
        Some(())
    }
}

/// Parse a complete document. No partial result is returned on error.
pub fn parse(input: &[u8]) -> Result<Document, Error> {
    if !toml_text::utf8(input) {
        return Err(Error { offset: 0 });
    }
    let mut reader = Reader { input, pos: 0, doc: Document { nodes: Vec::new(), tables: Vec::new() } };
    if reader.read().is_none() { return Err(Error { offset: reader.pos }); }
    Ok(reader.doc)
}

pub fn from_str(input: &str) -> Result<Document, Error> {
    parse(input.as_bytes())
}
