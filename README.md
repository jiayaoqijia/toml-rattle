<p align="center"><img src="docs/logo.svg" width="112" alt="Binary digits with a check" /></p>
<h1 align="center">toml-rattle</h1>
<p align="center"><strong>Read TOML 1.0 configuration files in Rattle</strong><br />
Document parsing is tested. Token readers and individual table operations have checked proofs.<br />
No Serde or document writer. Floats keep their decimal spelling. Maximum depth is 256.</p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/integer_round_trip-proved-18634b" alt="Integer round trip proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/toml--test-679_passed-255da3" alt="679 decoder tests passed" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

`server.port` and `"server.port"` can coexist. The first defines a field inside a table.
The second names a single key containing a period. Look up each key as it was decoded.

```rust
use toml_document::{from_str, Value};

let Ok(doc) = from_str("server.port = 8080\n\"server.port\" = 'local'\n") else { panic!() };
let server = doc.get(0, "server").unwrap();
let port = doc.get(server, "port").unwrap();
assert!(matches!(doc.value(port), Value::Integer(8080)));
assert!(doc.get(0, "server.port").is_some());
assert!(from_str("server.port = 8080\n[server]\n").is_err());
```

The dotted key already defined `server`, so reopening it with `[server]` fails.
The [document reader](toml_document/src/lib.rs) preserves insertion order and returns the byte position
where parsing stopped on an error. The separate [integer API](toml/src/lib.rt) still reads and prints one token.

