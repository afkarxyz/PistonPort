# PistonPort — Player Guide

## Quick Start

1. Extract the entire ZIP, keeping `PistonPort.exe` beside `PistonPort.Runtime`.
2. Open `PistonPort.exe` and pick either a playable PS4 **PKG** or an extracted folder containing `eboot.bin` (`CUSA07027`, `CUSA07044` or `CUSA07083`, v01.00).
3. Click **Play** in the bottom-right corner. First launch prepares a local native image in `%LOCALAPPDATA%\PistonPort` (~28 MiB); later launches reuse it.
   - Keep the PKG file in place when playing from PKG mode.
   - Pass `PistonPort.exe --play` to launch straight into the game (useful for Steam, Playnite, or Armoury Crate).

## Saves & Trophies

- **Saves**: Choose **Use My Progress** for your own save, or **100% Complete** (all characters, 136/136 Skill Checks, 22/22 trophies). Use **Import Save…** / **Export…** to back up or transfer `CUSA07027` / `CUSA07044` / `CUSA07083` saves as ZIP archives.
- **Trophies**: View trophy progress in the **Trophies** tab or press **F8** (**R3 + R2** on controller) in-game.

## Controls

- Default keyboard: **F** accelerate, **R** brake/reverse, **A/D** steer, **E** boost, **Space** select, **Left Shift** back, **Enter** pause.
- Remap controller buttons in **Controls** and click **Save Controls**.
- On-screen buttons follow your controller. To choose them yourself, set **Button Icons** in **Settings > Gameplay** to Xbox or PlayStation.

## Settings Tips

- **Quick Presets** (**Settings → Display & Graphics**): One-click **Handheld (720p)**, **Balanced (1080p)**, **High Refresh (1440p)**, or **Ultra (4K)**. On a PC with only integrated graphics, a new profile starts with the Handheld picture settings.
- **Ultrawide**: `21:9` and `32:9` resolutions automatically use Hor+ 3D scaling with a centered 16:9 HUD.
- **Frame Rate**: Choose `30`–`240` FPS or `Unlimited` (default: `60` FPS with VSync).
- **AMD / Handhelds**: Leave **GPU Compatibility** on **Auto** (or **Safe**). Enable **FSR 1 + RCAS** under **Upscaling & Hardware** when rendering at `720p`/`900p`.
- **Troubleshooting**: Use **Open Log** / **Copy Report** under **Settings → Source & Updates** (or **Copy Crash Report** on the error toast).

## Requirements

Windows x64, a Vulkan-capable GPU driver, and your own *Cars 3: Driven to Win* PS4 dump (`CUSA07027`, `CUSA07044` or `CUSA07083`, v01.00).

[Technical Notes & Build](../README.md) · [License](../../LICENSE)
