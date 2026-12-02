#!/usr/bin/env bash

set -euxo pipefail

KANI_FLAGS=(--jobs 1 --no-assertion-reach-checks --output-format terse)

cargo kani -p wtx "${KANI_FLAGS[@]}"
