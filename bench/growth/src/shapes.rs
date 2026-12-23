// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn rep(head: &str, piece: &str, n: usize, tail: &str) -> String {
    let mut s = String::from(head);
    for _ in 0..n { s.push_str(piece); }
    s.push_str(tail);
    s
}

fn numbered(head: &str, pre: &str, post: &str, n: usize, tail: &str) -> String {
    let mut s = String::from(head);
    for i in 0..n {
        s.push_str(pre);
        s.push_str(&format!("{}", i));
        s.push_str(post);
    }
    s.push_str(tail);
    s
}

fn shared(n: usize) -> String {
    let mut prefix = String::from("p");
    for _ in 0..100 { prefix.push_str(".p"); }
    numbered("", &format!("[{}.t", prefix), "]\nx = 1\n", n, "")
}

fn series(label: &str, n: usize, build: impl Fn(usize) -> String, parse: fn(&str) -> bool) {
    let mut line = format!("{}|{}", label, n);
    let mut ok = true;
    for k in 0..4 {
        let text = build(n << k);
        let start = Instant::now();
        if !parse(black_box(&text)) { ok = false; }
        let rounds = 1 + 20_000_000 / (start.elapsed().as_nanos() as u64 + 1);
        let mut best = u64::MAX;
        for _ in 0..7 {
            let start = Instant::now();
            for _ in 0..rounds {
                if !parse(black_box(&text)) { ok = false; }
            }
            best = best.min(start.elapsed().as_nanos() as u64 / rounds);
        }
        line.push_str(&format!("|{}", best));
    }
    println!("{}|{}", line, if ok { "ok" } else { "FAIL" });
}

pub fn all(parse: fn(&str) -> bool) {
    series("many keys", 2048, |n| numbered("", "k", " = 1\n", n, ""), parse);
    series("many tables", 2048, |n| numbered("", "[t", "]\nx = 1\n", n, ""), parse);
    series("many array tables", 16384, |n| rep("", "[[t]]\nx = 1\n", n, ""), parse);
    series("inline table", 2048, |n| numbered("a = {", "k", " = 1, ", n, "z = 1}\n"), parse);
    series("dotted key depth", 32, |n| rep("a", ".b", n - 1, " = 1\n"), parse);
    series("inline table depth", 31, |n| format!("a = {}1{}\n", "{b = ".repeat(n), " }".repeat(n)), parse);
    series("header depth", 31, |n| rep("[a", ".b", n - 1, "]\nx = 1\n"), parse);
    series("headers with a shared prefix", 1024, shared, parse);
    series("long array", 32768, |n| rep("a = [", "1, ", n, "1]\n"), parse);
    series("long string", 1048576, |n| rep("s = \"", "x", n, "\"\n"), parse);
    series("many escapes", 262144, |n| rep("s = \"", "\\n\\u0061", n, "\"\n"), parse);
}
