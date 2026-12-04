# Rust ASR bindings

The Rust bindings provide `nemo-speech-sys` (raw C ABI), `nemo-speech`
(safe API), and separate CPU and CUDA prebuilt library crates. Use them from
a prepared checkout through path dependencies for prebuilt crates, or path/Git
dependencies for source builds. The safe API accepts mono `f32`
samples and exposes offline and streaming ASR, alternatives, words, language
codes, and speaker tags. Models are supplied separately.

## Linux x86_64 prebuilt crate

`nemo-speech-prebuilt` is a Rust library crate that reexports the safe ASR API
and uses locally generated CPU-only C++ shared libraries. Generate the bundle
once before using the crate. A consuming Rust app then needs no CMake, C++
compiler, ggml sources, or SentencePiece sources. Use a path dependency pointing
to that prepared checkout:

```toml
[dependencies]
nemo-speech-prebuilt = { path = "/path/to/NeMo-Speech.cpp/bindings/rust/prebuilt" }

[build-dependencies]
nemo-speech-prebuilt = { path = "/path/to/NeMo-Speech.cpp/bindings/rust/prebuilt" }
```

For a Linux desktop app, this `build.rs` copies the shared libraries next to
the app binary and adds a relative runtime search path:

```rust
use std::{env, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile_dir = out.ancestors().nth(3).unwrap();
    nemo_speech_prebuilt::copy_shared_libraries(profile_dir).unwrap();
    println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
}
```

The app uses `nemo_speech_prebuilt::Recognizer` and the other types from the
safe crate. Models are still separate. For distribution, include the
shared libraries copied by `copy_shared_libraries` alongside the app binary
(or copy them into a private directory and adjust the rpath). Include the
license texts under `bindings/rust/sys/prebuilt/x86_64-unknown-linux-gnu/licenses`.

This first bundle targets `x86_64-unknown-linux-gnu`. It requires system glibc
with symbol versions through `GLIBC_2.38` and a system libstdc++ with symbols
through `GLIBCXX_3.4.32`; it also uses the system libgcc. Build
on an older Linux baseline if a wider desktop distribution is needed. It is
not an iOS, Android, Windows, or macOS bundle.

Generate the CPU bundle with CMake 3.26+, a C++17 compiler, Git, Bash,
Python 3, binutils (`readelf`), and `sha256sum`. The first build fetches pinned
SentencePiece sources; an existing installation can be selected with
`NEMO_SPEECH_SENTENCEPIECE_PREFIX`.
Normalization is enabled by default and requires the additional build
prerequisites listed in `docs/build.md`. Set `NEMO_SPEECH_WITH_NORM=OFF` to
generate a CPU bundle without normalization.

```sh
git submodule update --init llama.cpp
bash scripts/build_rust_prebuilt_linux_x86_64.sh
cargo build --manifest-path bindings/rust/prebuilt/Cargo.toml
```

Build intermediates live under `target/`. Libraries, licenses, and checksums
are generated under `bindings/rust/sys/prebuilt/`, which is ignored by Git.
Both prebuilt crates are excluded from the root workspace; build them through
their individual manifests after generating the matching bundle. Git clones
and Cargo Git dependencies do not contain prebuilt binaries. Use source-built
bindings for Git dependencies, or prepare a checkout and use path dependencies.

The packaging script checks ELF architecture and internal runtime search paths,
copies license texts, and records SHA-256 digests.

## Linux x86_64 CUDA 13 prebuilt crate

`nemo-speech-prebuilt-cuda` is a separate Rust library crate for CUDA ASR. It
uses locally generated CUDA-enabled C++ shared libraries and reexports the safe
ASR API. Generate the bundle before using this crate from a prepared checkout.
Cargo does not run CMake or `nvcc` when an app uses this crate. The app
can be built without CUDA Toolkit libraries on the build machine. Its build
script uses `--allow-shlib-undefined` so the linker leaves CUDA symbols in
shared libraries for the runtime loader to resolve.

