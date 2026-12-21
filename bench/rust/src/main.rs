// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;
fn main() { times::all(); }

fn parse(text: &str) -> i64 { text.parse::<toml::Value>().unwrap().as_integer().unwrap() }
fn print(x: i64) -> String { toml::Value::Integer(x).to_string() }
