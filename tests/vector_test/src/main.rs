// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use toml::{from_slice, from_str, to_string};

fn main() {
    for input in [" 1", "1 ", "1\n", "1#comment", "n = 1", "\u{feff}1"] {
        assert!(from_str(input).is_none());
    }
    for b in 128..=255u8 {
        assert!(from_slice(&[48, 120, b]).is_none());
    }
    let mut zeros = String::from("0x");
    for _ in 0..4096 { zeros.push_str("0_"); }
    zeros.push('F');
    assert!(from_str(zeros.as_str()) == Some(15));

    let file = std::env::args().nth(1).unwrap();
    let data = std::fs::read(&file).unwrap();
    let mut count = 0;
    let mut pos = 0;
    while pos < data.len() {
        let len = data[pos] as usize;
        pos += 1;
        let token = &data[pos..pos + len];
        let text = std::str::from_utf8(token).unwrap();
        pos += len;
        let printed_len = data[pos] as usize;
        pos += 1;
        let result = from_slice(token);
        assert!(result == from_str(text));
        if printed_len == 0 {
            if result.is_some() { println!("expected rejection for {}", text); }
            assert!(result.is_none());
        } else {
            let canonical = &data[pos..pos + printed_len];
            pos += printed_len;
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(&data[pos..pos + 8]);
            pos += 8;
            let number = i64::from_le_bytes(bytes);
            if result != Some(number) { println!("expected {} for {}", number, text); }
            assert!(result == Some(number));
            let printed = to_string(number);
            assert!(printed.as_bytes() == canonical);
            assert!(from_str(printed.as_str()) == Some(number));
        }
        count += 1;
    }
    assert!(count == 132893);
    println!("vector_test: {} passed, 0 failed", count);
}
