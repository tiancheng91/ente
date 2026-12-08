"""Build, package and smoke-test the native headless CLI on a release runner."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import zipfile

root = Path(__file__).resolve().parents[2]
rust = root / "rust"
platform, arch = os.environ["PLATFORM"], os.environ["ARCH"]
windows = platform == "windows"
name = f"ente-headless-cli-{platform}-{arch}"
binary = "ente.exe" if windows else "ente"
out = root / "out"
out.mkdir(exist_ok=True)

subprocess.run(["node", "desktop/scripts/ort.js"], cwd=root, check=True)
runtime = root / "desktop/node_modules/.cache/ente-onnxruntime" / arch
library = {"macos": "libonnxruntime.1.31.0.dylib", "linux": "libonnxruntime.so.1.31.0",
           "windows": "onnxruntime.dll"}[platform]
env = {**os.environ, "ENTE_BUILD_ONNXRUNTIME_LIBRARY": str(runtime / library)}
if windows:
    env["OPENSSL_SRC_PERL"] = "C:/Strawberry/perl/bin/perl.exe"
subprocess.run(["cargo", "build", "--locked", "--release", "-p", "ente-cli",
                "--features", "embedded-ort"], cwd=rust, env=env, check=True)

license_name = "LICENSES.txt" if (platform, arch) == ("macos", "arm64") else f"LICENSES-{platform}-{arch}.txt"
(out / license_name).write_bytes(b"\n".join(p.read_bytes() for p in
    [root / "LICENSE", runtime / "ONNXRUNTIME-LICENSE", runtime / "ThirdPartyNotices.txt"]))
if platform == "macos" and arch == "arm64":
    shutil.copy2(rust / "scripts/install-headless-launchagent.sh", out)
source = rust / "target/release" / binary
with tempfile.TemporaryDirectory() as tmp:
    if windows:
        with zipfile.ZipFile(out / (name + ".zip"), "w", zipfile.ZIP_DEFLATED) as archive:
            archive.write(source, binary)
        with zipfile.ZipFile(out / (name + ".zip")) as archive:
            archive.extractall(tmp)
    else:
        with tarfile.open(out / (name + ".tar.gz"), "w:gz") as archive:
            archive.add(source, arcname=binary)
        with tarfile.open(out / (name + ".tar.gz")) as archive:
            archive.extractall(tmp, filter="data")
    cli = Path(tmp) / binary
    env.pop("ENTE_ONNXRUNTIME_LIBRARY", None)
    for cmd in ["index", "daemon", "status"]:
        subprocess.run([cli, "photos", "ml", cmd, "--help"], env=env, check=True)
    for flags in [[], ["--offline"]]:
        result = subprocess.check_output([cli, "photos", "ml", "analyze-local",
            root / "infra/ml/playground/data/singapore.jpg", *flags], env=env)
        report = json.loads(result)
        assert report["clip_dimensions"] == 512 and report["face_count"] >= 0, report
        if platform == "macos" and arch == "arm64":
            assert report["used_coreml"], report
