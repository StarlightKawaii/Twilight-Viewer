# Twilight Viewer

A photography-focused Second Life viewer in development for Apple Silicon Macs.
Derived from Aurora Viewer, which includes credited ports of Linden Lab and
other viewer code. This repository keeps a frozen upstream source revision
and a small, reviewable set of Twilight changes.

**Status:** private development build for Apple Silicon, version 0.1.4-dev.2.
Builds now run locally on the Mac, with the compiler and output on the external
drive. The state, script-import, navigation and audio unit checks passed locally.
The new UI, mouse behavior and live SL login still need manual testing. The
previous 0.1.3 render/map result does not prove this version's new behavior.
Not approved or certified by Linden Lab.

This software is not provided or supported by Linden Lab, the makers of Second Life.

## UI previews

Local dev.8 UI work: soft, seamless marble follows the chosen window colours.
The compass, nearby list and alert below use sample data. These are offline
component renders, not live-grid screenshots or FPS measurements. The source
snapshot on this branch may be older than this local preview.

![Soft marble interface with a compass, nearby people and a fae alert](docs/screenshots/ui-soft-marble-dev8.png)

The same neutral marble tile repeated 2×2, without lines hiding its joins:

<img src="docs/screenshots/marble-seamless-dev8.png" alt="White marble tile repeated twice in each direction" width="480" />

[View the previews and details](docs/SCREENSHOTS.md)

## Try the development build

Local build output goes to `/Volumes/TwilightBuild/Twilight-Viewer/dist/`.
Finished copies go in `/Volumes/UNTITLED/Twilight Viewer/Build-0.1.4-*`.
GitHub stores the source. Its workflows are manual only, so saving code does
not start a hosted build.

1. Open the finished build folder, or unzip its `macos-arm64.zip`.
2. Close an older running copy of Twilight Viewer.
3. Open the new `Twilight Viewer.app` yourself.

The download also contains matching source, SHA-256 checksums and binary
provenance. This is an ad-hoc signed test app, not Apple notarized. Live SL
login, bulk uploads and performance still need testing by the human.

Graphics has its own Settings section. Fae effects has its own section too.

## First-person HUD hotfix

Holding Alt now gives visible HUDs the normal pointer click before captured
weapon controls. Touch scripts, media buttons and mouse release share the
normal HUD path. Alt is consumed only for the free first-person HUD pointer;
world controls, build gestures and the existing RLVa checks stay in place.
Seven offline routing regressions use the actual HUD handler with inert
scene/media doubles. Live HUD behavior still needs a manual in-world check.

## Controls

| Control | Intended action |
| --- | --- |
| Mouse | Look around in first person |
| W / A / S / D | Normal simulator movement; A and D strafe in first person |
| Shift (hold) | Normal SL running while held; release to walk |
| C | Crouch on the ground; descend in flight |
| Space | Jump; ascend in flight. Page Up is the alternate binding |
| V | Switch between first-person and third-person views |
| B | Open Edit tools and free the pointer; press again to close and return |
| P | Open the existing photography workspace and free the pointer |
| Escape | Close the active page/chat, or open the separate Main Menu |
| Alt (hold) | Free the mouse temporarily; release to resume the same camera angle |
| M | Open or close the full world map |
| I | Open or close Inventory & Appearance; detached mode opens the movable inventory |
| Right-click | Open the existing menu for the object in your sights |
| Enter | Open chat; typing keeps control of the keys |

B and P appear in the normal shortcut preferences and can be rebound.
Settings > Camera and movement has a switch for starting in first person. The Pace control offers Small steps or Normal walk and shows measured horizontal speed.
Small steps keeps the simulator's native nudge controls active while walking; Shift uses normal running.
This is an experimental live-grid option, not a guaranteed metres-per-second cap.
It does not slow the camera or animation to imitate slower movement.

## Map favorites

M opens the full map with favorite landmarks listed in the side panel and
gold star pins. Landmark links work too. Selecting a favorite centers its
location once its permitted landmark data loads. Normal teleport and RLVa
checks apply. The alternative map layout also has a Favorites tab.

## Audio

Looping world ambience fades in and out gently, with distance changes smoothed
in audio time. Existing sound rays soften sounds blocked by walls, without adding an echo.
Normal prims, terrain and water add no reverb. In Build mode, Local sound surfaces
lets you mark selected prims as Glass, Stone, Metal or Wood, or turn them Off.
These hints stay in your local viewer settings; no object data is changed or sent
to other users. Only marked surfaces contribute reflections. Unmarked walls
still block sound rays, and cannot expose a reflector behind them. Reflections
use a quiet level and a decay capped at 0.8 seconds. The global Sound switch
can disable them. Visual gloss or PBR metalness does not turn them on. Headphone 3D audio remains available in Sound preferences. Voice,
parcel music controls, mute rules and source permissions keep their normal routing.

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

