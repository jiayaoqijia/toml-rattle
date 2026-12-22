# Contributing

Use [private reporting](SECURITY.md) for sensitive issues. Use synthetic examples in public discussions.

1. Identify the relevant [TOML 1.0 rule](https://toml.io/en/v1.0.0) and its [proof boundary](SOUNDNESS.md).
   Preserve the [integer model](toml/specs/Lib.antt) and the standalone token API.
2. Add a small test for the change. For a new vector, regenerate the corpus and update the count in the driver.
3. Preserve every caller guarantee. For arithmetic changes check the prefix overflow lemma and both range endpoints.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux. Include the build exit status and integer comparison count and both valid and invalid decoder totals.
5. Include the timings of both benchmark drivers for performance changes.

Submit work under GPL-3.0-only. Credit third-party material and include the applicable licenses.
