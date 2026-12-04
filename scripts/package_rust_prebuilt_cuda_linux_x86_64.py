#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Refresh the Rust Linux x86_64 CUDA 13 binary bundle from a completed CMake build."""

import argparse
import hashlib
from pathlib import Path
import shutil
import subprocess
from package_rust_norm import package_norm

LIBRARIES = (
    "libnemo_speech_asr_c.so.2",
    "libnemo_speech_asr.so",
    "libnemo_speech_speechlm.so",
    "libllama.so.0",
    "libllama-common.so.0",
    "libggml.so.0",
    "libggml-base.so.0",
    "libggml-cpu.so.0",
    "libggml-cuda.so.0",
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("native_bin", type=Path, help="CMake output bin/ directory")
    parser.add_argument("sentencepiece_prefix", type=Path, help="prefix used for the native build")
    parser.add_argument("--itn-prefix", type=Path, help="pinned normalization dependency prefix")
    args = parser.parse_args()
    repo = Path(__file__).resolve().parent.parent
    dest = repo / "bindings/rust/sys/prebuilt/x86_64-unknown-linux-gnu-cuda13"
    lib_dir = dest / "lib"
    license_dir = dest / "licenses"
    lib_dir.mkdir(parents=True, exist_ok=True)
    license_dir.mkdir(parents=True, exist_ok=True)
    for name in LIBRARIES:
        src = args.native_bin / name
        if not src.is_file():
            parser.error(f"missing native library: {src}")
        elf = subprocess.check_output(["readelf", "-h", str(src)], text=True)
        if "Machine:                           Advanced Micro Devices X86-64" not in elf:
            parser.error(f"not a Linux x86_64 library: {src}")
        dynamic = subprocess.check_output(["readelf", "-d", str(src)], text=True)
        needs_bundle = any(f"Shared library: [{dependency}]" in dynamic for dependency in (
            "libnemo_speech_asr.so",
    "libnemo_speech_speechlm.so",
    "libllama.so.0",
    "libllama-common.so.0", "libggml.so.0", "libggml-base.so.0", "libggml-cpu.so.0", "libggml-cuda.so.0"
        ))
        if needs_bundle and ("RUNPATH" not in dynamic or "$ORIGIN" not in dynamic):
            parser.error(f"library must resolve bundled dependencies using $ORIGIN: {src}")
        if name == "libggml-cuda.so.0":
            for dependency in ("libcudart.so.13", "libcublas.so.13", "libcuda.so.1"):
                if f"Shared library: [{dependency}]" not in dynamic:
                    parser.error(f"CUDA backend does not dynamically link {dependency}: {src}")
        if name == "libggml-cuda.so.0":
            (lib_dir / name).unlink(missing_ok=True)
            for pattern in (f"{name}.part*", f"{name}.*.part*"):
                for old in lib_dir.glob(pattern):
                    old.unlink()
            with src.open("rb") as source:
                index = 0
                while chunk := source.read(64 * 1024 * 1024):
                    (lib_dir / f"{name}.part{index:02}").write_bytes(chunk)
                    index += 1
        else:
            shutil.copyfile(src, lib_dir / name)
    for old in lib_dir.glob("libggml*.so.0.*"):
        if ".part" not in old.name:
            old.unlink()
    (lib_dir / "libnemo_speech_asr_c.so.1").unlink(missing_ok=True)
    notices = {
        repo / "LICENSE": "NeMo-Speech-LICENSE",
        repo / "NOTICE": "NeMo-Speech-NOTICE",
        repo / "THIRD_PARTY_NOTICES.md": "NeMo-Speech-THIRD_PARTY_NOTICES.md",
        repo / "llama.cpp/LICENSE": "ggml-LICENSE",
    }
    sp_licenses = args.sentencepiece_prefix / "share/licenses/nemo-speech/third_party/sentencepiece"
    for name in ("LICENSE", "absl-LICENSE", "protobuf-lite-LICENSE", "darts-clone-LICENSE"):
        notices[sp_licenses / name] = f"sentencepiece-{name}"
    for src, name in notices.items():
        if not src.is_file():
            parser.error(f"missing license: {src}")
        shutil.copyfile(src, license_dir / name)
    package_norm(args.native_bin, args.itn_prefix or repo / ".deps/itn", lib_dir, license_dir)
    with (dest / "SHA256SUMS").open("w") as manifest:
        for path in sorted((*lib_dir.iterdir(), *license_dir.iterdir())):
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            manifest.write(f"{digest}  {path.relative_to(dest)}\n")
    print(f"Packaged {len(LIBRARIES)} native libraries in {dest}")


if __name__ == "__main__":
    main()