## Twilight interface

The central MMO workspace contains Inventory & Appearance, Map, People, Groups
and Places tabs. Each uses the same plum panels, silver borders, lavender
selection and original moon/willow trim, with ordinary readable labels.
The main pages float in the scene with space around them. Rounded silver
willow frames and curved plum buttons use original generated artwork. Button
end caps, frame corners and the central gem keep their shape as windows resize.
Native text, keyboard focus and clickable controls remain in use.
Five compact menus organize Explore, Create, Photo, Connect and Twilight tools.

Inventory & Appearance combines the real inventory on the left with a local
3D model of the avatar on the right. Rotate and zoom without changing the
world camera or avatar heading. Body, mesh, ordinary prim and sculpt attachment
models use already supplied geometry and textures; no export or extra inventory
permissions are added. The preview uses a stable pose and its own lighting.
Attachment lists sit beside matching body areas. They show actual attachment
points, including temporary attachments and HUDs in the shared count. SL's
38-attachment limit is shared across all points and includes HUDs; there is no
invented per-point limit. Body parts and clothing layers remain in Outfits and
layers with their normal wear, edit and detach permissions.

Separate Inventory gives the real inventory its own movable window for rezzing.
Combine with Appearance restores the shared page without resetting its searches,
filters or favorite folders. The display choice is saved with the UI layout.

Esc opens a separate Main Menu with Return to World, Quick Preferences, Settings,
Keyboard and mouse, About, Log out and Quit. SL keeps running. Holding Alt frees
the pointer. Chat and other open windows pause mouse look until they close.
The same camera angle is retained. Quick Prefs provides draw distance, main
volume, small walking steps, fae mist and local Environment choices, with a link
to saved environments and full Settings. Settings has clear categories for
Inventory, Maps and places, People, Groups and chat, Camera and movement,
Building, Photography, Sound and media, Privacy, Interface and System.

RLVa support and its settings remain. Camera/preview and environment locks,
inventory visibility, map and normal object/inventory permissions still apply.
No existing restriction is bypassed by the new workspace.

World loading uses moving curls of transparent silver/lavender mist and warm
leaf-shaped motes. Its local reveal lasts long enough to see the motion; network
asset loading is not delayed. Strength, off and Reduced Motion controls remain.
UI animations have a separate switch and start off.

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

For this Mac, the build disk image is `Twilight-Build.sparsebundle` in the
external Twilight Viewer folder. It mounts as `/Volumes/TwilightBuild`.
The isolated Rust installation is inside the project on that image:

```sh
cd /Volumes/TwilightBuild/Twilight-Viewer
PATH="$PWD/.tools/cargo/bin:$PATH" bash tools/build-macos.sh
```

The original upstream Git metadata is preserved beside the project, outside
the compiled source. The source-archive build uses Twilight's supplied version
tag. Local builds run no mouse-capturing screenshot checks automatically.
GitHub workflows remain available for a deliberate manual run. They do not
start on pushes. The app is ad-hoc signed for testing, not Apple notarized.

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

Enter opens the translucent chat panel. Esc hides it and preserves drafts. Nearby, IMs and Groups use the normal Second Life conversations and permissions. The minimap starts at the top right. M opens the world map; I opens inventory. Right-click while aiming opens the existing object menu. B opens the normal Build tools and frees the pointer for selecting, moving, rotating, resizing and editing permitted objects. B again restores your previous view. The first-person camera follows the avatar eye midpoint. Settings remain rebindable.

### M4 graphics repair

Version 0.1.2 outlines the generated Metal `shade_pbr` function to avoid an Apple compiler abort observed on M4 / macOS 27.2.1. PBR calculations and Metal math options are unchanged. The viewer also raises only its own soft file limit, within the system limit. Offline tests reject graphics errors and black scene captures.

With no menu open, Esc frees the pointer while keeping the first-person view. Esc from a clear screen again resumes mouse-look. An open chat or popup handles Esc first.

When chat is closed, its latest nearby messages stay in see-through bubbles at the lower left. Enter opens the complete tabbed chat and typing field. The corner feed keeps up to five wrapped text lines and follows the existing block and message rules. Its background uses the chat-console opacity control. Overhead avatar bubbles remain an optional, separate preference.

### Input update

The next update adds held-Shift running using the normal SL run controls, keeps C for crouch and Space for jump, and puts first/third-person view on V. F or Home toggles flight; holding Space alone no longer starts automatic flight. A/D strafe in both MMO views. Cursor capture locks before centering and drops the queued warp samples so menus preserve the camera direction. Graphics settings are preserved.
