<p align="center"><img src="docs/logo.svg" width="112" alt="Binary digits with a check" /></p>
<h1 align="center">toml-rattle</h1>
<p align="center"><strong>Read TOML integers and print a decimal spelling that reads back</strong><br />
The integer part of <a href="https://docs.rs/toml/1.2.3+spec-1.1.0/toml/value/enum.Value.html">toml 1.2.3</a>
in <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Round trip proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/tokens-132893-255da3" alt="132,893 tokens compared" /></a>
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

TOML allows `0o00755` and rejects `00755`. The prefix changes both the radix and the rule for leading zeros.
This library reads one complete integer token into an `i64`. It prints the number in plain decimal.

```rust
use toml::{from_slice, from_str, to_string};

assert!(from_slice(b"0xDEAD_beef") == Some(3735928559));
assert!(from_str("-9_223_372_036_854_775_808") == Some(i64::MIN));
assert!(from_str("0o00755") == Some(493));
assert!(from_str("+0b1").is_none());
assert!(from_str("9223372036854775808").is_none());
```

These calls appear in the [example](example/src/main.rt).

| Evidence | Scope |
|:--|:--|
| Proved | Both parsers agree with the integer model on acceptance, rejection and value. |
| Proved | Every signed 64-bit integer prints as canonical decimal and reads back exactly. |
| Tested | Rust comparison of 132,893 tokens, including printed text on every accepted integer. |
| Reviewed by hand | Correspondence to [TOML 1.1](https://toml.io/en/v1.1.0#integer). |

## Features

- Decimal with optional sign, hexadecimal, octal and binary.
- Lowercase base prefixes, either case for hex digits and underscores between digits.
- All `i64` values including −2⁶³. Unrepresentable values fail.
- No allocation in the parser. Printing returns an owned string.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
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
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/toml.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/toml.bin"
```

The build must exit with status 0. The example prints `255`. Expect `vector_test: 132893 passed, 0 failed`.

## Formal verification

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

- [The parser contracts](toml/src/lib.rt) fix the result on all inputs, including arbitrary byte slices.
- The [model](toml/specs/Lib.antt) evaluates the entire magnitude with mathematical integers. A proof shows
  that early overflow rejection gives the same result on any remaining suffix.
- The [example](example/src/main.rt) proves that printing and parsing compose to return the original number.
  The reverse direction can change the spelling. For example, `+0`, `-0` and `0x00` all print as `0`.

### What the proofs rest on

See [SOUNDNESS.md](SOUNDNESS.md) for the grammar review, proof outline, machine assumptions and resource limits.
The proof uses the [vendored decimal formatter](itoa/src/lib.rt) and the Rattle library contracts.

### What it took

The [toml](toml) directory has 71 implementation lines, 10 contract lines, 37 model lines and 72 proof lines.
These counts omit blank lines, comments, the vendored formatter, examples and test drivers.

## Design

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

| Function | Result |
|:--|:--|
| `from_slice(&[u8])` | `Option<i64>` for a whole token in bytes |
| `from_str(&str)` | The same decision on text |
| `to_string(i64)` | `String` containing a canonical decimal spelling |

Use `//toml:toml` in this repository. Rust's `toml` exposes the corresponding operations through
[Value](https://github.com/toml-rs/toml/blob/23bd8f1290ba88362568a322c21725986a67d37e/crates/toml/src/value.rs).
The functions above specialize the interface to a single type and collapse errors to `None`.

## What is missing

No documents, keys, tables, arrays, comments, other TOML types, Serde or error locations.
The caller must supply exactly one token without surrounding whitespace.
[The TOML package in rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/toml)
covers a wider range of document syntax and documents its own proof scope.

## AI skill

[The skill](skills/toml-rattle/SKILL.md) covers integration, token boundaries and use of the contracts.
The [plugin manifest](.claude-plugin/plugin.json) is included.

## Layout

| Directory | Role |
|:--|:--|
| [toml/src](toml/src) | Public functions, helpers and contracts |
| [toml/specs](toml/specs) | Grammar, mathematical value and laws |
| [toml/proofs](toml/proofs) | Loop invariant and proofs for the executable |
| [itoa](itoa) | Vendored decimal formatter |
| [tests](tests) | Rust reference and Rattle driver |
| [bench](bench) | Shared timing loop |

## Tests

The [generator](tests/oracle/src/main.rs) compares against Rust `toml 1.2.3+spec-1.1.0`.
Of 132,893 distinct inputs, Rust parsed 29,004 as integers and the remaining 103,889 failed or had another type.
The [driver](tests/vector_test/src/main.rs) checks both parsers, the value, printed bytes and a second parse.

The corpus covers all strings up to four characters over `012789abFoXx_+-.e`, power-of-two boundaries,
errors near signs and underscores, mixed-case hexadecimal and generated 64-bit magnitudes.
Separate checks exercise whitespace, comments, high bytes and a long run of separated leading zeros.

### Planted bugs

Ten separate changes left open contract or invariant goals under `bazel build //toml`.
The original and restored versions built successfully.

| Area | Deliberate changes |
|:--|:--|
| Digits | Exclude 9, use apostrophe as separator, accept a digit equal to the base |
| Range | Reject the minimum integer, reject the maximum integer |
| Dispatch | Return 1 for signed zero, interpret octal as decimal, discard the minus sign |
| Public API | Read constant text, always format zero |

## Benchmarks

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
