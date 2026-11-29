# Twilight Viewer

A photography-focused Second Life viewer in development for Apple Silicon Macs.
Derived from Aurora Viewer, which includes credited ports of Linden Lab and
other viewer code. This repository keeps a frozen upstream source revision
and a small, reviewable set of Twilight changes.

**Status:** source implementation in progress. No Twilight binary has yet been
compiled, launched or validated. Not approved or certified by Linden Lab.

This software is not provided or supported by Linden Lab, the makers of Second Life.

## Controls

| Control | Intended action |
| --- | --- |
| Mouse | Look around in first person |
| W / A / S / D | Normal simulator movement; A and D strafe in first person |
| Space | Jump; Page Up is the second upward movement binding |
| B | Open Edit tools and free the pointer; press again to close and return |
| P | Open the existing photography workspace and free the pointer |
| Escape | Leave mouse-look or dismiss the active photo/menu layer |
| M | Toggle mouse-look using the existing camera action |
| Enter | Open chat; typing keeps control of the keys |

B and P appear in the normal shortcut preferences and can be rebound.
Preferences > Camera has a switch for starting in first person. Controls never
add movement speed, physics changes or new simulator commands.

## Photography

Retain the upstream photo viewfinder, lens controls, depth of field, local
lighting previews, camera presets, composition tools and user-provided .cube
filters. Creator LUT packs whose grant specifically names Aurora are omitted
from Twilight's executable pending clear permission for this fork. Existing
licenses and acknowledgments remain with the source.

## Inventory

Inventory tabs keep their own name search and type filters. Separate searches
are on by default. The Favourites tab is visible; right-click a folder and use
the normal Add to Favourites action to choose what appears there. Favourite
folders retain their contents. These use existing SL inventory features.

## Appearance

Twilight uses original moonlit forest login artwork and a matching
crescent/aperture icon. See [asset details](docs/ASSETS.md).

## Mac build

Requires an Apple Silicon Mac, macOS 13+, Xcode Command Line Tools, Git, Python 3
and the Rust version in upstream/rust-toolchain.toml. Rust is not installed by
the script. The viewer uses native Metal through wgpu.

To keep source, dependency downloads, compiler files and output on an external
drive, clone this repository there with submodules, then run:

```sh
./tools/build-macos.sh
```

Rust's build workspace needs a filesystem with Unix link support, such as
APFS. An exFAT drive can hold the project files and finished app archives;
use an APFS volume or APFS disk image on it for a local Rust build. Do not
reformat a drive containing files. The GitHub Mac build avoids this limitation.

The script works from the folder containing the repository, including paths
with spaces. Its cache, toolchain and temporary directories are under .tools
on the same drive. Leave at least 35 GiB free for a first build. It does not
replace any installed viewer, import passwords or launch a grid session.

GitHub Actions also builds on an Apple Silicon runner. A successful workflow
uploads a development .app archive and the matching complete patched source.
The app is ad-hoc signed for testing, not Apple notarized.

## Source and licensing

Upstream: https://github.com/Aurora-Viewer/Aurora-Viewer

Revision: e961b7df61c49552773f3bc209d7d80d92a0b16b (v0.9.13).

Twilight changes are GPL-3.0-or-later, as is the combined viewer. Original
copyright notices, NOTICE.md, THIRD-PARTY-LICENSES.md and asset-specific licenses
remain applicable. The build exports the exact patched source with the binary.
No Aurora wolf logo identifies Twilight. Internal crate names remain unchanged
to keep the upstream build and dependency graph intact.

See [development policy](docs/POLICY.md) and [privacy notice](docs/PRIVACY.md).
No public support service is offered for this private development build.
