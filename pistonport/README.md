# PistonPort — Technical Notes & Build

Unofficial native Windows x64 port of *Cars 3: Driven to Win* (PS4 `CUSA07027` Europe / `CUSA07044` America and Asia / `CUSA07083` Brazil, v01.00).

- Supported `eboot.bin` SHA-256: `56d27cc83b7fe34921fb07413dd7c8fb255daf357a3f81c2d882969f001ff654`
- Profile directory: `%LOCALAPPDATA%\PistonPort` (override with `PISTONPORT_PROFILE`)
- Direct launch: `PistonPort.exe --play` (or `--launch`)

## Highlights

- **Graphics & Display**: Internal resolution scaling (`720p`–`4K`, including `16:10`, `21:9`, and `32:9` with Hor+ 3D aspect and centered 16:9 HUD), Shadow Resolution (`1024`–`4096`), Anisotropic Filtering (`Game Default`–`16x`), Force High LOD, Motion Blur & Bloom toggles, FSR 1 + RCAS, Async Shaders, and Camera FOV (`100%`–`130%`).
- **Frame Pacing**: Supports `30`, `60` (default), `100`, `120`, `144`, `180`, `240` FPS, and `Unlimited` with hybrid spin-wait pacing and phase-locked 60 Hz guest vblank loop.
- **Hardware & Compatibility**: Uses the system Vulkan loader (`System32`), automatic AMD / handheld safe mode, GPU adapter & monitor selection, and native DualSense / Xbox / keyboard input.
- **Saves & Trophies**: Multiple save slots, ZIP import/export, built-in `100% Complete` slot, and 22 offline trophies in the launcher and **F8 / R3+R2** overlay.

## Building

### 1. Game Runtime (`PistonPort.Game.exe` & `piston_pkg.dll`)
Requires MSYS2 `CLANG64` (Clang, CMake, Ninja, SDL3, Vulkan headers, FFmpeg), Python 3.13+ (`pyelftools`, `Pillow`), and Rust (`x86_64-pc-windows-msvc`).

```powershell
# Build runtime & PKG reader
.\pistonport\launcher\BuildRuntime.ps1 -Game <path-to-extracted-CUSA07027>
```

### 2. Launcher (`PistonPort.exe`)
Requires Rust `1.100.1` (`x86_64-pc-windows-msvc`) and the Windows SDK.

```powershell
.\pistonport\launcher\BuildLauncher.ps1
```

Or build directly from `launcher/pistonport`:

```powershell
cd launcher\pistonport
cargo build --release
```

### 3. Windows Package
```powershell
cd pistonport
python launcher/package_windows.py
```

## Credits & Licenses

Built on [SpartanPort](https://github.com/FelipePrado0/SpartanPort) (loader/runtime), [shadPS4](https://github.com/shadps4-emu/shadPS4) (Vulkan renderer & fibers), and [Rune](https://github.com/anomalyco/rune) (launcher UI).

[Player Guide](launcher/QUICKSTART.md) · [Controller Art License](../launcher/assets/pads/LICENSE.txt) · [GPL License](../LICENSE)