| Evidence | Scope |
|:--|:--|
| Proved | UTF-8 and quoted string scanning, float syntax and date/time classification against explicit models. |
| Proved | Table lookup, duplicate-safe insertion and individual path and declaration decisions. |
| Proved | Signed 64-bit integer parsing, canonical decimal printing and readback. |
| Tested | Whole documents including table resolution, arrays, comments and duplicate handling. |
| Reviewed by hand | Correspondence of the models to [TOML 1.0.0](https://toml.io/en/v1.0.0). |

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3, curl, gzip and Bazel 9.3.1. See the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If this compiler is already built, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/toml-rattle.git
cd toml-rattle
bazel build //...
bazel run //example
bazel run //tests/document_test
tests/conformance.sh
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/toml.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/toml.bin"
```

The build must exit with status 0. The integer example prints `255`. Expect 205 valid and 474 invalid
decoder tests to pass, followed by `vector_test: 132893 passed, 0 failed`. The conformance script
downloads the pinned Linux x86-64 toml-test archive and checks its SHA-256 digest. To run offline,
give the script the local path to `toml-test-v2.2.0-linux-amd64.gz` as its only argument.

## Formal verification

The string scanner proves which bytes it consumed. Its
caller can still choose the wrong place to start. The full document tests exercise those choices.

The [readback theorem](toml/specs/Laws.antt) connects two specifications. The formatter promises a decimal
spelling. The parser knows what each byte means. The proof joins these promises for every signed 64-bit value.

```mermaid
flowchart LR
    N[Signed integer] --> F[to_string]
    F --> T[Canonical decimal]
    T --> P[from_str]
    P --> R[Original integer]
    N -. readback theorem .-> R
```

### What is proved

- [String contracts](toml_text/src/lib.rt) relate decoding to a byte scanner, including escapes,
  multiline delimiters, UTF-8 checks and the offset after a successful read.
- [Scalar contracts](toml_scalars/src/lib.rt) decide float syntax and classify temporal tokens,
  including Gregorian month lengths. They do no floating-point conversion.
- [Table contracts](toml_rules/src/lib.rt) specify lookup by decoded bytes and exactly when insertion
  changes the entry list. `Table` gives the same answers through a `BTreeMap` index, proved to stay in step with
  the entries. They also check bare key bytes, comment bytes and individual declaration decisions.
- [The integer parser contracts](toml/src/lib.rt) fix the result on all inputs, including arbitrary byte slices.
- The [model](toml/specs/Lib.antt) evaluates the entire magnitude with mathematical integers. A proof shows
  that early overflow rejection gives the same result on any remaining suffix.
- The [example](example/src/main.rt) proves that printing and parsing compose to return the original number.
  The reverse direction can change the spelling. For example, `+0`, `-0` and `0x00` all print as `0`.

### What the proofs rest on

See [SOUNDNESS.md](SOUNDNESS.md) for the grammar review, proof outline, machine assumptions and resource limits.
The proof uses the [vendored decimal formatter](itoa/src/lib.rt) and the Rattle library contracts.

## Design

The reader builds an indexed tree. A header starts at the root. Assignments start at the
current table. The kind of an existing child determines whether a path can continue.

```mermaid
flowchart LR
    A["[a.b]"] --> B["Implicit parent a"]
    B -->|"[a]"| C["Explicit table a"]
    B -->|"[[a]]"| D["Reject"]
    E["a.b = 1"] --> F["Dotted table a"]
    F -->|"a.c = 2"| G["Add sibling c"]
    F -->|"[a]"| D
    H["a = { b = 1 }"] --> I["Closed inline table"]
    I -->|"a.c = 2"| D
```

Each table keeps its entries in insertion order with an index from key to child, so a lookup takes O(log n)
comparisons. Repeated `[[site]]` headers append independent tables. A following `[site.info]` belongs to the
latest one. A literal array assigned with `site = []` cannot be reopened by a header.

### Integer tokens

Only an unsigned leading zero can introduce a base prefix. Once the radix is known, one loop handles all digits.

```mermaid
flowchart TD
    Token --> Start{First byte}
    Start -->|zero| Prefix{More bytes}
    Prefix -->|none| Zero[Return zero]
    Prefix -->|x, o or b| Radix[Base 16, 8 or 2]
    Prefix -->|other| Fail[Reject]
    Start -->|other| Decimal[Decimal sign and leading zero rules]
    Decimal --> Scan[Scan magnitude]
    Radix --> Scan
    Scan -->|valid digit or separator| Scan
    Scan -->|bad syntax or overflow| Fail
    Scan -->|ends with a digit| Range{Fits signed range}
    Range -->|yes| Value[Return value]
    Range -->|no| Fail
```

The loop remembers whether the last byte was a digit. An underscore needs that flag and clears it.
An accepted magnitude must end with the flag set. A wide temporary checks the next value before narrowing.

## API

Use `//toml_document:toml_document` for a complete configuration.

| Operation | Result |
|:--|:--|
| `toml_document::parse(&[u8])` or `toml_document::from_str(&str)` | `Result<Document, Error>`. Invalid UTF-8 reports offset zero. |
| `doc.get(table, key)` | `Option<usize>` for one literal key. Start at root index zero. |
| `doc.value(index)` | `&Value`. Only use indices from this document. Out-of-range indices panic. |
| `doc.len()` | Number of nodes, including the root. |

`Value::Table` holds decoded UTF-8 keys and child indices. `Value::Array` holds child indices.
`String` contains decoded UTF-8 bytes, `Integer` an `i64` and `Boolean` a `bool`. `Float` keeps
the token without underscores, including special spellings like `-inf`. `Date`, `Time`,
`LocalDateTime` and `OffsetDateTime` preserve the original bytes.

For one integer token, use `//toml:toml`. Pass the whole token without whitespace.

| Function | Result |
|:--|:--|
| `from_slice(&[u8])` | `Option<i64>` for a whole token in bytes |
| `from_str(&str)` | The same decision on text |
| `to_string(i64)` | `String` containing a canonical decimal spelling |

Use `//toml:toml` in this repository. Rust's `toml` exposes the corresponding operations through
[Value](https://github.com/toml-rs/toml/blob/23bd8f1290ba88362568a322c21725986a67d37e/crates/toml/src/value.rs).
The functions above specialize the interface to a single type and collapse errors to `None`.

## What is missing

There is no proof of the entire document reader, Serde integration, document writer, editable
syntax tree, binary float conversion or leap-second schedule check. Document grammar targets 1.0,
so 1.1-only syntax such as trailing commas in inline tables fails. One leading UTF-8 BOM is accepted.
Paths are limited to 256 edges, including array elements.

## AI skill

[The skill](skills/toml-rattle/SKILL.md) covers document lookup, token boundaries and use of the contracts.
The [plugin manifest](.claude-plugin/plugin.json) is included.

## Layout

| Directory | Role |
|:--|:--|
| [toml_document](toml_document) | Document reader and typed values |
| [toml_text](toml_text) | UTF-8 and quoted strings |
| [toml_scalars](toml_scalars) | Float and temporal syntax |
| [toml_rules](toml_rules) | Table operations and key and comment rules |
| [toml/src](toml/src) | Public functions, helpers and contracts |
| [toml/specs](toml/specs) | Grammar, mathematical value and laws |
| [toml/proofs](toml/proofs) | Loop invariant and proofs for the executable |
| [itoa](itoa) | Vendored decimal formatter |
| [tests](tests) | Rust reference and Rattle driver |
| [bench](bench) | Shared timing loop, and the [growth](bench/growth) drivers |

## Tests

The [decoder](tests/decoder/src/main.rs) passed all 679 TOML 1.0 cases in
[toml-test v2.2.0](https://github.com/toml-lang/toml-test/tree/v2.2.0).
For 205 valid documents the runner compared typed values. It required rejection of 474 invalid
documents. There is no encoder run. The [API tests](tests/document_test/src/main.rs) also check
literal key lookup, repeated tables, malformed bytes and nesting at and beyond the limit.

### Integer comparison

The [generator](tests/oracle/src/main.rs) compares against Rust `toml 1.2.3+spec-1.1.0`.
Of 132,893 distinct inputs, Rust parsed 29,004 as integers and the remaining 103,889 failed or had another type.
The [driver](tests/vector_test/src/main.rs) checks both parsers, the value, printed bytes and a second parse.

The corpus covers all strings up to four characters over `012789abFoXx_+-.e`, power-of-two boundaries,
errors near signs and underscores, mixed-case hexadecimal and generated 64-bit magnitudes.
Separate checks exercise whitespace, comments, high bytes and a long run of separated leading zeros.

### Planted bugs

The following independent edits each left an open return contract when built with the
corresponding `bazel build` target. Each original target built successfully after restoration.

| Target | Examples of rejected changes |
|:--|:--|
| `//toml_rules` | Allow DEL in comments, reopen a dotted table, descend into a closed value, assign an existing key |
| `//toml_text` | Translate a newline escape into a carriage return, allow triple-quoted keys, return the wrong closing offset |
| `//toml_scalars` | Permit day zero, count 1900 as a leap year, lose the exponent sign, classify a zoned time as local |

The original integer review also left open contract or invariant goals for ten changes under `bazel build //toml`.
The original and restored versions built successfully.

| Area | Deliberate changes |
|:--|:--|
| Digits | Exclude 9, use apostrophe as separator, accept a digit equal to the base |
| Range | Reject the minimum integer, reject the maximum integer |
| Dispatch | Return 1 for signed zero, interpret octal as decimal, discard the minus sign |
| Public API | Read constant text, always format zero |

## Benchmarks

The first table covers integer tokens only.

Best of nine runs of 100,000 operations on an AMD EPYC 7B12 Linux guest.
Each cell reports nanoseconds per parse / print. Printing uses the corresponding integer in canonical decimal.

| Input | Rattle | Rust LTO | Rust LTO + AVX2 |
|:--|--:|--:|--:|
| `42` | 6 / 17 | 95 / 57 | 90 / 57 |
| `0xDEAD_beef` | 18 / 20 | 164 / 62 | 166 / 60 |
| `-9_223_372_036_854_775_808` | 32 / 26 | 290 / 80 | 286 / 79 |

The specialized integer functions took less time in these runs. The Rust driver constructs a generic TOML
value and uses its display implementation. This comparison includes that extra work. Machine load varies.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

### Growth

Each row times `toml_document::from_str` on one shape at n, 2n and 4n copies, best of three runs of the best of seven.
The ratio is the 4n time over the 2n time, so 2.0 means linear. The [crate](bench/growth/rust) parses the same inputs
into `toml::Table`. Both ran pinned to one core of an x86-64 Linux guest with `taskset -c 30`, while other jobs ran.
`/proc/loadavg` read between 8 and 21.

| Shape | n | n (ms) | 2n (ms) | 4n (ms) | Ratio | Crate ratio |
|:--|--:|--:|--:|--:|--:|--:|
| Many keys, `kN = 1` lines | 2,048 keys | 1.15 | 2.47 | 5.07 | 2.05 | 2.01 |
| Many tables, `[tN]` with one key each | 2,048 tables | 1.70 | 3.48 | 7.34 | 2.11 | 2.87 |
| Many array tables, `[[t]]` with one key each | 16,384 tables | 6.40 | 16.09 | 34.68 | 2.15 | 2.42 |
| Inline table, `a = {kN = 1, ...}` | 2,048 keys | 1.15 | 2.42 | 4.96 | 2.05 | 2.16 |
| Dotted key depth, `a.b.b... = 1` | 32 parts | 0.007 | 0.013 | 0.026 | 1.97 | stops at 128 |
| Header depth, `[a.b.b...]` | 31 parts | 0.007 | 0.013 | 0.026 | 1.94 | stops at 128 |
| Inline table depth, `a = {b = {b = ...}}` | 31 levels | 0.007 | 0.014 | 0.028 | 1.95 | stops at 128 |
| Headers sharing a 101-part prefix | 1,024 headers | 7.23 | 14.71 | 29.82 | 2.03 | 1.90 |
| Long array, `a = [1, 1, ...]` | 32,768 items | 1.60 | 3.04 | 8.03 | 2.64 | 2.16 |
| Long string | 1 MiB | 5.29 | 10.55 | 21.44 | 2.03 | 2.05 |
| Many escapes, `"\n\u0061..."` | 256 Ki pairs | 6.52 | 13.14 | 26.96 | 2.05 | 2.01 |

Before this change the many keys, many tables and inline table rows had a ratio of 4.6, from 9 ms at n. Each table now
also keeps an index, so a table with few keys costs more: 16,384 array tables took 2.7 ms before. The long array row had
the same ratio before, and its 8n time over its 4n time is 2.2. Depth stops at 256 edges, so the depth rows end at 8n.
They copy nothing per level and stay linear, though 32 levels took 2 µs before. The shared prefix row had a ratio of 3.4
before.

```bash
bazel run //bench/growth
(cd bench/growth/rust && cargo run --release)
```

## FAQ

**Why does `-0x1` fail?** Only decimal integers allow a sign.

**Can a prefix above the limit become valid?** No. Every subsequent digit grows the value and a separator
preserves it. Syntax errors fail independently.

## Security

Apply input limits and check application bounds. Read the [security policy](SECURITY.md) before experimenting.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Include a small synthetic example and the full build result.

## License and credits

[GPL-3.0-only](LICENSE). See [THIRD_PARTY.md](THIRD_PARTY.md) for the Rust reference, the formatter and
the licenses of the sources it adapts.
