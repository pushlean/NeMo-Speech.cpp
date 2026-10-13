#!/usr/bin/env bash
# SPDX-FileCopyrightText: Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
# SPDX-License-Identifier: Apache-2.0
# Generate the ignored Rust CUDA bundle from the pinned CUDA 13.0 toolchain.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="$ROOT/target/rust-cuda13-prebuilt"
SOURCE="$WORK/source"
BUILD="$WORK/build"
SP="$ROOT/target/nemo-speech-deps/x86_64-unknown-linux-gnu/sentencepiece"
IMAGE=nemo-speech-rust-cuda13-builder

if [ ! -f "$SP/lib/libsentencepiece.a" ]; then
    PREFIX="$SP" bash "$ROOT/scripts/build_sentencepiece_static.sh" \
        "$ROOT/target/nemo-speech-deps/x86_64-unknown-linux-gnu/sentencepiece-build"
fi
if [ ! -f "$ROOT/ggml/CMakeLists.txt" ]; then
    echo "ggml submodule is missing; run git submodule update --init ggml" >&2
    exit 1
fi
mkdir -p "$WORK"
rm -rf "$SOURCE" "$BUILD"
mkdir -p "$SOURCE/third_party"
for name in CMakeLists.txt VERSION LICENSE NOTICE THIRD_PARTY_NOTICES.md README.md CONTRIBUTING.md; do
    cp "$ROOT/$name" "$SOURCE/$name"
done
for name in include src cmake kernels ggml-patches models docs config; do
    cp -a "$ROOT/$name" "$SOURCE/$name"
done
cp -a "$ROOT/third_party/miniaudio" "$SOURCE/third_party/miniaudio"
git clone --quiet --local --no-hardlinks "$ROOT/ggml" "$SOURCE/ggml"
for patch in "$SOURCE"/ggml-patches/*.patch; do
    git -C "$SOURCE/ggml" apply "$patch"
done

docker build -q -t "$IMAGE" -f "$ROOT/docker/Dockerfile.rust-prebuilt-cuda" "$ROOT/docker" >/dev/null
docker run --rm --user "$(id -u):$(id -g)" -v "$ROOT:/repo" -w /repo \
    -e CC=gcc-12 -e CXX=g++-12 --entrypoint bash "$IMAGE" -lc '
        if [ ! -f .deps/itn/include/sparrowhawk/normalizer.h ]; then
            scripts/build_itn_deps.sh
        fi
    '
docker run --rm --user "$(id -u):$(id -g)" \
    -v "$WORK:/work" -v "$SP:/sentencepiece:ro" -v "$ROOT/.deps/itn:/itn:ro" -w /work \
    --entrypoint bash "$IMAGE" -lc '
        cmake -S /work/source -B /work/build \
          -DCMAKE_BUILD_TYPE=Release \
          -DNEMO_SPEECH_BUILD_ASR=ON -DNEMO_SPEECH_BUILD_DIAR=OFF \
          -DNEMO_SPEECH_BUILD_TTS=OFF -DNEMO_SPEECH_BUILD_NMT=OFF \
          -DNEMO_SPEECH_BUILD_CLI=OFF -DNEMO_SPEECH_BUILD_TESTS=OFF \
          -DNEMO_SPEECH_BUILD_EXAMPLES=OFF \
          -DNEMO_SPEECH_WITH_NORM=ON -DNEMO_SPEECH_ITN_PREFIX=/itn \
          -DNEMO_SPEECH_GGML_PATCHED=ON -DGGML_CUDA=ON \
          -DGGML_CUDA_NCCL=OFF -DGGML_STATIC=OFF \
          -DCMAKE_CUDA_RUNTIME_LIBRARY=Shared \
          -DNEMO_SPEECH_CUBLAS_SHIM=OFF -DGGML_NATIVE=OFF \
          -DGGML_OPENMP=OFF -DGGML_CCACHE=OFF \
          -DGGML_SSE42=OFF -DGGML_AVX=OFF -DGGML_AVX2=OFF \
          -DGGML_BMI2=OFF -DGGML_F16C=OFF -DGGML_FMA=OFF \
          "-DCMAKE_CUDA_ARCHITECTURES=75-real;80-real;86-real;89-real;90-real;120a-real;121a-real;80-virtual" \
          -DSENTENCEPIECE_INCLUDE_DIR=/sentencepiece/include \
          -DSENTENCEPIECE_STATIC_LIB=/sentencepiece/lib/libsentencepiece.a
        cmake --build /work/build --target nemo_speech_asr_c --parallel 6
        architectures="$(cuobjdump --list-elf /work/build/bin/libggml-cuda.so.0.12.0 | grep -Eo "sm_[0-9]+a?" | sort -u)"
        for arch in sm_75 sm_80 sm_86 sm_89 sm_90 sm_120a sm_121a; do
            if ! grep -qx "$arch" <<<"$architectures"; then
                echo "missing CUDA device code for $arch" >&2
                exit 1
            fi
        done
    '
docker run --rm --user "$(id -u):$(id -g)" -v "$ROOT:/repo" -w /repo \
    --entrypoint python3 "$IMAGE" scripts/package_rust_prebuilt_cuda_linux_x86_64.py \
    target/rust-cuda13-prebuilt/build/bin \
    target/nemo-speech-deps/x86_64-unknown-linux-gnu/sentencepiece

(cd "$ROOT/bindings/rust/sys/prebuilt/x86_64-unknown-linux-gnu-cuda13" && sha256sum -c SHA256SUMS)
