# System requirements

These are **provisional test targets**, not benchmark-validated minimums.
Compatibility and performance testing is still in progress, especially on Windows.

## Mac — Apple Silicon

| Part | Minimum test target | Recommended |
| --- | --- | --- |
| System | macOS 13 or newer, the current build target | A current macOS release receiving Apple security updates |
| Processor | Apple M1 or newer | Apple Silicon Pro/Max class or newer |
| Memory | 16 GB unified memory | 32 GB or more unified memory |
| Graphics | Built-in Metal-capable Apple Silicon GPU | More GPU cores and unified memory for busy scenes |
| Storage | 25 GB free for the app and default cache | SSD with 50 GB or more free |
| Display | 1024 × 768 | 1920 × 1080 or larger |

The Mac download is arm64. An Intel Mac build is not currently provided.
Apple Silicon shares memory between the CPU and GPU; a separate VRAM amount is
not required in addition to the unified-memory figures above.

## Windows — x64

| Part | Minimum test target | Recommended |
| --- | --- | --- |
| System | Windows 10/11, 64-bit x64; compatibility still being tested | Windows 11 x64, fully updated |
| Processor | Modern 4-core x64 CPU | Modern 8-core x64 CPU or better |
| Memory | 16 GB RAM | 32 GB RAM or more |
| Graphics | Vulkan-capable GPU with current vendor drivers; 4 GB VRAM test target | Vulkan-capable GPU with 8 GB VRAM or more |
| Storage | 25 GB free for the app and default cache | SSD with 50 GB or more free |
| Display | 1024 × 768 | 1920 × 1080 or larger |

Twilight currently uses **Vulkan on Windows** and **Metal on Mac**. DirectX or
OpenGL support alone does not confirm compatibility with the Windows renderer.
There is no Windows ARM build at present. Keep the OS and GPU drivers supported
and up to date.

## Internet and cache

Use a stable broadband connection. The default disk-cache limit is 20 GB; it
can be changed in settings. Allow additional space for photographs and recordings.
Busy places, large textures and many avatars can increase memory use.

## Maximum hardware

There is no published maximum CPU, RAM or GPU size. A more powerful computer
can be used. Individual graphics modes still depend on the active GPU's features,
memory and recovery state. The requirements do not promise a fixed frame rate.

## Graphics recommendations

Dev.17 reads the active GPU and system RAM before sign-in. A new profile gets
its first preset automatically. The viewer checks whether graphics memory is
dedicated or shared, which anti-aliasing levels the driver supports, the largest
texture the device can use, and whether ray tracing is available. It applies
more conservative limits when memory readings are missing or after GPU trouble.

On an Apple M4 Mac with 16 GiB of unified memory, dev.17 reached the login
screen. Metal reported 12,124 MiB of graphics memory. This is part of the
Mac's shared memory. Twilight set a 4 GiB texture ceiling, a 256 m draw
distance ceiling and a limit of 12 fully rendered avatars on that machine.

With 8 GiB of dedicated graphics memory and 64 GiB of system
RAM, the policy selects **High**. Its starting values include 128 m draw
distance and 11 fully rendered avatars. The memory limits allow up to 768 m
and 48 avatars. These are setting limits. Frame rate still depends on the
scene, the display resolution and the driver. This example was checked in
code. It is not a performance measurement on a Windows PC.

After upgrading, use **Preferences → Graphics → Recommended for this computer**
at the login screen if you want to replace the old preset.
