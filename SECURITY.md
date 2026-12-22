# Security

This library is unaudited research software. Keep it out of production.

Report sensitive issues through [private reporting](https://github.com/jiayaoqijia/toml-rattle/security/advisories/new).
Include synthetic input, project and compiler revisions, the expected result and the observed result.
Remove real configuration values, credentials and personal information. Keep sensitive reports out of public issues.

Treat values as untrusted even after parsing. Check application bounds before using an integer as a size or index.
The token parser handles arbitrary bytes and does no allocation. A very long token with leading zeros in a
nondecimal base can still occupy the scanner for a long time. Bound input length before processing it.
Formatting allocates an owned string. Timing, resource exhaustion and side channels are outside the proof.

Bound document sizes before parsing. The reader owns decoded bytes and a node for each value.
Linear lookup can make a wide table quadratic to construct. The 256-edge limit bounds nesting,
but does not bound width, total allocation or the size of a token. Use a stack appropriate for
recursive parsing of inline tables and arrays. Process isolation and resource limits are advisable
for hostile input. Avoid logging configuration contents or decoded secrets.

Use `Document::get` to obtain an index or follow a child from the same document. Passing an
out-of-range index to `value` panics. Constrain numeric and date ranges for the application.
Float tokens require a separate conversion policy. Second 60 has no leap-second schedule check.

When using the standalone integer API, callers must isolate the entire token and reject unexpected trailing data in the enclosing syntax.
Avoid splitting off a numeric prefix and treating the result as validation of a larger field or document.

See [SOUNDNESS.md](SOUNDNESS.md) for the trusted components and the limits of the claims.
