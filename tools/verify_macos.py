#!/usr/bin/env python3
"""Verify a local app, its ZIP and its exact matching source archive."""
import argparse
import hashlib
import json
from pathlib import Path
import plistlib
import subprocess
import tarfile
import tempfile
import zipfile

import prepare_source

ROOT = Path(__file__).resolve().parents[1]


def sha256(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path)
    args = parser.parse_args()
    lock = json.loads((ROOT / "upstream.lock.json").read_text())
    version = lock["twilight_version"]
    output = args.output_dir or ROOT / "dist" / version
    app = output / "Twilight Viewer.app"
    binary = app / "Contents/MacOS/twilight-viewer"
    identity = subprocess.check_output([str(binary), "--version"], text=True).strip()
    assert identity == f"Twilight Viewer {version}", identity
    assert subprocess.check_output(["lipo", "-archs", str(binary)], text=True).strip() == "arm64"
    subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    assert info["CFBundleIdentifier"] == "org.twilightviewer.TwilightViewer"
    assert info["CFBundleVersion"] == str(lock["twilight_build"])
    provenance = json.loads((app / "Contents/Resources/binary-provenance.json").read_text())
    assert provenance["version"] == version
    assert provenance["input_sha256"] == sha256(ROOT / "target/aarch64-apple-darwin/release/aurora-viewer")
    numeric = version.split("-")[0] + "." + str(lock["twilight_build"])
    # Query the actual compiled version library, rather than trusting a
    # packaging label. This exits without initializing the viewer or a grid.
    libraries = list((ROOT / "target/aarch64-apple-darwin/release").rglob("libaurora_version-*.rlib"))
    libraries = [p for p in libraries if not p.name.startswith("._")]
    assert libraries, "Compiled version library missing"
    library = max(libraries, key=lambda p: p.stat().st_mtime_ns)
    with tempfile.TemporaryDirectory(prefix="twilight-identity-check-", dir=ROOT / ".scratch") as folder:
        check = Path(folder) / "identity.rs"
        check.write_text("fn main() { assert_eq!(aurora_version::version(), " + json.dumps(version) + "); assert_eq!(aurora_version::login_version(), " + json.dumps(numeric) + "); }\n")
        executable = Path(folder) / "identity"
        subprocess.run([str(ROOT / ".tools/rust/bin/rustc"), "--edition=2024", "--target", "aarch64-apple-darwin", "-C", "lto=thin", str(check), "--extern", "aurora_version=" + str(library), "-o", str(executable)], check=True)
        subprocess.run([str(executable)], check=True)
    files = prepare_source.prepare(ROOT / "upstream")
    archives = [output / f"Twilight-Viewer-{version}-macos-arm64.zip", output / f"Twilight-Viewer-{version}-source.tar.gz"]
    with zipfile.ZipFile(archives[0]) as archive:
        assert archive.testzip() is None
        assert not any(any(p.startswith("._") for p in Path(name).parts) for name in archive.namelist())
        executable = "Twilight Viewer.app/Contents/MacOS/twilight-viewer"
        assert archive.getinfo(executable).external_attr >> 16 & 0o111
        assert hashlib.sha256(archive.read(executable)).hexdigest() == sha256(binary)
        with tempfile.TemporaryDirectory(prefix="twilight-zip-check-", dir=ROOT / ".scratch") as folder:
            archive.extractall(folder)
            extracted = Path(folder) / executable
            extracted.chmod(extracted.stat().st_mode | 0o111)
            subprocess.run(["codesign", "--verify", "--strict", str(Path(folder) / app.name)], check=True)
    with tarfile.open(archives[1], "r:gz") as archive:
        members = archive.getmembers()
        assert not any(any(p.startswith("._") for p in Path(m.name).parts) for m in members)
        source_checked = 0
        for member in members:
            if member.isfile():
                rel = Path(member.name).relative_to("Twilight-Viewer")
                local = ROOT / rel
                assert local.is_file(), f"Missing matching source file: {rel}"
                archived_hash = hashlib.sha256(archive.extractfile(member).read()).hexdigest()
                assert archived_hash == sha256(local), f"Source archive differs: {rel}"
                source_checked += 1
        for path, expected in files.items():
            member = archive.extractfile("Twilight-Viewer/upstream/" + path)
            assert hashlib.sha256(member.read()).hexdigest() == expected, path
    hashes = {p.name: sha256(p) for p in archives}
    (output / "SHA256SUMS.txt").write_text("".join(f"{value}  {name}\n" for name, value in hashes.items()))
    report = {
        "version": version, "architecture": "arm64", "github_compute": False,
        "login_channel": "Twilight Viewer", "login_version": numeric,
        "codesign_verified": True, "zip_extracted_signature_verified": True,
        "archives_exclude_appledouble": True, "prepared_files_verified": len(files),
        "source_archive_files_compared": source_checked,
        "source_patch_sha256": prepare_source.patch_digest(),
        "app_binary_sha256": sha256(binary), "archives": hashes,
        "live_sl_tested": False,
    }
    (output / "VERIFICATION.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Verified {identity}: signature, extracted ZIP signature, {len(files)} patched files and {source_checked} source archive files.")


if __name__ == "__main__":
    main()
