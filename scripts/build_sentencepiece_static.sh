#!/usr/bin/env bash
# SPDX-FileCopyrightText: Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
# SPDX-License-Identifier: Apache-2.0
# Build SentencePiece as a static archive so its bundled protobuf runtime can
# remain local to the ASR library when ITN and word boosting are enabled.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="${1:-$REPO/.deps/sentencepiece-build}"
PREFIX="${PREFIX:-$REPO/.deps/sentencepiece}"
JOBS="${JOBS:-8}"
JOBS="$(( JOBS < 4 ? JOBS : 4 ))"
SOURCE="$WORK/source"
BUILD="$WORK/build"
COMMIT=31646a467d2051eb904e0b45de3a73e91fe1c1e3

if [ ! -d "$SOURCE/.git" ]; then
    git clone --filter=blob:none --no-checkout https://github.com/google/sentencepiece.git "$SOURCE"
fi
if ! git -C "$SOURCE" cat-file -e "${COMMIT}^{commit}" 2>/dev/null; then
    git -C "$SOURCE" fetch --depth 1 origin "$COMMIT"
fi
git -C "$SOURCE" checkout --quiet "$COMMIT"

# Newer standard libraries no longer provide fixed-width integers indirectly.
if ! grep -q '^#include <cstdint>' "$SOURCE/src/sentencepiece_processor.h"; then
    sed -i '/^#include <string>/i #include <cstdint>' "$SOURCE/src/sentencepiece_processor.h"
fi

if [ -n "${CMAKE_GENERATOR:-}" ]; then
    GENERATOR="$CMAKE_GENERATOR"
elif command -v ninja >/dev/null 2>&1; then
    GENERATOR=Ninja
else
    GENERATOR="Unix Makefiles"
fi
if [ -f "$BUILD/CMakeCache.txt" ]; then
    CACHED_GENERATOR="$(sed -n 's/^CMAKE_GENERATOR:INTERNAL=//p' "$BUILD/CMakeCache.txt")"
    if [ "$CACHED_GENERATOR" != "$GENERATOR" ]; then
        rm -rf "$BUILD"
    fi
fi

cmake -G "$GENERATOR" -S "$SOURCE" -B "$BUILD" \
    -DCMAKE_POLICY_VERSION_MINIMUM=3.5 \
    -DCMAKE_BUILD_TYPE=Release \
    -DSPM_BUILD_TEST=OFF \
    -DSPM_ENABLE_SHARED=OFF \
    -DSPM_ENABLE_TCMALLOC=OFF
cmake --build "$BUILD" --target sentencepiece-static --parallel "$JOBS"

install -d "$PREFIX/lib" "$PREFIX/include"
install -m 0644 "$BUILD/src/libsentencepiece.a" "$PREFIX/lib/libsentencepiece.a"
install -m 0644 "$SOURCE/src/sentencepiece_processor.h" "$PREFIX/include/sentencepiece_processor.h"

LICENSE_DIR="$PREFIX/share/licenses/nemo-speech/third_party/sentencepiece"
install -d "$LICENSE_DIR"
install -m 0644 "$SOURCE/LICENSE" "$LICENSE_DIR/LICENSE"
install -m 0644 "$SOURCE/third_party/absl/LICENSE" "$LICENSE_DIR/absl-LICENSE"
install -m 0644 "$SOURCE/third_party/darts_clone/LICENSE" "$LICENSE_DIR/darts-clone-LICENSE"
install -m 0644 "$SOURCE/third_party/protobuf-lite/LICENSE" "$LICENSE_DIR/protobuf-lite-LICENSE"
