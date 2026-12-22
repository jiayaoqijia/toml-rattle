// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! toml-test decoder. Only the document parser decides whether to accept input.
use std::io::Read;
use toml_document::{Document, Value};

fn quoted(out: &mut Vec<u8>, bytes: &[u8]) {
    let hex = b"0123456789abcdef";
    out.push(b'"');
    for &b in bytes {
        if b == b'"' || b == b'\\' {
            out.push(b'\\');
            out.push(b);
        } else if b < 32 {
            out.extend_from_slice(b"\\u00");
            out.push(hex[(b >> 4) as usize]);
            out.push(hex[(b & 15) as usize]);
        } else {
            out.push(b);
        }
    }
    out.push(b'"');
}

fn tagged(out: &mut Vec<u8>, kind: &[u8], bytes: &[u8]) {
    out.extend_from_slice(b"{\"type\":");
    quoted(out, kind);
    out.extend_from_slice(b",\"value\":");
    quoted(out, bytes);
    out.push(b'}');
}

fn datetime(out: &mut Vec<u8>, kind: &[u8], bytes: &[u8]) {
    let mut canonical = Vec::new();
    for &b in bytes {
        if b == b' ' || b == b't' {
            canonical.push(b'T');
        } else if b == b'z' {
            canonical.push(b'Z');
        } else {
            canonical.push(b);
        }
    }
    tagged(out, kind, &canonical);
}

fn encode(doc: &Document) -> Vec<u8> {
    let mut out = Vec::new();
    // Each frame holds a node and the next entry to write. Keep deep documents
    // off the call stack and preserve the parser's order, including array order.
    let mut pending = Vec::new();
    pending.push((0usize, 0usize));
    while let Some((node, at)) = pending.pop() {
        match doc.value(node) {
            Value::Table(entries) => {
                if at == 0 { out.push(b'{'); }
                if at == entries.len() {
                    out.push(b'}');
                } else {
                    if at != 0 { out.push(b','); }
                    quoted(&mut out, &entries[at].0);
                    out.push(b':');
                    pending.push((node, at + 1));
                    pending.push((entries[at].1, 0));
                }
            }
            Value::Array(children) => {
                if at == 0 { out.push(b'['); }
                if at == children.len() {
                    out.push(b']');
                } else {
                    if at != 0 { out.push(b','); }
                    pending.push((node, at + 1));
                    pending.push((children[at], 0));
                }
            }
            Value::String(s) => tagged(&mut out, b"string", s),
            Value::Integer(n) => tagged(&mut out, b"integer", toml::to_string(*n).as_bytes()),
            Value::Float(s) => tagged(&mut out, b"float", s),
            Value::Boolean(b) => {
                if *b { tagged(&mut out, b"bool", b"true"); }
                else { tagged(&mut out, b"bool", b"false"); }
            }
            Value::Date(s) => tagged(&mut out, b"date-local", s),
            Value::Time(s) => tagged(&mut out, b"time-local", s),
            Value::LocalDateTime(s) => datetime(&mut out, b"datetime-local", s),
            Value::OffsetDateTime(s) => datetime(&mut out, b"datetime", s),
        }
    }
    out
}

fn main() {
    let mut input = Vec::new();
    if std::io::stdin().read_to_end(&mut input).is_err() {
        eprintln!("Could not read TOML from stdin");
        std::process::exit(2);
    }
    match toml_document::parse(&input) {
        Err(err) => {
            eprintln!("Invalid TOML at byte {}", err.offset);
            std::process::exit(1);
        }
        Ok(doc) => {
            let bytes = encode(&doc);
            println!("{}", std::str::from_utf8(&bytes).unwrap());
        }
    }
}
