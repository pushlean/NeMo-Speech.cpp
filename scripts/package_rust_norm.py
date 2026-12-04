# SPDX-License-Identifier: Apache-2.0
"""Shared packaging of the normalization runtime and its license notices."""
from pathlib import Path
import shutil
import subprocess


def package_norm(native_bin, prefix, library_dir, license_dir):
    prefix = Path(prefix)
    dynamic = subprocess.check_output(["readelf", "-d", str(native_bin / "libnemo_speech_asr.so")], text=True)
    normalizer = "libnemo_speech_text_normalization.so"
    if f"Shared library: [{normalizer}]" in dynamic:
        shutil.copyfile(native_bin / normalizer, library_dir / normalizer)
        dynamic = subprocess.check_output(["readelf", "-d", str(native_bin / normalizer)], text=True)
    else:
        (library_dir / normalizer).unlink(missing_ok=True)
    if "Shared library: [libsparrowhawk.so.0]" not in dynamic:
        raise RuntimeError("ASR library has no normalization support; build with NEMO_SPEECH_WITH_NORM=ON")
    for stem, soname in (("libfst", "libfst.so.26"), ("libfstfar", "libfstfar.so.26"),
                         ("libsparrowhawk", "libsparrowhawk.so.0")):
        if not (native_bin / soname).is_file():
            raise RuntimeError(f"missing normalization runtime {soname}; build with NEMO_SPEECH_WITH_NORM=ON")
        # Store each library once under its runtime SONAME, as with ggml.
        for old in library_dir.glob(f"{stem}.so*"):
            old.unlink()
        shutil.copyfile(native_bin / soname, library_dir / soname)
    # Remove build-prefix paths so packages load only their adjacent libraries.
    for artifact in library_dir.glob("*.so*"):
        if artifact.is_file() and ".part" not in artifact.name:
            rpath = subprocess.check_output(["patchelf", "--print-rpath", str(artifact)], text=True).strip()
            if rpath != "$ORIGIN":
                subprocess.run(["patchelf", "--set-rpath", "$ORIGIN", str(artifact)], check=True)
    licenses = prefix / "share/licenses/nemo-speech/third_party"
    for source, name in ((licenses / "openfst/COPYING", "openfst-COPYING"),
                         (licenses / "sparrowhawk/LICENSE", "sparrowhawk-LICENSE")):
        shutil.copyfile(source, license_dir / name)
