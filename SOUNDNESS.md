# Scope of the proof

## Document reader

The parser targets [TOML 1.0.0](https://toml.io/en/v1.0.0) and its
[grammar](https://github.com/toml-lang/toml/blob/1.0.0/toml.abnf).
The checked components below are total on their public input domains on x86-64 Linux.
The decision to call a component, and the choice of input span and table state, are tested.

| Rule | Machine-checked boundary |
|:--|:--|
| [String](toml_text/specs/Lib.antt) | UTF-8 accepts exactly the core validity predicate. A successful read agrees with the byte scanner, consumes a nonempty span within the input and checks UTF-8 of that span and its decoded bytes. A failure excludes a modeled read with both validity checks. |
| [Escapes](toml_text/specs/Laws.antt) | The scalar test and encoding agree with core definitions. The single-line scanner recovers the original bytes for a plain body containing no disallowed controls, closing delimiter or active escape. |
| [Float](toml_scalars/specs/Lib.antt) | A finite state machine recognizes signed special values and decimal forms with a fraction or exponent. The result says nothing about rounding or representability. |
| [Dates and times](toml_scalars/specs/Lib.antt) | The classifier checks Gregorian dates, clock fields, optional fractional seconds and offsets. It recognizes second 60 syntactically without checking a leap-second schedule. |
| [Keys and comments](toml_rules/specs/Lib.antt) | Bare key bytes are ASCII letters, digits, hyphen and underscore. A comment body permits tab and excludes the other C0 controls and DEL. The caller validates UTF-8 and handles line endings. |
| [Table operations](toml_rules/src/lib.rt) | Lookup returns the first match on decoded bytes. Insert succeeds exactly on a fresh key, appending the pair on success and preserving the whole entry list on failure. The path and declaration functions implement the local state transitions in the model. The reader uses `Table`, whose `find` and `insert` have the same contracts, kept by an index that a ghost invariant ties to the entries. |

The [reader](toml_document/src/lib.rs) handles the surrounding grammar. Header prefixes can introduce
implicit tables. A later single header can promote an implicit table exactly once. A dotted assignment
defines its prefix tables and cannot traverse an explicitly declared table. An array-of-tables header
appends a new table and subsequent header paths refer to the latest element. An inline table is closed
after its own entries have been read. An ordinary array cannot become an array of tables.

There is no end-to-end theorem that the reader supplies these states correctly, visits exactly the
required bytes, rejects every invalid document or produces the intended tree. Boolean dispatch, array
structure, table resolution, error positions, stack use and the test adapter are covered by tests or
review. See the [conformance command](README.md#quickstart). A leading UTF-8 BOM is tolerated.
The reader counts both array and table edges toward its 256-edge path limit.

## Integer API

The three public functions in [the integer library](toml/src/lib.rt) are total and have no caller preconditions.
The checked targets are for x86-64 Linux. Both parsers promise equality with the same optional integer,
[parse](toml/specs/Lib.antt) applied to the input bytes. Equality fixes both success and failure for
every input. `from_str` receives text that is already valid UTF-8. `from_slice` accepts arbitrary bytes.

For `to_string`, the first postcondition is [IsDecimal](itoa/specs/Lib.antt). Its magnitude is a nonempty
sequence of ASCII decimal digits. Evaluating them in base ten gives the absolute value. If the first digit
is zero, it is the only digit. A negative number has a leading minus sign. The second postcondition says
that `parse` returns the original value. The [example](example/src/main.rt) proves this composition using
the actual printing and parsing functions on any `i64`.

## Integer grammar

The correspondence below is a human review against [TOML 1.1](https://toml.io/en/v1.1.0#integer) and
its [integer productions](https://github.com/toml-lang/toml/blob/1.1.0/toml.abnf).
The formal model starts and ends at a token boundary.

| Rule | Model |
|:--|:--|
| Decimal | An optional sign can precede decimal digits. The single digit zero may carry a sign. A decimal zero at the start of a longer magnitude fails. |
| Other bases | An unsigned token starting with zero can continue only with a lowercase x, o or b and at least one digit. Leading zeros after the prefix are valid. |
| Digits | ASCII decimal digits and both cases of A through F have values 0–15. Other bytes have value 16. A digit must be smaller than the base. |
| Underscores | An underscore requires a preceding digit and clears the previous-digit flag. This rules out consecutive and trailing underscores. |
| Range | TOML recommends at least the signed 64-bit range. This implementation accepts exactly that range. The magnitude limit for a negative sign is one larger. |

The scanner in [the model](toml/specs/Lib.antt) uses unbounded natural numbers. It updates the magnitude by
multiplying by the radix and adding the next digit. It applies the signed range check only at the end.

## Why early rejection is sound

The executable keeps a 64-bit magnitude and computes the next candidate in an unsigned 128-bit temporary.
The generated arithmetic obligations check each cast, multiplication, addition and subtraction.
If a prefix exceeds 2⁶³, the executable returns immediately. The [overflow lemma](toml/specs/Laws.antt)
proves by induction on every suffix that this prefix cannot lead to success. A valid digit can only
increase such a magnitude. A legal separator leaves it unchanged. A syntax error already implies failure.

The [loop invariant](toml/proofs/Invariants.antt) equates scanning the unread bytes from the current state
with scanning the entire original magnitude from zero. A separator requires a digit on both sides.
The end-of-loop check excludes both missing digits and an unfinished separator. Signed conversion uses
a wide subtraction before narrowing, covering the minimum signed value without an intermediate signed overflow.

## Why printing reads back

The [readback proof](toml/specs/Laws.antt) applies to every canonical decimal spelling in range.
The lemma `rest` relates scanning the remaining decimal digits to the formatter's mathematical digit evaluation.
The lemma `numeral` handles the leading zero rule. The final cases split nonnegative and negative inputs.
The formatter obtains its canonical decimal postcondition from the vendored [itoa](itoa/src/lib.rt) contract.
Its implementation includes a UTF-8 conversion whose precondition is checked in [the proof](itoa/proofs/Integers.antt).

The reverse property would be false. For example, parsing `-0`, `+0` and `0x00` gives the same integer.

## Limits and trust

The Rust comparison gives finite evidence. There is no theorem about Rust's implementation or the equivalence
of the models to the English standard. The integer proofs apply to a complete, isolated token.
The same integer grammar is used inside TOML 1.0 documents. The Rust comparison targets only integers.

The result depends on the pinned Rattle compiler and AnTT checker, library specifications, build inputs,
machine model and the assumptions in the
[Rattle threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
The proof assumes sufficient resources. It makes no timing or resource bound claim. The example's printing,
test drivers, Rust oracle and timing harness do not have the library's functional postconditions.
This is unaudited research software.
