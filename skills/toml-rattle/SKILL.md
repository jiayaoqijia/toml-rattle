---
name: toml-rattle
description: Read TOML 1.0 configuration files in Rattle, look up typed fields and use the separate integer parser and decimal readback guarantees.
license: GPL-3.0-only
---

# TOML configuration

Use `@toml_rattle//toml_document:toml_document` or `//toml_document` inside this repository.
Keep the compiler and package pins. The [reader](../../toml_document/src/lib.rs) takes a complete
UTF-8 document via `toml_document::parse(bytes)` or `toml_document::from_str(text)`.

1. Bound the input size first. On `Err`, report `offset` without exposing configuration contents.
   Invalid UTF-8 reports zero. No partial tree is returned.
2. Begin at index zero. Call `doc.get(table, "key")` once per path component. For `a.b` look up
   `a` then `b`. For `"a.b"` look up the literal key `a.b` once.
3. Match `doc.value(index)` on `toml_document::Value`. Only use indices obtained from this document.
   Array elements and table values are indices. Strings and keys are decoded UTF-8 bytes.
4. Check application ranges separately. Floats preserve token bytes without underscores.
   Date and time fields preserve spelling. Second 60 has no schedule check.

The whole reader is tested with toml-test. Only claim the individual [checked properties](../../SOUNDNESS.md).
The parser accepts one leading UTF-8 BOM and rejects paths over 256 edges. Wide tables can be quadratic.
There is no document writer or Serde integration.

## Standalone integer tokens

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
a verdict. Review [the proof boundary](../../SOUNDNESS.md) before stating a guarantee. Keep this unaudited port out of production.
