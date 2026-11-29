# Twilight Viewer

A photography-focused Second Life viewer in development for Apple Silicon Macs.
Derived from Aurora Viewer, which includes credited ports of Linden Lab and
other viewer code. This repository keeps a frozen upstream source revision
and a small, reviewable set of Twilight changes.

**Status:** private development build for Apple Silicon, version 0.1.2-dev.1.
The build checks scene pixels and graphics errors, including the M4 black-screen failure.
Live SL behavior is still unverified. Not approved or certified by Linden Lab.

This software is not provided or supported by Linden Lab, the makers of Second Life.

## Try the development build

[Twilight Viewer 0.1.2-dev.1 Mac build and tests](https://github.com/annawolf8a/Twilight-Viewer/actions/runs/46311835626).
Sign into the GitHub account that owns this private repository.

1. Unzip the downloaded artifact.
2. Unzip the `macos-arm64.zip` inside it to get `Twilight Viewer.app`.
3. Move the app to your chosen folder and open it yourself.

The download also contains matching source, SHA-256 checksums and binary
provenance. This is an ad-hoc signed test app, not Apple notarized. Live SL
login, bulk uploads and performance still need testing by the human.
The Actions download is retained until December 13, 2026.

## Controls

| Control | Intended action |
| --- | --- |
| Mouse | Look around in first person |
| W / A / S / D | Normal simulator movement; A and D strafe in first person |
| Space | Jump; Page Up is the second upward movement binding |
| B | Open Edit tools and free the pointer; press again to close and return |
| P | Open the existing photography workspace and free the pointer |
| Escape | Close the active chat/menu; from a clear first-person view, toggle the free pointer |
| M | Open or close the full world map |
| I | Open or close inventory |
| Right-click | Open the existing menu for the object in your sights |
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

Use **Bulk script import** at the top of Inventory to choose many local .lsl
files or a folder. Select a destination inventory folder, then press Import.
The queue creates new scripts one at a time, shows each result and lets you
cancel pending files. An unconfirmed upload stops the queue so it cannot
silently create duplicate copies. Files must use UTF-8 text. Scripts are not
run in the world by the importer.

Use **Asset Workspace** beside it to inspect local meshes, textures and
materials. The existing 3D preview supports orbiting, panning and zooming.
Local previews do not upload the asset. Applying a preview to a world object
or placing a prim is a separate action with the normal permissions. Previewing
an arbitrary inventory object before rez is limited to the asset data SL
legitimately supplies; protected contents are never extracted.

## Appearance

Twilight uses original moonlit forest login artwork and a matching
crescent/aperture icon. See [asset details](docs/ASSETS.md).

Loading objects use soft lavender and silver fae mist with sparse warm lights.
The effect is see-through and fades into the arriving texture. Preferences >
Camera contains its strength and enable controls. Reduced motion disables it.
This changes only local rendering; no effect data is written into shared assets.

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

### MMO interface

Enter opens the translucent chat panel. Esc hides it and preserves drafts. Nearby, IMs and Groups use the normal Second Life conversations and permissions. The minimap starts at the top right. M opens the world map; I opens inventory. Right-click while aiming opens the existing object menu. B opens the normal Build tools and frees the pointer for selecting, moving, rotating, resizing and editing permitted objects. B again returns to first-person controls. The first-person camera follows the avatar eye midpoint. Settings remain rebindable.

### M4 graphics repair

Version 0.1.2 outlines the generated Metal `shade_pbr` function to avoid an Apple compiler abort observed on M4 / macOS 27.2.1. PBR calculations and Metal math options are unchanged. The viewer also raises only its own soft file limit, within the system limit. Offline tests reject graphics errors and black scene captures.

With no menu open, Esc frees the pointer while keeping the first-person view. Esc from a clear screen again resumes mouse-look. An open chat or popup handles Esc first.

Nearby avatar speech appears in 45%-opaque bubbles while the chat panel is closed. The bubbles keep the normal 24-second lifetime and fade out over their final three seconds. IMs and group messages remain private conversations. Preferences > Chat keeps the bubble switch and opacity control.
