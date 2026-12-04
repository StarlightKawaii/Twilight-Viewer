# Source and contributions

Twilight Viewer is a development project based on Aurora Viewer. The combined
viewer and Twilight changes are distributed under GPL-3.0-or-later, with the
original component licences and credits retained.

## Source for a downloaded build

Each [release](https://github.com/StarlightKawaii/Twilight-Viewer/releases) includes an
explicitly named **Twilight-Viewer-<version>-source.tar.gz** archive. Use that
archive for the complete patched source corresponding to its binary download.
The automatically generated GitHub source ZIP follows the tag's repository
snapshot and is not the complete prepared build-source archive.

The repository contains Twilight's patch recipes and overlays, with the upstream
revision pinned in `upstream.lock.json`. A Git checkout also needs its upstream
submodule. The named release source archive already includes the prepared
viewer source and bundled dependency changes; use it for that exact download.

## Building and changes

Use the toolchain pinned by the selected source archive and its included build
scripts. Mac builds require Apple developer command-line tools and an Apple
Silicon host. The Windows cross-build uses the project's Windows Rust target
and LLVM-MinGW tools. Compiler and dependency downloads are separate from the
end-user app requirements.

Keep native permission checks, TLS validation, viewer identity and required
viewer statistics intact. Preserve source/asset notices when modifying or
redistributing the code. Review the [policy notes](POLICY.md) before distributing
a modified viewer.

For ordinary installation, use the [running guide](RUNNING.md); no compiler is
needed to open a downloaded package.
