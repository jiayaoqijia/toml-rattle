// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use toml_document::{from_str, parse, Document, Value, MAX_DEPTH};

fn read(s: &str) -> Document {
    match from_str(s) {
        Ok(doc) => doc,
        Err(e) => panic!("parse error at byte {}", e.offset),
    }
}

fn check_depth(n: usize, ok: bool) {
    let mut a = String::from("a=");
    let mut t = String::from("a=");
    let mut d = String::from("a");
    for _ in 1..n {
        a.push('[');
        t.push_str("{k=");
        d.push_str(".k");
    }
    a.push('0');
    t.push('0');
    d.push_str("=0");
    for _ in 1..n {
        a.push(']');
        t.push('}');
    }
    assert!(from_str(&a).is_ok() == ok);
    assert!(from_str(&t).is_ok() == ok);
    assert!(from_str(&d).is_ok() == ok);
}

fn main() {
    let Ok(doc) = from_str("server.port = 8080\n\"server.port\" = 'local'\n") else { panic!() };
    let server = doc.get(0, "server").unwrap();
    let port = doc.get(server, "port").unwrap();
    assert!(matches!(doc.value(port), Value::Integer(8080)));
    assert!(doc.get(0, "server.port").is_some());
    assert!(from_str("server.port = 8080\n[server]\n").is_err());

    let doc = read("[server]\nport = 0x1f90\n\"a.b\" = [true, 1_2.5, '🌱']\n");
    let server = doc.get(0, "server").unwrap();
    let port = doc.get(server, "port").unwrap();
    assert!(matches!(doc.value(port), Value::Integer(8080)));
    assert!(doc.get(server, "a").is_none());
    assert!(doc.get(port, "a").is_none());
    assert!(doc.get(doc.len(), "a").is_none());
    let seq = doc.get(server, "a.b").unwrap();
    let Value::Array(items) = doc.value(seq) else { panic!() };
    assert!(items.len() == 3);
    assert!(matches!(doc.value(items[0]), Value::Boolean(true)));
    let Value::Float(f) = doc.value(items[1]) else { panic!() };
    assert!(f.as_slice() == b"12.5");
    let Value::String(s) = doc.value(items[2]) else { panic!() };
    assert!(s.as_slice() == "🌱".as_bytes());

    let cfg = read("\u{feff}[[site]]\r\n[site.info]\r\nname='x'\r\n[[site]]\nsite_id=2\n");
    let sites = cfg.get(0, "site").unwrap();
    let Value::Array(list) = cfg.value(sites) else { panic!() };
    assert!(list.len() == 2);
    assert!(cfg.get(list[0], "info").is_some());
    assert!(cfg.get(list[1], "info").is_none());
    assert!(cfg.get(list[1], "site_id").is_some());

    for bad in [
        "a=1\n\"\\u0061\" = 2", "a={b=1}\na.c=1", "a.b.c = 1\n[a.b]",
        "[a.b]\n[a]\nb.y = 2", "[[a.b]]\n[a]\nb.y=1", "a=[]\n[[a]]",
        "a=1\r", "a=1 #\x7f", "a={x=0,}", "a=0 b=1", "a=\"\\uD800\"",
    ] {
        let Err(e) = from_str(bad) else { panic!() };
        assert!(e.offset <= bad.len());
    }
    assert!(parse(b"# \xff").is_err());
    check_depth(MAX_DEPTH, true);
    check_depth(MAX_DEPTH + 1, false);
    check_depth(10000, false);
    println!("document_test: lookup, typed values, duplicate keys and depth limits passed");
}