```toml
[dependencies]
nemo-speech-prebuilt-cuda = { path = "/path/to/NeMo-Speech.cpp/bindings/rust/prebuilt-cuda" }

[build-dependencies]
nemo-speech-prebuilt-cuda = { path = "/path/to/NeMo-Speech.cpp/bindings/rust/prebuilt-cuda", default-features = false }
```

Use this `build.rs` in a Linux app to place the bundled shared libraries
next to its binary:

```rust
use std::{env, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile_dir = out.ancestors().nth(3).unwrap();
    nemo_speech_prebuilt_cuda::copy_shared_libraries(profile_dir).unwrap();
    println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
    println!("cargo:rustc-link-arg=-Wl,--allow-shlib-undefined");
}
```

The runtime machine must provide CUDA 13 shared libraries (`libcudart.so.13`,
`libcublas.so.13`, and its cuBLAS dependencies) and a compatible NVIDIA driver
providing `libcuda.so.1`. They are not copied by this crate. The libraries must
be visible to the Linux loader through the system cache or `LD_LIBRARY_PATH`.
If any are absent, an app linked to this crate fails at startup. The app does
not need `nvcc`. Set `RecognizerConfig::gpu` to a device index such as `0` to
use CUDA.

By default, the build targets only the architectures of local GPUs detected by
host `nvidia-smi`, deduplicating architectures when multiple GPUs are present.
Use `--all` for a distribution bundle targeting Turing, Ampere, Ada, Hopper,
and Blackwell GPUs (compute capabilities 7.5, 8.0, 8.6, 8.9, 9.0, 12.0, and 12.1).
CUDA 13 requires a compatible
R580-or-newer driver; use the CUDA 13.0 release notes to confirm support for a
specific driver and GPU. The bundled binaries also require system glibc
symbols through `GLIBC_2.38`, libstdc++ through `GLIBCXX_3.4.32`, and libgcc.
This bundle and the CPU bundle cannot be dependencies of the same Cargo
application because Cargo unifies their native-link features.
Include the license texts in
`bindings/rust/sys/prebuilt/x86_64-unknown-linux-gnu-cuda13/licenses` when
distributing an app.

Regenerate the native bundle in an isolated source copy with the repository's
pinned CUDA 13.0 container. Initialize the llama.cpp submodule and have Docker
available first:

```sh
bash scripts/build_rust_prebuilt_cuda_linux_x86_64.sh
cargo build --manifest-path bindings/rust/prebuilt-cuda/Cargo.toml
```

To build for all supported architectures, including on a host without GPU access:

```sh
bash scripts/build_rust_prebuilt_cuda_linux_x86_64.sh --all
```

Local builds require working host GPU driver access; detection failures stop the
script before build directories are removed. Blackwell 12.0 and 12.1 use the
architecture-specific `120a` and `121a` targets for native FP4 support.

The build script compiles code for the selected GPU architectures and checks
that the output dynamically links the system CUDA runtime, cuBLAS, and driver.
The large `libggml-cuda` binary is generated as numbered 64 MiB parts in the
ignored bundle; Cargo reassembles it for linking, and the copy helper reassembles it for app
packaging.

## Native build

With `NEMO_SPEECH_DIR` unset, Cargo copies the required source into its `OUT_DIR`
and builds `nemo_speech_asr_c` there. Install CMake 3.26+, a C++17 compiler,
Git, Bash, and the selected backend toolkit. Cargo builds the
repository-pinned SentencePiece revision automatically; the
first build needs network access to fetch its source. Cargo shares the pinned
SentencePiece cache across build profiles under
`target/nemo-speech-deps/<target>/`; `cargo clean` removes that cache.
Initialize the `llama.cpp` submodule first:

```sh
git submodule update --init llama.cpp
cargo build -p nemo-speech
```

