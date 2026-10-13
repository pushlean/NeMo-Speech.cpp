// SPDX-License-Identifier: Apache-2.0
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

fn run(command: &mut Command) {
    let status = command
        .status()
        .expect("failed to start native build command");
    assert!(status.success(), "native build command failed: {command:?}");
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create native source directory");
    for entry in fs::read_dir(from).expect("read native source directory") {
        let entry = entry.expect("read native source entry");
        if entry.file_name() == ".git" {
            continue;
        }
        let path = entry.path();
        let target = to.join(entry.file_name());
        let kind = entry.file_type().expect("native source entry type");
        if kind.is_dir() {
            copy_tree(&path, &target);
        } else if kind.is_file() {
            fs::copy(&path, &target).expect("copy native source file");
        }
    }
}

fn find_link_dir(root: &Path) -> Option<PathBuf> {
    for entry in fs::read_dir(root).ok()? {
        let entry = entry.ok()?;
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_link_dir(&path) {
                return Some(found);
            }
        } else if [
            "libnemo_speech_asr_c.so",
            "libnemo_speech_asr_c.dylib",
            "nemo_speech_asr_c.lib",
        ]
        .iter()
        .any(|name| entry.file_name() == *name)
        {
            return path.parent().map(Path::to_path_buf);
        }
    }
    None
}

const CPU_LIBRARIES: [&str; 5] = [
    "libnemo_speech_asr_c.so.1",
    "libnemo_speech_asr.so",
    "libggml.so.0.12.0",
    "libggml-base.so.0.12.0",
    "libggml-cpu.so.0.12.0",
];
const CUDA_LIBRARIES: [&str; 6] = [
    "libnemo_speech_asr_c.so.1",
    "libnemo_speech_asr.so",
    "libggml.so.0.12.0",
    "libggml-base.so.0.12.0",
    "libggml-cpu.so.0.12.0",
    "libggml-cuda.so.0.12.0",
];

fn cuda_parts(bundle: &Path) -> Vec<PathBuf> {
    let command = "bash scripts/build_rust_prebuilt_cuda_linux_x86_64.sh";
    let prefix = "libggml-cuda.so.0.12.0.part";
    let mut parts = fs::read_dir(bundle)
        .expect("read CUDA bundle")
        .map(|entry| entry.expect("CUDA bundle entry").path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with(prefix))
        })
        .collect::<Vec<_>>();
    parts.sort();
    assert!(
        !parts.is_empty(),
        "missing prebuilt CUDA library parts; run `{command}` from the repository root"
    );
    for (index, path) in parts.iter().enumerate() {
        assert_eq!(
            path.file_name().unwrap().to_string_lossy(),
            format!("{prefix}{index:02}"),
            "CUDA library parts must be consecutively numbered"
        );
    }
    parts
}

