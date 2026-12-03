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

Dev.17 keeps the GPU's recommended preset instead of applying one computer's
exported settings profile. Dedicated VRAM and shared system memory have different
budgets. Supported sample counts and texture dimensions also bound the applied
settings. GPU fault recovery and invalid-asset protections remain in use.

After upgrading an existing profile, choose **Apply Recommended** in Graphics to
replace old recommendation values. The corrected source and offline checks do
not replace testing on the actual computer.
