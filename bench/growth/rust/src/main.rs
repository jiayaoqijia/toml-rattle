// Copyright 2026 The toml-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The same shapes as ../src, read by the crate into `toml::Table`.
#[path = "../../src/shapes.rs"]
mod shapes;

fn parse(text: &str) -> bool {
    text.parse::<toml::Table>().is_ok()
}

fn main() {
    shapes::all(parse);
}
