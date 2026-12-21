---
name: toml-rattle
description: Parse a complete TOML integer token as an i64 or format a signed integer as canonical decimal in Rattle. Use for radix, underscore, range and readback contracts.
license: GPL-3.0-only
---

# TOML integers

Use the `toml` target from [toml-rattle](https://github.com/jiayaoqijia/toml-rattle). The public Bazel
label is `@toml_rattle//toml:toml` in a project with the dependency installed. Within this repository
use `//toml:toml`. Keep the existing compiler and dependency pins.

- Parse a complete token with `toml::from_slice(bytes)` or `toml::from_str(text)`. Both return `Option<i64>`.
- Check `None` before using the value. Enforce application bounds separately.
- Accept signs only in decimal. Decimal leading zeros fail. Binary, octal and hexadecimal require lowercase
  prefixes. Underscores must separate two digits of the chosen base.
- Format using `toml::to_string(value)`. The result recovers the number and discards the original spelling.
- For a proof use `parse` and `IsDecimal` in [the model](../../toml/specs/Lib.antt). The checked
  [caller](../../example/src/main.rt) composes the formatter and parser.

Run the [quickstart](../../README.md#quickstart) on x86-64 Linux. Only a successful Bazel build supplies
a verdict. Review [the proof boundary](../../SOUNDNESS.md) before stating a guarantee. Document parsing,
key lookup, comments, other values and Serde are outside the scope. Keep this unaudited port out of production.
