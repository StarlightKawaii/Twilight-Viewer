# Twilight Viewer

<img src="https://raw.githubusercontent.com/StarlightKawaii/Twilight-Viewer/v0.1.4/assets/twilight-icon.png" alt="Twilight’s moon and faerie moth" width="112" height="112">

An MMO-inspired Second Life viewer with a soft fae style for exploring,
socialising, photography and creating. Built to follow Second Life's Terms of
Service, Third-Party Viewer Policy and Community Standards.

Twilight Viewer 0.1.4 is available for Apple Silicon Macs and Windows x64 PCs.
In-world performance depends on the scene and your hardware.

## Built with safety in mind

Twilight includes protections for your account, privacy and graphics hardware:

- **Protected login:** Second Life sign-ins use encrypted HTTPS connections and server-certificate checks.
- **Secure saved logins:** When you choose to remember your login, secrets use your computer's secure credential store.
- **Graphics safeguards:** Hardware-based limits and checks for invalid or oversized textures and meshes help reduce graphics overload.
- **Downloads you can check:** Each release includes matching source, licence notices and SHA-256 checksums to verify your copy.
- **Reports you control:** Review logs and asset reports before choosing to share them.

The Mac build has a local signature but is not Apple-notarized. The Windows
build is unsigned. Read the [opening instructions](docs/RUNNING.md) for the
normal Mac and Windows prompts, and keep your computer's security protections on.

## How Twilight Viewer was made

I started Twilight Viewer because I wanted a Second Life viewer with a faerie-inspired look, chat I could set up the way I like, and first-person controls that felt natural to use.

I chose the features, directed the look and layout, and tested the viewer in Second Life. My feedback shaped how chat opens, how long messages stay on screen, and how inventory and outfit previews fit together.

I used ChatGPT and Codex to help write and revise code, investigate bugs, and prepare the Mac and Windows releases. I also used AI image tools to help create the moon logo and some of the artwork, with my direction and feedback.

## Features

- Photography tools with camera, lighting and composition controls.
- Inventory, appearance and building tools.
- Customisable interface colours and transparency.
- Graphics options to balance appearance and performance.
- Chat, voice, maps and the usual Second Life viewer tools.

## Photo Mode

Keep Conversations open while framing a shot, or press **Enter** to open it. Press **Enter** in the chat field to send. Use the on-screen shutter or **Shift+Enter** (with the camera focused) to take a photo. When you leave Photo Mode, Twilight restores the first- or third-person view you started in.

## First-person controls

The start page shows your Inventory shortcut (usually **I**). Hold **Alt** on Windows or **Option** on Mac to move the pointer. Prompts that need a reply appear in the center. Choose **Later** to keep a prompt under the notification bell.

## Chat

Press **Enter** to open the conversation and type. Use the **gear** in its upper-right corner to choose Twilight, Compact, Bubbles or Lines (Legacy). Each style uses one message box.

**Enter closes chat** starts off. Press Enter to send a message and keep typing. Turn the setting on if you want Enter to send and close the window. Clicking the send button keeps the conversation open. System notices and messages from objects appear in smaller, centered bubbles.

**Fade time** controls how long messages stay in the corner while chat is closed. It starts at 20 seconds. Choose up to 60 seconds, or choose 0 to hide the previews. Direct messages show the sender’s name, and group messages show the group’s name. You can turn off private previews in the same settings.

Twilight uses Compact’s layout with round IM and group icons on the left, name tabs across the top, and message bubbles in the conversation. Click an icon or a name tab to switch. The **People** icon opens a nearby residents list. Choose a name to open an IM, or click outside the list to close it.

In Twilight chat, click **…** for conversation tools such as search or calls. Active calls still show their controls.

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

Twilight is built to follow the [Second Life terms](https://lindenlab.com/legal/second-life-terms-and-conditions),
[Third-Party Viewer Policy](https://secondlife.com/corporate/third-party-viewers)
and [Community Standards](https://lindenlab.com/legal/community-standards).
**Manual policy checks: 11/11 passed**, as reported by the tester on December 2,
2026. These checks covered content permissions, privacy and shared-world behavior.

The reviewed protections include:

- **Creator rights:** Object exports keep component-by-component ownership and creator checks, including large prims. Copy, modify and transfer permissions remain in use.
- **Protected information:** Asset-preview and report tools recheck access and keep restricted asset IDs hidden.
- **Local visual changes:** Menus, fae mist and automatic graphics relief change local drawing while leaving shared object data, creator/owner fields and world physics alone.
- **Login security:** Linden Lab logins require HTTPS and certificate checks, and block redirects to outside hosts. Optional remembered login secrets use the computer's secure credential store.
- **Terms acceptance:** Keeps Second Life's terms-acceptance steps during login.
- **Accurate identity:** Login and About identify Twilight and its own build version. Linden Lab receives session and performance statistics, hardware details and available device identifiers.
- **User-controlled reports:** GPU asset reports open for review; the user decides whether to send them.
- **Source and credits:** Release downloads include matching build source and bundled licence notices.

Full code and distribution compliance review remains in progress. See the
[privacy notice](docs/PRIVACY.md) for data handling and optional services.
Report viewer issues on the [project issue tracker](https://github.com/StarlightKawaii/Twilight-Viewer/issues).

## Downloads

This software is not provided or supported by Linden Lab, the makers of Second Life. Read the [Twilight Viewer privacy notice](docs/PRIVACY.md) before installing.

Choose the ZIP for your computer:

| Computer | Download |
| --- | --- |
| Mac (Apple Silicon) | [Download Mac ZIP — 0.1.4](https://github.com/StarlightKawaii/Twilight-Viewer/releases/download/v0.1.4/Twilight-Viewer-0.1.4-macos-arm64.zip) |
| Windows (64-bit x64) | [Download Windows ZIP — 0.1.4](https://github.com/StarlightKawaii/Twilight-Viewer/releases/download/v0.1.4/Twilight-Viewer-0.1.4-windows-x64.zip) |

Extract the ZIP before opening the viewer.
Before login, Twilight reads the active GPU and system memory. It uses the
readings to choose a starting preset and limit settings to what the device
supports. On a new profile this is automatic. If you upgraded, open
**Preferences → Graphics → Recommended for this computer** to replace the old preset.
Broader compatibility and performance testing is ongoing.

[All releases, matching source and checksums](https://github.com/StarlightKawaii/Twilight-Viewer/releases).

## System requirements

These are provisional hardware targets; validated minimums are still being tested.

| Platform | Minimum test target | Recommended |
| --- | --- | --- |
| Mac | Apple Silicon, macOS 13+, 16 GB unified memory | 32 GB unified memory or more |
| Windows | x64 Windows 10/11, 16 GB RAM, Vulkan GPU with 4 GB VRAM | Windows 11, 32 GB RAM, 8 GB VRAM or more |

There is no maximum hardware requirement. Allow about 25 GB free for the app
and default cache. See the [full requirements](docs/SYSTEM-REQUIREMENTS.md).

## About the project

Twilight Viewer is based on [Aurora Viewer](https://github.com/Aurora-Viewer/Aurora-Viewer).
Original contributor credits and licence notices are retained. Twilight changes
and the combined viewer are licensed under GPL-3.0-or-later.

See the [development guide](docs/DEVELOPMENT.md) for developer information and
the [privacy notice](docs/PRIVACY.md) for information about data handling.

