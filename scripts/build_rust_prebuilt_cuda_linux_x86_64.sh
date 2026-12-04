#!/usr/bin/env bash
# SPDX-FileCopyrightText: Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
# SPDX-License-Identifier: Apache-2.0
# Generate the ignored Rust CUDA bundle from the pinned CUDA 13.0 toolchain.
set -euo pipefail

usage() {
    echo "Usage: $0 [--all] [--help]"
    echo "  By default, build only the architectures detected by host nvidia-smi."
    echo "  --all   Build all supported GPU architectures for distribution."
}

all=false
for arg in "$@"; do
    case "$arg" in
        --all) all=true ;;
        --help) usage; exit 0 ;;
        *) echo "Unknown argument: $arg" >&2; usage >&2; exit 1 ;;
    esac
done

if "$all"; then
    cuda_architectures="75-real;80-real;86-real;89-real;90-real;120a-real;121a-real;80-virtual"
else
    detection_error() {
        echo "Cannot detect local CUDA architectures: $1" >&2
        echo "Check host nvidia-smi and GPU driver access, or use --all to build for distribution." >&2
        exit 1
    }
    capabilities="$(nvidia-smi --query-gpu=compute_cap --format=csv,noheader)" \
        || detection_error "nvidia-smi failed"
    architectures=()
    while IFS= read -r capability; do
        capability="${capability//[[:space:]]/}"
        [[ "$capability" =~ ^[0-9]+\.[0-9]$ ]] \
            || detection_error "invalid compute capability '$capability'"
        arch="${capability/./}"
        case "$arch" in
            120|121) arch="${arch}a" ;;
        esac
        architectures+=("${arch}-real")
    done <<< "$capabilities"
    cuda_architectures="$(printf '%s\n' "${architectures[@]}" | sort -u | paste -sd ';' -)"
fi
echo "Building CUDA architectures: $cuda_architectures"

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
if [ ! -f "$ROOT/llama.cpp/ggml/CMakeLists.txt" ]; then
    echo "llama.cpp submodule is missing; run git submodule update --init llama.cpp" >&2
    exit 1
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

docker build -q -t "$IMAGE" -f "$ROOT/docker/Dockerfile.rust-prebuilt-cuda" "$ROOT/docker" >/dev/null
docker run --rm --user "$(id -u):$(id -g)" -v "$ROOT:/repo" -w /repo \
    -e CC=gcc-12 -e CXX=g++-12 --entrypoint bash "$IMAGE" -lc '
        if [ ! -f .deps/itn/include/sparrowhawk/normalizer.h ]; then
            scripts/build_itn_deps.sh
        fi
    '
docker run --rm --user "$(id -u):$(id -g)" \
    -v "$WORK:/work" -v "$SP:/sentencepiece:ro" -v "$ROOT/.deps/itn:/itn:ro" -w /work \
    -e "NEMO_CUDA_ARCHITECTURES=$cuda_architectures" \
    --entrypoint bash "$IMAGE" -lc '
        cmake -S /work/source -B /work/build \
          -DCMAKE_BUILD_TYPE=Release \
          -DNEMO_SPEECH_BUILD_ASR=ON -DNEMO_SPEECH_BUILD_DIAR=OFF \
          -DNEMO_SPEECH_BUILD_TTS=OFF -DNEMO_SPEECH_BUILD_NMT=OFF -DNEMO_SPEECH_BUILD_SPEECHLM=ON \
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
          "-DCMAKE_CUDA_ARCHITECTURES=$NEMO_CUDA_ARCHITECTURES" \
          -DSENTENCEPIECE_INCLUDE_DIR=/sentencepiece/include \
          -DSENTENCEPIECE_STATIC_LIB=/sentencepiece/lib/libsentencepiece.a
        cmake --build /work/build --target nemo_speech_asr_c --parallel 6
        architectures="$(cuobjdump --list-elf /work/build/bin/libggml-cuda.so.0 | grep -Eo "sm_[0-9]+a?" | sort -u)"
        IFS=";" read -ra requested <<< "$NEMO_CUDA_ARCHITECTURES"
        for arch in "${requested[@]}"; do
            [[ "$arch" == *-real ]] || continue
            arch="sm_${arch%-real}"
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
