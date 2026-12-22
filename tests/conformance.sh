#!/usr/bin/env bash
# Copyright 2026 The toml-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
# Run the full TOML 1.0 decoder suite on x86-64 Linux. An optional argument
# supplies the official .gz release asset for an offline run.
set -euo pipefail

if [[ $# -gt 1 || $(uname -sm) != 'Linux x86_64' ]]; then
    echo "Usage on x86-64 Linux: $0 [toml-test-v2.2.0-linux-amd64.gz]" >&2
    exit 2
fi

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
asset=toml-test-v2.2.0-linux-amd64.gz
sha256=08f9e0a97da1151c33debf01358a8f5ef45e2a56be201241ae5eb5c2e9323fef
if [[ $# -eq 1 ]]; then
    cp -- "$1" "$tmp/$asset"
else
    curl --fail --silent --show-error --location --retry 3 \
        "https://github.com/toml-lang/toml-test/releases/download/v2.2.0/$asset" -o "$tmp/$asset"
fi
(cd "$tmp" && printf '%s  %s\n' "$sha256" "$asset" | sha256sum --check -)
gzip -dc "$tmp/$asset" > "$tmp/toml-test"
chmod +x "$tmp/toml-test"

cd "$(dirname "$0")/.."
bazel build //tests/decoder
"$tmp/toml-test" test -toml=1.0 -decoder=./bazel-bin/tests/decoder/decoder -parallel=4 -timeout=5s
