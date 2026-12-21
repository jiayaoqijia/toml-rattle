// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeSet;

fn short(cases: &mut BTreeSet<String>, prefix: String) {
    if prefix.len() < 4 {
        for c in "012789abFoXx_+-.e".chars() {
            let mut s = prefix.clone();
            s.push(c);
            short(cases, s);
        }
    }
    cases.insert(prefix);
}

fn main() {
    let mut cases = BTreeSet::new();
    short(&mut cases, String::new());
    for s in [
        "-9223372036854775809", "-9223372036854775808", "+9223372036854775807",
        "-9_223_372_036_854_775_808", "+9_223_372_036_854_775_808",
        "0xDeAd_BeEf", "+0xFF", "-0b01", "-0o7", "0_b1", "+00", "-0_0", "1_",
        "1__2", "0x_FF", "0xA__C", "0x7fff_ffff_ffff_ffff", "0x8000000000000000",
        "1_2_3_4_5", "0o000_007_55", "0b0000_0000_0001", "0b1_2", "０", "−1", "۳",
    ] {
        cases.insert(s.to_owned());
        for i in 0..=s.len() {
            if s.is_char_boundary(i) {
                cases.insert(s[..i].to_owned());
                for c in ['_', '0', '+', '-', '9'] {
                    let mut t = s.to_owned();
                    t.insert(i, c);
                    cases.insert(t);
                }
            }
        }
    }
    for exp in 1..=64 {
        for offset in 0..=4 {
            let n = (1u128 << exp) + offset - 2;
            for text in [format!("{n}"), format!("-{n}"), format!("+{n}"),
                         format!("0x{n:X}"), format!("0o{n:o}"), format!("0b{n:b}")] {
                cases.insert(text);
            }
        }
    }
    let mut x = 1u64;
    for _ in 0..8192 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.insert((x as i64).to_string());
        cases.insert(format!("0x{x:020x}"));
        cases.insert(format!("0o{x:o}"));
        cases.insert(format!("0b{x:b}"));
        cases.insert(format!("0x{:X}_{:08x}", x >> 32, x as u32));
    }
    let mut output = Vec::new();
    let mut accepted = 0;
    for s in &cases {
        output.push(u8::try_from(s.len()).unwrap());
        output.extend(s.as_bytes());
        if let Ok(toml::Value::Integer(i)) = s.parse::<toml::Value>() {
            let canonical = toml::Value::Integer(i).to_string();
            output.push(canonical.len() as u8);
            output.extend(canonical.as_bytes());
            output.extend(i.to_le_bytes());
            accepted += 1;
        } else {
            output.push(0);
        }
    }
    println!("{} distinct tokens, {accepted} accepted, {} rejected", cases.len(), cases.len() - accepted);
    std::fs::write(std::env::args_os().nth(1).unwrap(), output).unwrap();
}
