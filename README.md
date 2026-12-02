# Twilight Viewer

An MMO-inspired Second Life viewer with a soft fae style for exploring,
socialising, photography and creating.

Twilight Viewer is currently in development for Apple Silicon Macs and Windows
x64 PCs. The Windows version is an early test build. Features and in-world
performance are still being tested.

## Features

- Photography tools with camera, lighting and composition controls.
- Inventory, appearance and building tools.
- Customisable interface colours and transparency.
- Graphics options to balance appearance and performance.
- Chat, voice, maps and the usual Second Life viewer tools.

## GPU safety and performance

- **Hardware-based limits:** Checks graphics memory and system RAM, then limits costly modes before settings reach the renderer. Saved presets and photo mode use the same checks.
- **Memory headroom:** Caps texture budgets, shadows, reflections, anti-aliasing, draw distance and fully rendered avatars to leave room for other graphics work.
- **Asset checks:** Rejects invalid or oversized meshes and textures before GPU upload. Flagged items can be reviewed with available names, owner/creator details and a reason.
- **Optional Auto Graphics:** Uses texture-memory and mesh-size estimates to reduce the heaviest scene or avatar load first. Textures are reduced before selected mesh detail, keeping general scene detail high.
- **Crowd controls:** Can show selected avatars as fae mist while they dance, with an option to keep friends fully visible. At very low FPS, their local animation can pause until performance improves.
- **Lighter defaults:** Twilight Visual Effects starts off to avoid extra rendering work. Fae mist keeps its separate default-on setting.
- **Safe recovery:** A graphics-device error switches to conservative settings and retains an advanced-mode lock. Repeated failures stop the recovery loop.

These safeguards aim to reduce graphics overload, crashes and stalls. They
cannot prevent every driver or operating-system freeze. Hardware testing is ongoing.

## Second Life rules and privacy

Twilight's changes are designed to respect the [Second Life terms](https://lindenlab.com/legal/second-life-terms-and-conditions),
[Third-Party Viewer Policy](https://secondlife.com/corporate/third-party-viewers)
and [Community Standards](https://lindenlab.com/legal/community-standards).
The reviewed protections include:

- **Creator rights:** Object exports keep component-by-component ownership and creator checks, including large prims. Copy, modify and transfer permissions remain in use.
- **Protected information:** Asset-preview and report tools recheck access and keep restricted asset IDs hidden.
- **Local visual changes:** Menus, fae mist and automatic graphics relief change local drawing while leaving shared object data, creator/owner fields and world physics alone.
- **Login security:** Linden Lab logins require HTTPS and certificate checks, and block redirects to outside hosts. Optional remembered login secrets use the computer's secure credential store.
- **Terms acceptance:** Keeps Second Life's terms-acceptance steps during login.
- **Accurate identity:** Login and About identify Twilight and its own build version. Required viewer statistics keep their normal Second Life reporting paths.
- **User-controlled reports:** GPU asset reports open for review; the user decides whether to send them.
- **Source and credits:** Release downloads include matching build source and bundled licence notices.

Full compliance review and in-world testing are still in progress. See the
[privacy notice](docs/PRIVACY.md) for data handling and optional services.
This remains a private development project; no public support service is offered.

## Downloads

Choose the ZIP for your computer:

| Computer | Download |
| --- | --- |
| Mac (Apple Silicon) | [Download Mac ZIP — dev.15](https://github.com/annawolf8a/Twilight-Viewer/releases/download/v0.1.4-dev.15/Twilight-Viewer-0.1.4-dev.15-macos-arm64.zip) |
| Windows (64-bit x64) | [Download Windows ZIP — dev.16](https://github.com/annawolf8a/Twilight-Viewer/releases/download/v0.1.4-dev.16/Twilight-Viewer-0.1.4-dev.16-windows-x64.zip) |

Extract the ZIP before opening the viewer. These are development test builds.
Windows launch and graphics testing is still pending.

[All releases, matching source and checksums](https://github.com/annawolf8a/Twilight-Viewer/releases).

## Second Life rules testing

Use the [manual Second Life rules checklist](docs/MAC-TEST-CHECKLIST.md) for
checks that need a live login or another resident's observations. It covers
permissions, privacy and shared-world behavior, with an expected result for each test.

## About the project

Twilight Viewer is based on [Aurora Viewer](https://github.com/Aurora-Viewer/Aurora-Viewer).
Original contributor credits and licence notices are retained. Twilight changes
and the combined viewer are licensed under GPL-3.0-or-later.

See the [development guide](docs/DEVELOPMENT.md) for developer information and
the [privacy notice](docs/PRIVACY.md) for information about data handling.

This software is not provided or supported by Linden Lab, the makers of Second Life.