The default is CPU. Select one backend with `--features cuda`, `metal`, or
`vulkan` (for example `cargo build -p nemo-speech --features cuda`). CUDA applies
the repository's patch series to Cargo's private copy. Native build output and
the resulting shared libraries are under `target/`.

For an offline build with a prebuilt static SentencePiece installation, set
`NEMO_SPEECH_SENTENCEPIECE_PREFIX` to a directory containing
`include/sentencepiece_processor.h` and `lib/libsentencepiece.a` (or
`lib/sentencepiece.lib` on Windows). For example:

```sh
NEMO_SPEECH_SENTENCEPIECE_PREFIX=/opt/sentencepiece cargo build -p nemo-speech
```

The explicit prefix overrides Cargo's pinned source build; use a known
SentencePiece revision there when identical dependency versions matter.

## Use an existing CMake install

Build and install the native library using the normal [build guide](../../docs/build.md),
then set `NEMO_SPEECH_DIR` to the installation prefix:

```sh
NEMO_SPEECH_DIR=/opt/nemo-speech cargo build -p nemo-speech
```

The prefix must contain `include/nemo_speech/asr.h` and the ASR C shared
library under `lib`, `lib64`, or `bin`. Cargo backend features do not change an
already built install. Native shared libraries must be available to the
runtime loader when running the executable. On Linux, for example, set
`LD_LIBRARY_PATH=/opt/nemo-speech/lib`; on macOS use `DYLD_LIBRARY_PATH`, and
on Windows add the installation's `bin` directory to `PATH`. Package the native
libraries with applications that distribute a Rust executable.

## Linux inverse text normalization

The safe crate's `norm` feature enables `NEMO_SPEECH_WITH_NORM` for source builds.
It builds the pinned Sparrowhawk/OpenFST dependencies using GCC 12 on first use;
install the prerequisites in `docs/build.md`, including `patchelf`, first.
`NEMO_SPEECH_ITN_PREFIX` can point to an already-built dependency prefix.
When using `NEMO_SPEECH_DIR`, that installed runtime must already have been
built with normalization enabled.

The Linux CPU and CUDA prebuilt bundles include normalization and its
Sparrowhawk/OpenFST libraries. They require system Protobuf and RE2 runtimes
(`libprotobuf32t64` and `libre2-10` on Ubuntu 24.04); applications must install
these dependencies or declare them in their package metadata. The build script builds the pinned
stack automatically when generating the CPU bundle by default (and during CUDA
bundle generation). Packaging normalization requires `patchelf` and rejects
builds missing the normalization libraries.

Set `RecognizerConfig.postproc.itn_model_dir` to a grammar root and leave
`RecognitionOptions.verbatim_transcripts` false. English grammars should be
placed in an `en` child directory to avoid applying them to other languages.
ITN runs on final results and adjusts word timing spans for merged words.

## Example

Provide mono little-endian `f32` PCM and its sample rate:

```sh
cargo run -p nemo-speech --example transcribe -- model.gguf audio.f32le 16000
```

The example runs the same audio through offline and streaming recognition.
Set `RecognizerConfig::gpu` to a device index for a GPU build; `-1` selects CPU.
The API uses `0` as the sample rate when the input already matches the model's
native rate.

On Linux, `bash bindings/rust/test-mock.sh` runs the model-free ownership,
streaming, and error tests against a small C ABI fixture. A real source build
requires the initialized llama.cpp submodule and the native prerequisites above.


## Interim word timestamps

Enable all three options to receive provisional words while streaming:

```rust
let options = nemo_speech::RecognitionOptions {
    interim_results: true,
    enable_word_time_offsets: true,
    interim_words: true,
    ..Default::default()
};
let mut stream = recognizer.stream(&options)?;
```

After pushing audio, call `stream.poll()?` and read
`result.alternatives[0].words`. Each word exposes `start_time_ms` and
`end_time_ms`. Interim words and timings can change; `result.is_final`
indicates an utterance final. The option defaults to false.
Rebuild the native library (and regenerate any prebuilt bundle) together with
the updated Rust bindings.
