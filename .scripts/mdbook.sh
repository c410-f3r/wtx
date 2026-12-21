#!/usr/bin/env bash

set -euxo pipefail

rustup default nightly-2026-12-19
cargo clean --target-dir mdbook-target
cargo build --all-features --target-dir mdbook-target
deps="$(find mdbook-target/debug \( -name '*.rlib' -o -name '*.so' \) -printf '%h\n' | sort -u | paste -sd, -)"
mdbook test -L "$deps" wtx-docs
