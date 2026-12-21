// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn measure(text: &str) {
    let x = crate::parse(text);
    let mut best_read = u64::MAX;
    let mut best_write = u64::MAX;
    for _ in 0..9 {
        let t = Instant::now();
        for _ in 0..100000 { black_box(crate::parse(black_box(text))); }
        best_read = best_read.min(t.elapsed().as_nanos() as u64);
        let u = Instant::now();
        for _ in 0..100000 { black_box(crate::print(black_box(x))); }
        best_write = best_write.min(u.elapsed().as_nanos() as u64);
    }
    println!("{}: {} ns/parse, {} ns/print", text, best_read / 100000, best_write / 100000);
}

pub fn all() {
    measure("42");
    measure("0xDEAD_beef");
    measure("-9_223_372_036_854_775_808");
}
