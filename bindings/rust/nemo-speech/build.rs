// SPDX-License-Identifier: Apache-2.0
use std::env;

fn main() {
    if let Some(dir) = env::var_os("DEP_NEMO_SPEECH_ASR_C_RUNTIME_DIR") {
        println!("cargo:runtime_dir={}", dir.to_string_lossy());
        let target = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
        if target == "linux" || target == "macos" {
            let path = dir.to_string_lossy();
            println!("cargo:rustc-link-arg-examples=-Wl,-rpath,{path}");
            println!("cargo:rustc-link-arg-tests=-Wl,-rpath,{path}");
        }
    }
}
