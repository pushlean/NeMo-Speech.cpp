# Rust ASR bindings

This workspace contains `nemo-speech-sys` (raw C ABI) and `nemo-speech` (safe
Rust API). Both crates are intended for use from this checkout. The safe API
accepts mono `f32` samples and exposes offline and streaming ASR, alternatives,
words, language codes, and speaker tags. Models are supplied separately.

## Native build

With `NEMO_SPEECH_DIR` unset, Cargo copies the required source into its `OUT_DIR`
and builds `nemo_speech_asr_c` there. Install CMake 3.26+, a C++17 compiler,
Git, Bash, and the selected backend toolkit. Cargo builds the
repository-pinned SentencePiece revision automatically; the
first build needs network access to fetch its source. Cargo shares the pinned
SentencePiece cache across build profiles under
`target/nemo-speech-deps/<target>/`; `cargo clean` removes that cache.
Initialize the ggml
submodule first:

```sh
git submodule update --init ggml
cargo build -p nemo-speech
```

The default is CPU. Select one backend with `--features cuda`, `metal`, or
`vulkan` (for example `cargo build -p nemo-speech --features cuda`). CUDA and
Metal apply the repository's ggml patch series to Cargo's private copy. The
source checkout and submodule are not modified. Native build output and the
resulting shared libraries are under `target/`.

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
requires the initialized ggml submodule and the native prerequisites above.
