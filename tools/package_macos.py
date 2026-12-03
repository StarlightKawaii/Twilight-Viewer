#!/usr/bin/env python3
"""Bundle the compiled Mac viewer and matching source without installing it."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import plistlib
import shutil
import subprocess
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--output-dir", type=Path, help="New output folder; defaults to dist/<version>")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    source = ROOT / "upstream"
    lock = json.loads((ROOT / "upstream.lock.json").read_text())
    version = lock["twilight_version"]
    build_number = str(lock["twilight_build"])
    if (source / "crates/aurora-version/twilight-build.txt").read_text().strip() != build_number:
        raise SystemExit("Release build number differs from the source")
    # Executes --version only. The upstream command exits before graphics,
    # account, network or log initialization.
    actual = subprocess.check_output([str(binary), "--version"], text=True).strip()
    if actual != f"Twilight Viewer {version}":
        raise SystemExit(f"Unexpected compiled identity: {actual!r}")
    architectures = subprocess.check_output(["lipo", "-archs", str(binary)], text=True).strip().split()
    if "arm64" not in architectures:
        raise SystemExit(f"Expected an arm64 binary, got {architectures}")
    output = args.output_dir or ROOT / "dist" / version
    app = output / "Twilight Viewer.app"
    if app.exists():
        raise SystemExit("Output app already exists. Move it aside before packaging; nothing overwritten.")
    contents = app / "Contents"
    macos = contents / "MacOS"
    resources = contents / "Resources"
    macos.mkdir(parents=True)
    resources.mkdir()
    target = macos / "twilight-viewer"
    # Copy file contents without macOS extended attributes: on exFAT those
    # attributes become executable-looking AppleDouble siblings in MacOS/.
    shutil.copyfile(binary, target)
    target.chmod(0o755)
    def sha256(path: Path) -> str:
        value = hashlib.sha256()
        with path.open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                value.update(chunk)
        return value.hexdigest()
    input_sha = sha256(binary)
    if sha256(target) != input_sha:
        raise SystemExit("Copied executable differs before signing")
    (resources / "binary-provenance.json").write_text(json.dumps({
        "version": version, "input_sha256": input_sha,
        "note": "Executable copied unchanged before the app's ad-hoc signature was applied.",
    }, indent=2) + "\n")
    plist = {
        "CFBundleDevelopmentRegion": "en",
        "CFBundleName": "Twilight Viewer",
        "CFBundleDisplayName": "Twilight Viewer",
        "CFBundleExecutable": "twilight-viewer",
        "CFBundleIdentifier": "org.twilightviewer.TwilightViewer",
        "CFBundleIconFile": "Twilight",
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version.split("-")[0],
        "CFBundleVersion": build_number,
        "LSMinimumSystemVersion": "13.0",
        "LSApplicationCategoryType": "public.app-category.games",
        "LSSupportsGameMode": True,
        "GCSupportsGameMode": True,
        "NSHighResolutionCapable": True,
        "NSPrincipalClass": "NSApplication",
        "NSMicrophoneUsageDescription": "Twilight Viewer uses the microphone for voice chat in Second Life.",
    }
    (contents / "Info.plist").write_bytes(plistlib.dumps(plist))
    (contents / "PkgInfo").write_bytes(b"APPL????")
    shutil.copyfile(source / "assets/branding/twilight.icns", resources / "Twilight.icns")
    for name in ["LICENSE", "NOTICE.md", "THIRD-PARTY-LICENSES.md"]:
        shutil.copyfile(source / name, resources / name)
    # Carry asset-specific grants with the app as well as its source archive.
    # Preserve relative paths so links in the upstream NOTICE still work.
    notices = resources / "upstream-notices"
    for path in sorted(source.rglob("*")):
        if not path.is_file() or path.is_symlink() or path.name.startswith("._"):
            continue
        rel = path.relative_to(source)
        if any(part in {".git", "target", ".scratch"} for part in rel.parts):
            continue
        upper = path.name.upper()
        license_file = any(word in upper for word in ["LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"])
        asset_readme = upper.startswith("README") and "assets" in rel.parts
        if license_file or asset_readme:
            dest = notices / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, dest)
    shutil.copyfile(ROOT / "README.md", resources / "README.md")
    shutil.copytree(ROOT / "docs", resources / "docs", copy_function=shutil.copyfile, ignore=shutil.ignore_patterns("._*"))
    emoji = resources / "assets/emoji"
    emoji.mkdir(parents=True)
    shutil.copyfile(source / "assets/emoji/LICENSE-OFL.txt", emoji / "LICENSE-OFL.txt")
    dictionaries = resources / "assets/dictionaries"
    dictionaries.mkdir(parents=True)
    bundled = source / "crates/aurora-viewer/assets/dictionaries"
    shutil.copyfile(bundled / "README.md", dictionaries / "README.md")
    for notice in sorted(bundled.glob("*/LICENSE.txt")):
        shutil.copyfile(notice, dictionaries / f"{notice.parent.name}-LICENSE.txt")
    (resources / "aurora-install.json").write_text(json.dumps({"schema": 1, "version": version}) + "\n")
    for helper in app.rglob("._*"):
        if helper.is_file() and not helper.is_symlink():
            with helper.open("rb") as stream:
                apple_double = stream.read(4) == b"\x00\x05\x16\x07"
            if apple_double:
                helper.unlink()
    subprocess.run(["plutil", "-lint", str(contents / "Info.plist")], check=True)
    subprocess.run(["codesign", "--force", "--sign", "-", str(app)], check=True)
    subprocess.run(["codesign", "--verify", "--strict", str(app)], check=True)
    write_archives(app, version)
    print(f"Packaged {app}")


def write_archives(app: Path, version: str) -> None:
    # Standard ZIP permissions retain the executable bit. Filesystem sidecars
    # are not app resources and must not become unsigned siblings of the binary.
    app_archive = app.parent / f"Twilight-Viewer-{version}-macos-arm64.zip"
    with zipfile.ZipFile(app_archive, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.write(app, app.name + "/")
        for path in sorted(app.rglob("*")):
            rel = path.relative_to(app)
            if any(part.startswith("._") for part in rel.parts):
                continue
            archive.write(path, (Path(app.name) / rel).as_posix())
    # Preserve the complete exact patched viewer source, notices, lock file
    # and Twilight build tooling. Dependency sources retain their own licenses.
    source_archive = app.parent / f"Twilight-Viewer-{version}-source.tar.gz"
    excluded = {".git", "target", ".tools", ".build", ".scratch", "dist", "__pycache__", "test-output"}
    def exclude(info: tarfile.TarInfo) -> tarfile.TarInfo | None:
        path = Path(info.name)
        creator_lut = "photo-luts" in path.parts and path.suffix == ".bin"
        return None if creator_lut or any(part in excluded or part.startswith("._") for part in path.parts) else info
    with tarfile.open(source_archive, "w:gz") as archive:
        source_entries = {"LICENSE", "README.md", "upstream.lock.json", ".gitmodules", ".gitignore", ".github", "assets", "docs", "overlay", "tests", "tools", "upstream"}
        for path in sorted(ROOT.iterdir()):
            if path.name in source_entries:
                archive.add(path, arcname=f"Twilight-Viewer/{path.name}", filter=exclude)


if __name__ == "__main__":
    main()
