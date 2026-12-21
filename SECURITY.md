# Security

This library is unaudited research software. Keep it out of production.

Report sensitive issues through [private reporting](https://github.com/jiayaoqijia/toml-rattle/security/advisories/new).
Include synthetic input, project and compiler revisions, the expected result and the observed result.
Remove real configuration values, credentials and personal information. Keep sensitive reports out of public issues.

Treat values as untrusted even after parsing. Check application bounds before using an integer as a size or index.
The token parser handles arbitrary bytes and does no allocation. A very long token with leading zeros in a
nondecimal base can still occupy the scanner for a long time. Bound input length before processing it.
Formatting allocates an owned string. Timing, resource exhaustion and side channels are outside the proof.

Callers must isolate the entire token and reject unexpected trailing data in the enclosing syntax.
Avoid splitting off a numeric prefix and treating the result as validation of a larger field or document.

See [SOUNDNESS.md](SOUNDNESS.md) for the trusted components and the limits of the claims.
