// SPDX-License-Identifier: Apache-2.0
//! Rust ASR bindings with prebuilt CUDA 13 libraries for Linux x86_64 GNU.
//!
//! CUDA runtime and cuBLAS are loaded from the system when an app starts.

#[cfg(feature = "runtime")]
pub use nemo_speech::*;

use std::{fs, io, path::Path};

/// Copies the project-owned shared libraries to `directory` for app packaging.
///
/// Place them next to the application and set its rpath to `$ORIGIN`.
/// CUDA runtime, cuBLAS, and the NVIDIA driver must be installed on the system.
pub fn copy_shared_libraries(directory: impl AsRef<Path>) -> io::Result<()> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../sys/prebuilt/x86_64-unknown-linux-gnu-cuda13/lib");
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
    let mut target = fs::File::create(directory.join("libggml-cuda.so.0"))?;
    let mut count = 0;
    loop {
        let part = source.join(format!("libggml-cuda.so.0.part{count:02}"));
        if !part.is_file() {
            break;
        }
        io::copy(&mut fs::File::open(part)?, &mut target)?;
        count += 1;
    }
    if count == 0 {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "CUDA bundle parts are missing",
        ));
    }
    Ok(())
}
