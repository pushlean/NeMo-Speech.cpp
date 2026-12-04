// SPDX-License-Identifier: Apache-2.0
//! Rust ASR bindings with prebuilt CPU libraries for Linux x86_64 GNU.
//!
//! This crate reexports the safe `nemo-speech` API. Native shared libraries
//! must be copied into the application package and made visible to the loader.

pub use nemo_speech::*;

use std::{fs, io, path::Path};

/// Copies the native shared libraries to `directory` for application packaging.
///
/// Put these files next to the application executable and set its rpath to
/// `$ORIGIN`, or put them in a private `lib` directory and use `$ORIGIN/lib`.
/// This method may also be called from an application's build or packaging step.
pub fn copy_shared_libraries(directory: impl AsRef<Path>) -> io::Result<()> {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../sys/prebuilt/x86_64-unknown-linux-gnu/lib");
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;
    for name in [
        "libnemo_speech_asr_c.so.2",
        "libnemo_speech_asr.so",
        "libnemo_speech_speechlm.so",
        "libllama.so.0",
        "libllama-common.so.0",
        "libggml.so.0",
        "libggml-base.so.0",
        "libggml-cpu.so.0",
    ] {
        fs::copy(source.join(name), directory.join(name))?;
    }
    for entry in fs::read_dir(&source)? {
        let path = entry?.path();
        let name = path.file_name().unwrap().to_string_lossy();
        if name.starts_with("libfst")
            || name.starts_with("libsparrowhawk")
            || name == "libnemo_speech_text_normalization.so"
        {
            fs::copy(&path, directory.join(path.file_name().unwrap()))?;
        }
    }
    Ok(())
}
