// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the document reader on n, 2n, 4n and 8n copies of one shape, best of 7.
// The Rust driver in rust/ builds the same inputs.
mod shapes;

fn parse(text: &str) -> bool {
    toml_document::from_str(text).is_ok()
}

fn main() {
    shapes::all(parse);
}
