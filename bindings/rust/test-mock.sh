#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
prefix="$(mktemp -d)"
trap 'rm -rf "$prefix"' EXIT
mkdir -p "$prefix/include/nemo_speech" "$prefix/lib"
cp "$root/include/nemo_speech/asr.h" "$prefix/include/nemo_speech/asr.h"
"${CC:-cc}" -std=c11 -fPIC -shared -I "$root/include" \
  "$root/bindings/rust/nemo-speech/tests/mock_asr.c" \
  -o "$prefix/lib/libnemo_speech_asr_c.so"
NEMO_SPEECH_DIR="$prefix" NEMO_SPEECH_TEST_MOCK=1 \
  LD_LIBRARY_PATH="$prefix/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  cargo test --manifest-path "$root/Cargo.toml" --workspace
