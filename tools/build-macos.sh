#!/bin/bash
set -euo pipefail

task_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$task_root"
if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 ]]; then
    echo 'This build targets an Apple Silicon Mac.' >&2
    exit 1
fi
for task_tool in git python3 rustup cargo xcrun; do
    if ! command -v "$task_tool" >/dev/null; then
        echo "Missing $task_tool. Install the official developer tool before building." >&2
        exit 1
    fi
done
task_free_kb="$(df -Pk "$task_root" | awk 'END {print $4}')"
if [[ "$task_free_kb" -lt 36700160 ]]; then
    echo 'Please leave at least 35 GiB free on the build drive.' >&2
    exit 1
fi

# Toolchain, downloaded crates, compiler output and temporary files stay
# beside the source. No changes to global Rust, installed viewers or caches.
export CARGO_HOME="$task_root/.tools/cargo"
export RUSTUP_HOME="$task_root/.tools/rustup"
export TMPDIR="$task_root/.tools/tmp"
export CARGO_TARGET_DIR="$task_root/target"
export MACOSX_DEPLOYMENT_TARGET=13.0
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
task_version="$(python3 -c 'import json; print(json.load(open("upstream.lock.json"))["twilight_version"])')"
export AURORA_VERSION_TAG="v$task_version"
mkdir -p "$CARGO_HOME" "$RUSTUP_HOME" "$TMPDIR" "$task_root/dist" "$task_root/test-output"

if [[ -d .git || -f .git ]]; then
    git submodule update --init --depth 1 upstream
elif [[ ! -f upstream/.twilight-patched.json ]]; then
    echo 'Use a Git checkout with submodules, or the complete patched source archive.' >&2
    exit 1
fi
# Install from the pinned upstream toolchain before preparing dependency sources.
(cd upstream && rustup toolchain install --profile minimal --no-self-update && rustup target add aarch64-apple-darwin)
# Verify the untouched checkout before adding the exact vendored GPU source.
if [[ ! -f upstream/.twilight-patched.json ]]; then
    git -C upstream diff --exit-code --quiet
fi
python3 tools/prepare_source.py upstream
(cd upstream && python3 ../tools/vendor_wgpu.py . "$CARGO_HOME")
cd upstream
rustc --test "$task_root/overlay/twilight_state.rs" -o "$task_root/test-output/twilight-state-tests"
"$task_root/test-output/twilight-state-tests"
rustc --test "$task_root/overlay/script_files.rs" -o "$task_root/test-output/twilight-script-file-tests"
"$task_root/test-output/twilight-script-file-tests"
rustc --test "$task_root/overlay/acoustics.rs" -o "$task_root/test-output/twilight-acoustics-tests"
"$task_root/test-output/twilight-acoustics-tests"
rustc --test "$task_root/overlay/navigation_model.rs" -o "$task_root/test-output/twilight-navigation-tests"
"$task_root/test-output/twilight-navigation-tests"
rustc --edition=2024 --test "$task_root/tests/hud_pointer_harness.rs" -o "$task_root/test-output/twilight-hud-pointer-tests"
"$task_root/test-output/twilight-hud-pointer-tests"
cargo test --release --locked -p aurora-audio --lib
cargo build --release --locked --target aarch64-apple-darwin -p aurora-viewer
cd "$task_root"
python3 tools/package_macos.py --binary target/aarch64-apple-darwin/release/aurora-viewer
echo "Built $task_root/dist/Twilight Viewer.app"
