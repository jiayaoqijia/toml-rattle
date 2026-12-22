# Sources and licenses

This project uses GPL-3.0-only for its own code, proofs, tests and documentation.

- [TOML 1.0.0](https://toml.io/en/v1.0.0) is the document grammar reference.
  The decoder tests download [toml-test v2.2.0](https://github.com/toml-lang/toml-test/tree/ce08da1ddb075d1c7596d663c7fcba9a2ae02c5c)
  by the TOML authors under the [MIT license](https://github.com/toml-lang/toml-test/blob/v2.2.0/LICENSE).
  The [script](tests/conformance.sh) pins the Linux x86-64 release digest. Neither the runner nor its corpus is vendored.
- [TOML 1.1.0, Integer](https://toml.io/en/v1.1.0#integer) and the
  [grammar](https://github.com/toml-lang/toml/blob/1.1.0/toml.abnf) are the references for the standalone integer model.
- [toml 1.2.3+spec-1.1.0](https://github.com/toml-rs/toml/tree/23bd8f1290ba88362568a322c21725986a67d37e/crates/toml)
  provides the Rust value parser and formatter used for comparison. Cargo fetches it for the test and benchmark
  programs. Its licenses are [MIT](licenses/toml/LICENSE-MIT) or [Apache-2.0](licenses/toml/LICENSE-APACHE).
  The crate archive has SHA-256 `26b1f26e9485c1fa43ee89fe76e9f3fb9e2e52bb227f8594b4d687496b83d073`.
- [itoa-rattle](https://github.com/jiayaoqijia/itoa-rattle/tree/f3ce8bd41659d1994adf3bd63f36d011f022c8d2/itoa)
  by the itoa-rattle Authors supplies the entire [itoa](itoa) directory under [GPL-3.0-only](LICENSE).
  It is included unchanged, with its decimal formatting implementation and proofs.
- [Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  are separate build dependencies under the licenses in that repository.

## Notices carried with the decimal formatter

As recorded in [the formatter’s original notices](https://github.com/jiayaoqijia/itoa-rattle/blob/f3ce8bd41659d1994adf3bd63f36d011f022c8d2/THIRD_PARTY.md),
`itoa/src/lib.rt` follows the interface of David Tolnay’s Rust itoa 1.0.19, available under
[MIT](licenses/itoa/LICENSE-MIT) or [Apache-2.0](licenses/itoa/LICENSE-APACHE).

The digit routines in `itoa/src/digits.rt` and the proofs in `itoa/proofs/Digits.antt` and parts of
`itoa/proofs/Text.antt` adapt Rattle library sources, copyright 2026 Anthropic PBC, under
[Apache-2.0](licenses/rattle/LICENSE). Those routines derive from the Rust standard library, under
[MIT](licenses/rust/LICENSE-MIT) or [Apache-2.0](licenses/rust/LICENSE-APACHE).
