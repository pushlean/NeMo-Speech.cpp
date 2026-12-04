#!/usr/bin/env bash
# SPDX-FileCopyrightText: Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
# SPDX-License-Identifier: Apache-2.0
# Generate the ignored Rust CPU bundle without modifying the source checkout.
# Required Debian/Ubuntu packages: build-essential cmake git python3 binutils coreutils
# Install with: sudo apt install build-essential cmake git python3 binutils coreutils
# Default normalization build also requires:
# sudo apt install autoconf automake bison libtool gcc-12 g++-12 libprotobuf-dev protobuf-compiler libre2-dev patchelf
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="$ROOT/target/rust-prebuilt-linux-x86_64"
SOURCE="$WORK/source"
BUILD="$WORK/build"
SP="${NEMO_SPEECH_SENTENCEPIECE_PREFIX:-$ROOT/target/nemo-speech-deps/x86_64-unknown-linux-gnu/sentencepiece}"
ITN="${NEMO_SPEECH_ITN_PREFIX:-$ROOT/.deps/itn}"
NORM="${NEMO_SPEECH_WITH_NORM:-ON}"
JOBS="${JOBS:-4}"

if [ "$(uname -s)" != Linux ] || [ "$(uname -m)" != x86_64 ]; then
    echo "The CPU prebuilt bundle must be generated on Linux x86_64." >&2
    exit 1
fi
case "$NORM" in
    ON|OFF) ;;
    *) echo "NEMO_SPEECH_WITH_NORM must be ON or OFF." >&2; exit 1 ;;
esac
missing_tools=()
for tool in cmake cc c++ make git python3 readelf sha256sum; do
    command -v "$tool" >/dev/null || missing_tools+=("$tool")
done
if [ "${#missing_tools[@]}" -gt 0 ]; then
    echo "Required tools are missing: ${missing_tools[*]}" >&2
    echo "On Debian/Ubuntu, install the required packages:" >&2
    echo "  sudo apt install build-essential cmake git python3 binutils coreutils" >&2
    exit 1
fi
if [ ! -f "$ROOT/llama.cpp/ggml/CMakeLists.txt" ]; then
    echo "llama.cpp submodule is missing; run git submodule update --init llama.cpp" >&2
    exit 1
fi
if [ "$NORM" = ON ]; then
    # Ensure the packager supports the normalization dependencies.
    if ! python3 "$ROOT/scripts/package_rust_prebuilt_linux_x86_64.py" --help | grep -q -- '--itn-prefix'; then
        echo "This checkout's packager does not support normalization bundles." >&2
        exit 1
    fi
fi
if [ ! -f "$SP/lib/libsentencepiece.a" ]; then
    if [ -n "${NEMO_SPEECH_SENTENCEPIECE_PREFIX:-}" ]; then
        echo "SentencePiece prefix is missing lib/libsentencepiece.a: $SP" >&2
        exit 1
    fi
    PREFIX="$SP" bash "$ROOT/scripts/build_sentencepiece_static.sh" \
        "$ROOT/target/nemo-speech-deps/x86_64-unknown-linux-gnu/sentencepiece-build"
fi
if [ "$NORM" = ON ] && [ ! -f "$ITN/include/sparrowhawk/normalizer.h" ]; then
    PREFIX="$ITN" CC=gcc-12 CXX=g++-12 bash "$ROOT/scripts/build_itn_deps.sh"
fi

mkdir -p "$WORK"
rm -rf "$SOURCE" "$BUILD"
mkdir -p "$SOURCE/third_party"
for name in CMakeLists.txt VERSION LICENSE NOTICE THIRD_PARTY_NOTICES.md README.md CONTRIBUTING.md; do
    cp "$ROOT/$name" "$SOURCE/$name"
done
for name in include src cmake kernels patches models docs config; do
    cp -a "$ROOT/$name" "$SOURCE/$name"
done
cp -a "$ROOT/third_party/miniaudio" "$SOURCE/third_party/miniaudio"
git clone --quiet --local --no-hardlinks "$ROOT/llama.cpp" "$SOURCE/llama.cpp"

cmake -S "$SOURCE" -B "$BUILD" \
    -DCMAKE_BUILD_TYPE=Release \
    -DNEMO_SPEECH_BUILD_ASR=ON -DNEMO_SPEECH_BUILD_DIAR=OFF \
    -DNEMO_SPEECH_BUILD_TTS=OFF -DNEMO_SPEECH_BUILD_NMT=OFF -DNEMO_SPEECH_BUILD_SPEECHLM=ON \
    -DNEMO_SPEECH_BUILD_CLI=OFF -DNEMO_SPEECH_BUILD_TESTS=OFF \
    -DNEMO_SPEECH_BUILD_EXAMPLES=OFF -DNEMO_SPEECH_GGML_PATCHED=OFF \
    -DNEMO_SPEECH_WITH_NORM="$NORM" -DNEMO_SPEECH_ITN_PREFIX="$ITN" \
    -DGGML_CUDA=OFF -DGGML_METAL=OFF -DGGML_VULKAN=OFF -DGGML_STATIC=OFF \
    -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF -DGGML_CCACHE=OFF \
    -DGGML_SSE42=OFF -DGGML_AVX=OFF -DGGML_AVX2=OFF \
    -DGGML_BMI2=OFF -DGGML_F16C=OFF -DGGML_FMA=OFF \
    -DSENTENCEPIECE_INCLUDE_DIR="$SP/include" \
    -DSENTENCEPIECE_STATIC_LIB="$SP/lib/libsentencepiece.a"
cmake --build "$BUILD" --target nemo_speech_asr_c --parallel "$JOBS"
package_args=()
if [ "$NORM" = ON ]; then
    package_args+=(--itn-prefix "$ITN")
fi
python3 "$ROOT/scripts/package_rust_prebuilt_linux_x86_64.py" \
    "$BUILD/bin" "$SP" "${package_args[@]}"
(cd "$ROOT/bindings/rust/sys/prebuilt/x86_64-unknown-linux-gnu" && sha256sum -c SHA256SUMS)
