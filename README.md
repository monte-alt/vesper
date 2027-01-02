<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/hero-1.2.0-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/hero-1.2.0-light.svg">
  <img src="docs/media/hero-1.2.0-dark.svg" alt="Vesper v1.2.0 - AMD Radeon DirectX 12 Compatibility Runtime for Windows x64">
</picture>

<div align="center">

**[Join the Vesper community on Fluxer](https://fluxer.gg/vn3HEm5r)** for project updates, setup help, and AMD Radeon benchmark reports.

[![Release: v1.2.2](https://img.shields.io/badge/Release-v1.2.2-DC3E42?style=flat-square&labelColor=101216)](https://github.com/monte-alt/vesper/releases/latest)
[![GPU: AMD Radeon RDNA 2+](https://img.shields.io/badge/GPU-AMD%20Radeon%20(RDNA%202%2B)-DC3E42?style=flat-square&labelColor=101216)](#requirements)
[![Native Shaders: 317](https://img.shields.io/badge/Native%20Shaders-317%20SM%206.6-2EC27E?style=flat-square&labelColor=101216)](#whats-new-in-v120)
[![Distribution: Freeware Win64](https://img.shields.io/badge/Distribution-Freeware%20Win64-2EC27E?style=flat-square&labelColor=101216)](LICENSE)

**Windows x64 DirectX 12 compatibility and renderer-porting runtime for Xbox Series ("Scarlett") titles, built for AMD Radeon GPUs.**

[Download v1.2.2](https://github.com/monte-alt/vesper/releases/latest) · [2.0 Beta](BETA.md) · [Requirements](#requirements) · [What's New in v1.2.0](#whats-new-in-v120) · [Benchmarks](#benchmarks) · [Known Issues](#known-issues) · [Report a Bug](#reporting-bugs--getting-help) · [Credits](#credits)

</div>

---

> [!IMPORTANT]
> **Bring Your Own Lawful Dump.** Vesper ships zero game files, proprietary executables, decrypted assets, keys, or downloads. Everything runs locally against user-supplied files. Vesper is distributed as pre-built Windows x64 binaries through [GitHub Releases](https://github.com/monte-alt/vesper/releases/latest).

> [!TIP]
> **The Vesper 2.0 beta is open to everybody.** It has a new, faster renderer, support for NVIDIA RTX cards, a key for every action and bug reports from inside the game. Update to v1.2.2, then **Settings → App & Updates → Beta** in the launcher. You need a free Fluxer account and 10 GB of space, and you can go back at any time. **[See everything new in the beta](BETA.md)**

> [!NOTE]
> **Updating from v1.0.x or v1.1.0?** Press **Update** in the launcher, or extract `Vesper-v1.2.2-win64.zip` over your Vesper folder and replace files. Your saves, settings, and installed mods stay intact. Press **Build Cache** once before you play: everything compiles again, and the first build takes a while.

---

## Requirements

| | Recommended | Also works |
|---|---|---|
| **OS** | Windows 11 x64 (24H2+) | Windows 11 23H2 (turn on Developer Mode) |
| **GPU** | AMD Radeon RX 9000 series, 16 GB | RX 6000 / RX 7000, 8–12 GB cards (smaller memory budgets are set automatically) |
| **CPU** | AMD Ryzen with 3D V-Cache | Any AVX2 CPU: any AMD Ryzen, Intel 4th gen or newer |
| **RAM** | 32 GB | 16 GB (smaller budgets are set automatically) |
| **Storage** | NVMe SSD | |
| **Other** | Resizable BAR / SAM on | |

DirectX 12 Agility SDK `1.621.0`, AMD FidelityFX `4.1.2` (FSR 4 / FSR 4 Lite / FSR 3.1), and Intel XeSS `3.0.2` (Super Resolution, Multi-Frame Generation, XeLL) are all bundled in the zip. NVIDIA RTX cards work in the open 2.0 beta only. Intel GPUs are not supported.

---

## Getting Started

1. Download **`Vesper-v1.2.2-win64.zip`** from [Releases](https://github.com/monte-alt/vesper/releases/latest) and check it against **`SHA256SUMS.txt`**:
   ```powershell
   Get-FileHash .\Vesper-v1.2.2-win64.zip -Algorithm SHA256
   ```
2. Extract it to a local folder (for example `D:\Vesper\`).
3. Run **`VesperLauncher.exe`**, point **Paths** at your own game folder, and clear anything red in **System Prechecks**. The launcher checks your AMD driver version, ReBAR/SAM, SDKs, and Windows GPU timeout setting.
4. Open **Graphics** to run the quick **Calibration Studio** hardware check (it picks sensible defaults for your GPU, CPU, RAM, and monitor), then run **Build Cache** once.
5. Hit **Play**.

**Keys:** `~` in-game Control Center · `F3` performance HUD · `F12` screenshot · `F9` mark a problem · `F2` mouse look · full keyboard, mouse and controller bindings are in `CONTROLS.md`.

---

## What's New in v1.2.0

### Performance & Stutter
- **Fewer FPS drops while driving through the busy city**, and slightly higher FPS there.
- Less CPU work per frame for descriptors, uploads and ray tracing.
- **317 native SM 6.6 shaders** (10 more than v1.1.0), and a longer list of shaders prepared before the game starts.
- Frame pacing fixes for Frame Generation.
- Uses less memory when RAM or VRAM runs short, and gives memory back sooner.

### Visuals
- **High** and **Ultra** get higher texture limits, more detail and full-resolution reflections.
- Trees no longer vanish before their detailed version appears on High and Ultra.
- Fixed flickering distant windows, grey flashes in hair, dark flashes on roads at night, and several shadow errors.
- People and distant objects no longer flash in all at once.
- **HDR output (experimental)**, and a sharpness slider for XeSS.
- Optional: free-roam rain, no cinematic bars, and your own reflection, texture sharpness and filtering settings (**Graphics → Advanced**).

### Ten Languages
- The launcher and the `~` menu now come in German, French, Spanish, Italian, Polish, Romanian, Russian, Ukrainian, Turkish and Brazilian Portuguese. They follow Windows, or pick one in **Settings**. The translations are new, so tell us about wrong ones.

### Controllers & Input
- Fixed DualSense and DualShock 4 not working with VISE installed or with Mod Sandbox on.
- **Camera centering:** choose when the camera swings back behind you, or turn it off. In vehicles for controller and mouse, on foot for controllers.
- Open the `~` menu with **View + Menu** on a controller, a key for walking slowly, and rumble strength for DualSense and DualShock 4.
- Left click on the world map sets the waypoint again.
- The mouse works again after another overlay has taken it.

### Mods
- Many more mods install correctly, and the launcher says why if one can't work.
- Mods can ask for a folder they need, such as your music. Nothing opens without your yes.
- VISE installed by hand, and versions of VISE made by others, are recognised.
- New **Mod diagnostics** card on the Mods page.

### Launcher
- Finds saves in your other Vesper folders, so progress no longer seems lost after moving to a new one. Backups can have names.
- Tells you when your settings need more video memory than you have, and can lower them for you.
- New screen sizes: 16:10, 3:2, 4:3, 1600x900 and 3840x1080 (experimental).
- One shader cache with and without Administrator. Switching used to throw it away.
- Share codes carry your picture settings.
- **Beta builds** for Fluxer members with the Beta Tester role: a Release / Beta switch in **Settings → Updates**.

### Stability & Reports
- Fixed several crashes and freezes while streaming the world, loading textures and running short of memory.
- A lost graphics card is now noticed and reported instead of leaving the game frozen.
- Press `F9` when something looks wrong: pictures and the game's state go into your report.
- Reports start with what went wrong. One **Advanced Telemetry** switch replaces Crash Diagnostics.

---

## Benchmarks

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/perf-progression-1.2.0-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/perf-progression-1.2.0-light.svg">
  <img src="docs/media/perf-progression-1.2.0-dark.svg" alt="Vesper 5-scene benchmark, v1.2.0 compared with v1.1.0">
</picture>

Five fixed drives at 1440p native with hardware ray tracing, on **Ryzen 7 5800X3D · Radeon RX 9070 XT 16 GB · 32 GB DDR4 · Windows 11**. Same PC and settings for both versions, measured on different days: v1.1.0 in its release run, v1.2.0 as the average of two runs.

**On a freshly restarted PC**, v1.2.0 reached **47.8 FPS** with a **1% low of 29.2 FPS**, and no frame took 50 ms or longer.

---

## Known Issues

**Performance**
- FPS in the busy city is mostly limited by the CPU, so a lower resolution may not help much there.
- Your first session after installing streams textures more slowly while the local texture cache fills.
- The picture can pause briefly right after loading into a save while the surrounding area streams in.
- Rarely, FPS falls to less than half after a short freeze and stays there. Play on for a minute, restart the game and send the report.
- Setting **Low Latency** to `On` or `Ultra` trades FPS and 1% lows for slightly lower input lag. Keep it `Off` for the smoothest performance.

**Controls**
- The Focus prompt says "hold C", but Focus is `T` (or `Shift` + `C`).

**Display**
- Ultrawide: the HUD sits at the screen edges. 32:9 is experimental. Only use ultrawide sizes on an ultrawide monitor.
- 3x and 4x Multi-Frame Generation work best when your base framerate stays at 30-40+ FPS.
- The game itself has no Romanian, Turkish or Ukrainian, so it stays in English there.

**Launcher**
- Mods are third-party and not vetted by Vesper. If you crash, try again with mods off.
- Some mods that start their own helper program don't fully work with Mod Sandbox on.

**Hardware**
- Only AMD Radeon GPUs (RDNA 2 / 3 / 4) are supported. The launcher blocks NVIDIA and Intel GPUs.
- Occasional GPU crashes ("device removed" / "device hung") can still happen, mostly on RX 7900 cards with ray tracing. Finish Build Cache, close third-party overlays, and try ray tracing or Frame Generation off if it keeps happening.
- AMD driver 26.12.1 has trouble with videos in browsers on some cards. If a video or the game freezes while both are open, turn off hardware acceleration in your browser.

---

## Reporting Bugs & Getting Help

**[Join the Vesper Fluxer server](https://fluxer.gg/vn3HEm5r).** Bug reports, help and updates all happen there.

1. **Send a report from the launcher.** This is best for crashes, stutter and low FPS.
   - Open the **Telemetry** tab, pick the run that went wrong, and press **Send Report**.
   - Connect your Fluxer account, or type your Fluxer username, and the report goes straight into the diagnosis queue.
   - If you're in the server, the bot DMs you what it finds. You can also press **Check diagnosis** in the launcher at any time.
   - For GPU crashes, turn on **Advanced Telemetry**, reproduce the crash once, and send that report. It costs about 2 FPS, so turn it off again afterwards.
   - Reports stay on your PC until you send them. Only beta testers who agree to it send them automatically.
2. **`!bug` in Fluxer:** type `!bug <what happened>`, for example `!bug water flickers black at night on Ultra`.
   - Attach your `vesper_report_*.zip` (Telemetry tab → open the run's folder, or **Export Launcher Report**) and a screenshot.
   - Forgot a file? Reply to the bot's receipt with it.
   - To log someone else's message for them, reply to it with `!bug`.
3. **`!suggest` in Fluxer:** type `!suggest <idea>` for feature requests, for example `!suggest add a FOV slider`.

You can also use GitHub: [Runtime bug](https://github.com/monte-alt/vesper/issues/new?template=bug_runtime.yml) · [Launcher bug](https://github.com/monte-alt/vesper/issues/new?template=bug_launcher.yml) · [Benchmark report](https://github.com/monte-alt/vesper/issues/new?template=telemetry_report.yml)

Making a mod? See the **[Modding Guide](MODDING.md)** so it installs cleanly through the launcher's Mods tab.

---

## Credits

- **VIctory** by **Marvisak**: the original Windows compatibility layer this whole line of work grew from. It has since been taken down, but none of this exists without it.
- **CNF**: **85 of Vesper's 87 native SM 6.6 replacement shaders** started as CNF's hand-written shaders. We modified 36 of them, 11 heavily for RDNA 4. Vesper's per-pipeline disk blob cache is also based on CNF's approach, extended with per-driver folders, a write-queue cap, and reloading of cold pipelines.
- **LarpCity**: the other 2 native shaders (water tile generator and sun-shadow tile count).