fn link_prebuilt(bundle_name: &str, libraries: &[&str], cuda: bool) {
    assert_eq!(
        env::var("TARGET").expect("Cargo TARGET"),
        "x86_64-unknown-linux-gnu",
        "prebuilt ASR libraries currently support only Linux x86_64 GNU"
    );
    let bundle = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("prebuilt")
        .join(bundle_name)
        .join("lib");
    let command = if cuda {
        "bash scripts/build_rust_prebuilt_cuda_linux_x86_64.sh"
    } else {
        "bash scripts/build_rust_prebuilt_linux_x86_64.sh"
    };
    assert!(
        bundle.is_dir(),
        "prebuilt bundle is missing: {}; run `{command}` from the repository root",
        bundle.display()
    );
    println!("cargo:rerun-if-changed={}", bundle.display());
    if env::var_os("CARGO_FEATURE_NORM").is_some() {
        assert!(bundle.join("libsparrowhawk.so.0").is_file(), "prebuilt bundle has no normalization runtime; regenerate it with NEMO_SPEECH_WITH_NORM=ON");
    }
    for name in libraries {
        if cuda && *name == "libggml-cuda.so.0.12.0" {
            for part in cuda_parts(&bundle) {
                println!("cargo:rerun-if-changed={}", part.display());
            }
        } else {
            assert!(
                bundle.join(name).is_file(),
                "missing prebuilt library: {name}; run `{command}` from the repository root"
            );
            println!("cargo:rerun-if-changed={}", bundle.join(name).display());
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("prebuilt-lib");
    if out.exists() {
        fs::remove_dir_all(&out).expect("remove old prebuilt library directory");
    }
    fs::create_dir_all(&out).expect("create prebuilt library directory");
    for name in libraries {
        if cuda && *name == "libggml-cuda.so.0.12.0" {
            let mut target = fs::File::create(out.join(name)).expect("create CUDA library");
            for part in cuda_parts(&bundle) {
                io::copy(
                    &mut fs::File::open(part).expect("open CUDA part"),
                    &mut target,
                )
                .expect("assemble CUDA library");
            }
        } else {
            fs::copy(bundle.join(name), out.join(name)).expect("copy prebuilt library");
        }
    }
    let mut aliases = vec![
        ("libnemo_speech_asr_c.so", "libnemo_speech_asr_c.so.1"),
        ("libggml.so", "libggml.so.0.12.0"),
        ("libggml.so.0", "libggml.so.0.12.0"),
        ("libggml-base.so", "libggml-base.so.0.12.0"),
        ("libggml-base.so.0", "libggml-base.so.0.12.0"),
        ("libggml-cpu.so", "libggml-cpu.so.0.12.0"),
        ("libggml-cpu.so.0", "libggml-cpu.so.0.12.0"),
    ];
    if cuda {
        aliases.extend([
            ("libggml-cuda.so", "libggml-cuda.so.0.12.0"),
            ("libggml-cuda.so.0", "libggml-cuda.so.0.12.0"),
        ]);
    }
    for (link, target) in aliases {
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, out.join(link)).expect("link prebuilt library alias");
        #[cfg(not(unix))]
        fs::copy(out.join(target), out.join(link)).expect("copy prebuilt library alias");
    }
    // Normalization-enabled bundles carry the complete project-built WFST stack.
    for entry in fs::read_dir(&bundle).expect("read normalization bundle") {
        let path = entry.expect("normalization bundle entry").path();
        let name = path.file_name().unwrap().to_string_lossy();
        if name.starts_with("libfst") || name.starts_with("libsparrowhawk") {
            println!("cargo:rerun-if-changed={}", path.display());
            fs::copy(&path, out.join(path.file_name().unwrap()))
                .expect("copy normalization library");
        }
    }
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=dylib=nemo_speech_asr_c");
    println!("cargo:runtime_dir={}", out.display());
}

fn main() {
    let cpu_prebuilt = env::var_os("CARGO_FEATURE_PREBUILT").is_some();
    let cuda_prebuilt = env::var_os("CARGO_FEATURE_PREBUILT_CUDA").is_some();
    assert!(
        !(cpu_prebuilt && cuda_prebuilt),
        "CPU and CUDA prebuilt crates cannot be used in the same Cargo dependency graph"
    );
    if cpu_prebuilt || cuda_prebuilt {
        for feature in ["CUDA", "METAL", "VULKAN"] {
            assert!(
                env::var_os(format!("CARGO_FEATURE_{feature}")).is_none(),
                "source-built backend features cannot be combined with a prebuilt bundle"
            );
        }
        if cuda_prebuilt {
            link_prebuilt("x86_64-unknown-linux-gnu-cuda13", &CUDA_LIBRARIES, true);
        } else {
            link_prebuilt("x86_64-unknown-linux-gnu", &CPU_LIBRARIES, false);
        }
        return;
    }
    println!("cargo:rerun-if-env-changed=NEMO_SPEECH_DIR");
    println!("cargo:rerun-if-env-changed=NEMO_SPEECH_SENTENCEPIECE_PREFIX");
    println!("cargo:rerun-if-env-changed=NEMO_SPEECH_ITN_PREFIX");
    println!("cargo:rerun-if-env-changed=CMAKE_GENERATOR");
    let backend = ["cuda", "metal", "vulkan"]
        .into_iter()
        .filter(|name| env::var_os(format!("CARGO_FEATURE_{}", name.to_uppercase())).is_some())
        .collect::<Vec<_>>();
    assert!(
        backend.len() <= 1,
        "enable only one of cuda, metal, or vulkan"
    );
    let backend = backend.first().copied().unwrap_or("cpu");
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../..").canonicalize().unwrap();
    println!(
        "cargo:rerun-if-changed={}",
        root.join("include/nemo_speech/asr.h").display()
    );
    println!("cargo:rerun-if-changed={}", root.join("VERSION").display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join("scripts/build_sentencepiece_static.sh").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        root.join("scripts/build_itn_deps.sh").display()
    );
    for path in [
        "CMakeLists.txt",
        "src",
        "include",
        "cmake",
        "kernels",
        "ggml",
        "ggml-patches",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let library_dir = if let Some(prefix) = env::var_os("NEMO_SPEECH_DIR") {
        let prefix = PathBuf::from(prefix);
        let header = prefix.join("include/nemo_speech/asr.h");
        assert!(
            header.is_file(),
            "NEMO_SPEECH_DIR must contain include/nemo_speech/asr.h"
        );
        [prefix.join("lib"), prefix.join("lib64"), prefix.join("bin")]
            .into_iter()
            .find(|dir| find_link_dir(dir).is_some())
            .expect("NEMO_SPEECH_DIR must contain the ASR C shared library in lib, lib64, or bin")
    } else {
        let ggml = root.join("ggml/CMakeLists.txt");
        assert!(
            ggml.is_file(),
            "ggml submodule is missing; run git submodule update --init ggml"
        );
        let source = out.join("native-source");
        if source.exists() {
            fs::remove_dir_all(&source).expect("remove previous native source copy");
        }
        fs::create_dir_all(&source).expect("create native source copy");
        for name in [
            "CMakeLists.txt",
            "VERSION",
            "LICENSE",
            "NOTICE",
            "THIRD_PARTY_NOTICES.md",
            "README.md",
            "CONTRIBUTING.md",
        ] {
            fs::copy(root.join(name), source.join(name))
                .unwrap_or_else(|e| panic!("copy {name}: {e}"));
        }
        for name in [
            "include",
            "src",
            "cmake",
            "kernels",
            "ggml-patches",
            "models",
            "docs",
            "config",
            "third_party/miniaudio",
        ] {
            copy_tree(&root.join(name), &source.join(name));
        }
        if backend == "cuda" || backend == "metal" {
            // Clone the pinned commit even if the checkout's submodule has
            // already been patched by scripts/configure.sh.
            run(Command::new("git")
                .arg("clone")
                .arg("--quiet")
                .arg("--local")
                .arg("--no-hardlinks")
                .arg(root.join("ggml"))
                .arg(source.join("ggml")));
            let mut patches = fs::read_dir(source.join("ggml-patches"))
                .expect("read ggml patches")
                .map(|e| e.unwrap().path())
                .filter(|p| p.extension().is_some_and(|e| e == "patch"))
                .collect::<Vec<_>>();
            patches.sort();
            assert!(!patches.is_empty(), "no ggml patches found");
            for patch in patches {
                run(Command::new("git")
                    .arg("apply")
                    .arg(&patch)
                    .current_dir(source.join("ggml")));
            }
        } else {
            copy_tree(&root.join("ggml"), &source.join("ggml"));
        }
        let build = out.join("native-build");
        let sentencepiece_prefix =
            if let Some(prefix) = env::var_os("NEMO_SPEECH_SENTENCEPIECE_PREFIX") {
                PathBuf::from(prefix)
            } else {
                // OUT_DIR differs between Cargo build-script fingerprints and
                // profiles. Keep the pinned dependency in a shared, target-
                // specific cache so tests and release builds work offline
                // after the first fetch.
                let target_root = out.ancestors().nth(4).expect("Cargo OUT_DIR layout");
                let target = env::var("TARGET").expect("Cargo TARGET");
                let deps = target_root.join("nemo-speech-deps").join(target);
                let prefix = deps.join("sentencepiece");
                let work = deps.join("sentencepiece-build");
                run(Command::new("bash")
                    .arg(root.join("scripts/build_sentencepiece_static.sh"))
                    .arg(work)
                    .env("PREFIX", &prefix));
                prefix
            };
        let sp_header = sentencepiece_prefix.join("include/sentencepiece_processor.h");
        assert!(
            sp_header.is_file(),
            "SentencePiece prefix is missing include/sentencepiece_processor.h: {}",
            sentencepiece_prefix.display()
        );
        let sp_archive = sentencepiece_prefix.join("lib/libsentencepiece.a");
        let sp_windows_lib = sentencepiece_prefix.join("lib/sentencepiece.lib");
        assert!(
            sp_archive.is_file() || sp_windows_lib.is_file(),
            "SentencePiece prefix is missing a static library in lib/: {}",
            sentencepiece_prefix.display()
        );
        let mut configure = Command::new("cmake");
        let norm = env::var_os("CARGO_FEATURE_NORM").is_some();
        if norm {
            assert_eq!(
                env::var("CARGO_CFG_TARGET_OS").as_deref(),
                Ok("linux"),
                "the Rust normalization feature currently supports Linux only"
            );
            let prefix = if let Some(prefix) = env::var_os("NEMO_SPEECH_ITN_PREFIX") {
                PathBuf::from(prefix)
            } else {
                let target_root = out.ancestors().nth(4).expect("Cargo OUT_DIR layout");
                let deps = target_root
                    .join("nemo-speech-deps")
                    .join(env::var("TARGET").unwrap());
                let prefix = deps.join("itn");
                if !prefix.join("include/sparrowhawk/normalizer.h").is_file() {
                    run(Command::new("bash")
                        .arg(root.join("scripts/build_itn_deps.sh"))
                        .arg(deps.join("itn-build"))
                        .env("PREFIX", &prefix)
                        .env("CC", "gcc-12")
                        .env("CXX", "g++-12"));
                }
                prefix
            };
            configure.arg(format!("-DNEMO_SPEECH_ITN_PREFIX={}", prefix.display()));
            // A changed prefix must not reuse CMake's library/header discoveries
            // from the previous Cargo build in this native-build directory.
            configure
                .arg("-USPARROWHAWK_*")
                .arg("-UOPENFST_*")
                .arg("-UFST_LIB")
                .arg("-UFSTFAR_LIB");
        }
        configure
            .arg("-S")
            .arg(&source)
            .arg("-B")
            .arg(&build)
            .arg("-DNEMO_SPEECH_BUILD_ASR=ON")
            .arg("-DNEMO_SPEECH_BUILD_DIAR=OFF")
            .arg("-DNEMO_SPEECH_BUILD_TTS=OFF")
            .arg("-DNEMO_SPEECH_BUILD_NMT=OFF")
            .arg("-DNEMO_SPEECH_BUILD_CLI=OFF")
            .arg("-DNEMO_SPEECH_BUILD_TESTS=OFF")
            .arg("-DNEMO_SPEECH_BUILD_EXAMPLES=OFF")
            .arg("-DGGML_CCACHE=OFF")
            .arg(format!(
                "-DNEMO_SPEECH_WITH_NORM={}",
                if norm { "ON" } else { "OFF" }
            ))
            .arg(format!(
                "-DSENTENCEPIECE_INCLUDE_DIR={}",
                sentencepiece_prefix.join("include").display()
            ))
            .arg(format!(
                "-DNEMO_SPEECH_GGML_PATCHED={}",
                if backend == "cuda" || backend == "metal" {
                    "ON"
                } else {
                    "OFF"
                }
            ));
        if sp_archive.is_file() {
            if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
                configure.arg(format!(
                    "-DSENTENCEPIECE_STATIC_LIB={}",
                    sp_archive.display()
                ));
            }
            configure.arg(format!("-DSENTENCEPIECE_LIB={}", sp_archive.display()));
        } else {
            configure.arg(format!("-DSENTENCEPIECE_LIB={}", sp_windows_lib.display()));
        }
        match backend {
            "cuda" => {
                configure.arg("-DGGML_CUDA=ON");
            }
            "metal" => {
                configure.arg("-DGGML_METAL=ON");
            }
            "vulkan" => {
                configure.arg("-DGGML_VULKAN=ON");
            }
            _ => {}
        }
        run(&mut configure);
        run(Command::new("cmake")
            .arg("--build")
            .arg(&build)
            .arg("--target")
            .arg("nemo_speech_asr_c")
            .arg("--parallel"));
        find_link_dir(&build).expect("CMake built no ASR C shared library")
    };
    println!("cargo:rustc-link-search=native={}", library_dir.display());
    println!("cargo:rustc-link-lib=dylib=nemo_speech_asr_c");
    println!("cargo:runtime_dir={}", library_dir.display());
}
