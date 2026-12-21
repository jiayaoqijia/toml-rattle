// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;
fn main() { times::all(); }

fn parse(text: &str) -> i64 { toml::from_str(text).unwrap() }
fn print(x: i64) -> String { toml::to_string(x) }
