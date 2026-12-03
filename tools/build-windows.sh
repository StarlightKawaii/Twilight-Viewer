#!/bin/bash
# Build Windows x64 locally on the Mac with the already installed cross tools.
set -euo pipefail
task_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$task_root"
task_llvm="$task_root/.tools/downloads/llvm-mingw-20261117-ucrt-macos-universal/bin"
task_target=x86_64-pc-windows-gnullvm
if [[ ! -x "$task_llvm/x86_64-w64-mingw32-clang" || ! -d "$task_root/.tools/rust/lib/rustlib/$task_target/lib" ]]; then
    echo 'The project-local Windows compiler and Rust standard library are required.' >&2
    exit 1
fi
export PATH="$task_llvm:$task_root/.tools/rust/bin:$task_root/.tools/cargo/bin:$PATH"
export CARGO_HOME="$task_root/.tools/cargo"
export RUSTUP_HOME="$task_root/.tools/rustup"
export TMPDIR="$task_root/.tools/tmp"
export MACOSX_DEPLOYMENT_TARGET=13.0
# Cargo gives each target its own directory; share the existing host macro cache.
export CARGO_TARGET_DIR="$task_root/target"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_NET_OFFLINE=true
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER="$task_llvm/x86_64-w64-mingw32-clang"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_RUSTFLAGS='-C link-arg=-static'
export CC_x86_64_pc_windows_gnullvm="$task_llvm/x86_64-w64-mingw32-clang"
export CXX_x86_64_pc_windows_gnullvm="$task_llvm/x86_64-w64-mingw32-clang++"
export AR_x86_64_pc_windows_gnullvm="$task_llvm/llvm-ar"
export CXXSTDLIB_x86_64_pc_windows_gnullvm=c++
export WINDRES="$task_llvm/llvm-windres"
export AR="$task_llvm/llvm-ar"
export AWS_LC_SYS_PREBUILT_NASM=1
task_version="$(python3 -c 'import json;print(json.load(open("upstream.lock.json"))["twilight_version"])')"
export AURORA_VERSION_TAG="v$task_version"
python3 tools/prepare_source.py upstream
mkdir -p "$TMPDIR" "$task_root/test-output"
cd upstream
cargo build --release --locked --offline --target "$task_target" -p aurora-viewer 2>&1 | tee "$task_root/test-output/windows-compile.log"
