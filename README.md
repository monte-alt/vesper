<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/hero-dark.svg?v=11">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/hero-light.svg?v=11">
  <img src="docs/media/hero-dark.svg?v=11" alt="Vesper v1.0.1 - AMD Radeon DirectX 12 Compatibility Runtime for Windows x64">
</picture>

<div align="center">

**[Join the Vesper community on Fluxer](https://fluxer.gg/vn3HEm5r)** for project updates, setup help, and AMD Radeon benchmark reports.

[![Release: v1.0.1](https://img.shields.io/badge/Release-v1.0.1-DC3E42?style=flat-square&labelColor=101216)](https://github.com/monte-alt/vesper/releases/latest)
[![GPU: AMD Radeon RDNA 2+](https://img.shields.io/badge/GPU-AMD%20Radeon%20(RDNA%202%2B)-DC3E42?style=flat-square&labelColor=101216)](#requirements)
[![7-Scene Avg: 43.8 FPS](https://img.shields.io/badge/7--Scene%20Avg-43.8%20FPS%20(1%25%20Low%2029.1)-2EC27E?style=flat-square&labelColor=101216)](#benchmarks)
[![Distribution: Freeware Win64](https://img.shields.io/badge/Distribution-Freeware%20Win64-2EC27E?style=flat-square&labelColor=101216)](LICENSE)

**Windows x64 DirectX 12 compatibility and renderer-porting runtime for Xbox Series ("Scarlett") titles, built for AMD Radeon GPUs.**

[Download v1.0.1](https://github.com/monte-alt/vesper/releases/latest) · [Requirements](#requirements) · [What's New](#whats-new-since-v093) · [Benchmarks](#benchmarks) · [Known Issues](#known-issues) · [Report a Bug](#reporting-bugs--getting-help) · [Credits](#credits)

</div>

---

> [!IMPORTANT]
> **Bring Your Own Lawful Dump.** Vesper ships zero game files, proprietary executables, decrypted assets, keys, or downloads. Everything runs locally against user-supplied files. Vesper is distributed as pre-built Windows x64 binaries through [GitHub Releases](https://github.com/monte-alt/vesper/releases/latest).

> [!NOTE]
> **Coming from v0.9.3?** Press **Update** in the launcher as usual. After it restarts, the new launcher downloads the rest of the release (shaders, FSR and runtime files) on its own before Play unlocks. Or download the zip and extract it over your existing Vesper folder, replacing files; your saves and settings stay. Either way, run **Build Cache** once before you play (new shader translator).

---

## Requirements

| | Recommended | Also works |
|---|---|---|
| **OS** | Windows 11 x64 (24H2+) | Windows 11 23H2 (turn on Developer Mode) |
| **GPU** | AMD Radeon RX 9000 series, 16 GB | RX 6000 / RX 7000, 8–12 GB cards (smaller memory budgets are set automatically) |
| **CPU** | AMD Ryzen with 3D V-Cache | Any AVX2 CPU: any AMD Ryzen, Intel 4th gen or newer |
| **RAM** | 32 GB | Under 24 GB (smaller budgets are set automatically) |
| **Storage** | NVMe SSD | |
| **Other** | Resizable BAR / SAM on | |

DirectX 12 Agility SDK `1.621.0` and AMD FidelityFX (FSR 4 / FSR 3.1) are bundled in the zip. NVIDIA and Intel GPUs are not supported yet.

---

## Getting Started

1. Download **`Vesper-v1.0.1-win64.zip`** from [Releases](https://github.com/monte-alt/vesper/releases/latest) and check it against **`SHA256SUMS.txt`**:
   ```powershell
   Get-FileHash .\Vesper-v1.0.1-win64.zip -Algorithm SHA256
   ```
2. Extract it to a local folder (for example `D:\Vesper\`).
3. Run **`VesperLauncher.exe`**, point **Paths** at your own game folder, and clear anything red in **System Prechecks**. The launcher also checks your AMD driver version and Windows GPU timeout setting.
4. Run **Build Cache** once. The game opens so you can finish its setup screens, closes by itself, and the launcher compiles the rest (around 20 minutes, depending on your CPU). Then pick a graphics profile and press **Play**.

**Keys:** `~` in-game menu · `F3` performance HUD · `F12` screenshot · full keyboard, mouse and controller bindings are in `CONTROLS.md`.

---

## New in v1.0.1

- **Build Cache gets the whole pipeline list** (about 83,500, not 60,000). If your cache holds about 60,000, update and press **Rebuild Cache** once.
- Fixed the cache screen getting stuck, the wrong game exe being auto-detected, and a few refused pipelines keeping **Play** locked.
- From the next version on, a popup tells you when there is an update, and the launcher can install updates by itself if you choose.
- [Full release notes](https://github.com/monte-alt/vesper/releases/tag/v1.0.1)

---

## What's New Since v0.9.3

### Performance & Stutters
- **More than double the frame rate in the city.** CPU work per frame dropped from about 26 ms to under 2 ms: command-list recording, submission, descriptor handling and uploads are much faster, and redundant GPU barriers are gone.
- **Far fewer stutters.** Upload buffers are reused instead of made new, texture mip copies are prepared ahead of time, and pipelines are warmed in the background.
- **Faster texture streaming.** DirectStorage reads ahead and serves the oldest requests first, compressed textures decode faster, and decoded textures are cached on disk so later loads are quicker.
- Textures no longer drop to low quality while moving fast, RAM use is lower, and 16 GB cards are used better.
- Steadier pacing at 30 FPS from a high-resolution frame timer.
- **Frame generation** now presents through AMD's frame-generation swapchain, with the frame-pacer judder fixed.

### Visuals
- Native hardware ray tracing (DXR 1.1). Ray tracing is sharper, local ray-traced shadows work, and the ray-tracing memory pool is larger.
- Fixed confetti-like noise on character skin.
- Fixed black squares on roads and boats from ray-traced shadows.
- Fixed spiky, stretched meshes caused by bad ray-tracing geometry (these could also crash the GPU).
- Fixed flat materials, broken decals and missing pieces of geometry.
- Fixed phone photos coming out black.
- More pedestrians get full-detail models up close.
- Fixed water and depth corruption on RX 6000 and RX 7000.

### Audio
- Fewer audio cut-outs in busy areas.
- Fixed crackle where streamed sounds join up and where sounds end.
- Faster audio decoding and reverb.

### Controls
- **Controller:** DualSense adaptive triggers and DualShock / DualSense lightbar, on by default and adjustable in the `~` menu.
- **Keyboard & mouse:**
  - Right mouse aims from a car and no longer grabs the wheel.
  - Mouse turning speed no longer changes with frame rate.
  - Ctrl is Back on the phone in a vehicle.
  - The mouse works on screens that don't use the camera.
  - Movement keys work at full speed in in-world menus.
  - Focus works without a frame-perfect key combo.
  - Hotwiring is D + J.
- **Button prompts** match what you're doing (on foot, in a vehicle, on the phone, in minigames), show HOLD / MASH / ROTATE where needed, and use arrow icons for the D-pad.

### New Features
- **Graphics profiles:** Low, Console, High and Ultra. The launcher marks the one recommended for your PC, and you can share a profile as a one-line code.
- **FSR:** FSR 4.1 Native AA and Ultra Quality, plus a choice of Auto, FSR 3.1 or FSR 4.
- **Series S mode** (4K output, frame generation allowed).
- **Ultrawide:** 21:9 (2560x1080, 3440x1440, 3840x1600) and 32:9 (5120x1440, experimental).
- **Frame cap:** 30, 40, 50, 60 or Uncapped.
- **Picture controls:**
  - Vignette and Depth of Field can be turned off.
  - Texture Mip Distance, Texture Streaming Pool and LOD Distance controls.
  - 1.5x UI scale.
- **New `~` menu tabs:**
  - **World:** time of day, freeze clock, weather.
  - **Capture:** screenshots on a bindable key (`F12` by default), with a Hide UI option.
- The HUD shows your base frame rate under frame generation, and the render and output resolution.
- Settings you change in the `~` menu are kept by the launcher.
- Turning Ray Tracing off now really turns it off.

### Launcher
- Redesigned Home screen and polish throughout.
- **Build Cache** compiles the full pipeline set, shows real progress and time left, and tells you when a settings change needs a rebuild.
- **Mods tab:** one-click install of VISE, Menyoo DX12 and Modmee Character Editor, or any GitHub link or `.zip`, with per-mod on/off. Vesper doesn't make or vet these mods.
- **Saves tab:** choose which save the game continues from, with a sortable list and Play This Save.
- Updating from the launcher installs every file in a release, and finishes an update an older launcher left half done.
- Unsaved-changes bar, Custom Settings tab, and faster startup after the first launch.
- Benchmarks run on a copy of your saves and never touch the real ones.
- Crash and run reports name any mods or overlays that were loaded.
- ReShade no longer picks a preset for you. AMD Frame Pacing is marked Experimental.

### Hardware Support
- Runs on any AVX2 CPU (any AMD Ryzen, Intel 4th gen or newer).
- RX 6000 and RX 7000 get memory and stability fixes automatically, and FSR 4 with a fallback to FSR 3.1.
- 8 GB and 12 GB cards, and PCs under 24 GB of RAM, get smaller memory budgets automatically.
- On dual-CCD Ryzen X3D chips (7900X3D, 7950X3D, 9900X3D, 9950X3D) and Intel chips with P and E cores, the busy threads run on the big-cache or performance cores.
- DirectX 12 Agility SDK updated to `1.621.0`.

### Stability
- Fixed an out-of-memory crash at startup on some systems.
- Fixed a ray-tracing crash and a file-handle crash.

---

## Benchmarks

Launcher **7-Scene Benchmark**, **Console** profile, run by a community tester on **Ryzen 7 7800X3D · Radeon RX 9070 · 32 GB DDR5** with v1.0.0.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/perf-progression-dark.svg?v=8">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/perf-progression-light.svg?v=8">
  <img src="docs/media/perf-progression-dark.svg?v=8" alt="Vesper v1.0.0 7-scene benchmark: 43.8 FPS average, 29.1 FPS 1% low">
</picture>

| Scene | Avg FPS | 1% Low | P50 | P99 | Frames |
|---|---:|---:|---:|---:|---:|
| 1 · Open Streaming Pass | **44.5** | 37.3 | 22.4 ms | 26.8 ms | 1,782 |
| 2 · Urban Sunset (RT) | **40.2** | 21.6 | 24.3 ms | 46.4 ms | 1,607 |
| 3 · Dense City Driving (Midday) | **40.3** | 27.0 | 24.6 ms | 37.0 ms | 1,614 |
| 4 · Dense City Street Walk | **42.2** | 30.2 | 23.6 ms | 33.1 ms | 1,688 |
| 5 · Night Reflections (Twilight) | **39.1** | 32.0 | 25.5 ms | 31.3 ms | 1,566 |
| 6 · Low-Altitude Jet Flyover | **49.2** | 36.4 | 20.3 ms | 27.5 ms | 1,968 |
| 7 · Open-Water Speedboat Run | **51.1** | 45.0 | 19.6 ms | 22.2 ms | 2,045 |
| **All 7 scenes** | **43.8** | **29.1** | | | **12,270** |

### Then and now: the four scenes v0.9.3 was measured on

| Scene | v0.9.3 Avg FPS (1% Low) | **v1.0.0 Avg FPS (1% Low)** |
|---|---:|---:|
| Open Streaming Pass | 27.9 (11.9) | **44.5 (37.3)** |
| Urban Sunset (RT) | 21.5 (9.7) | **40.2 (21.6)** |
| Dense City Driving (Midday) | 18.2 (8.3) | **40.3 (27.0)** |
| Night Reflections (Twilight) | 19.8 (9.4) | **39.1 (32.0)** |


---

## Known Issues

**Performance**
- The dense city can still feel choppy, with occasional hitches when driving fast.
- The picture can freeze for 1–2 seconds right after loading in while the area streams. It recovers on its own.
- Frame rate in the first minute after leaving a building can vary a lot between sessions.
- Your first session after installing streams textures more slowly while the texture cache fills.

**Controls**
- The Focus prompt says "hold C", but Focus is `T` (or `Shift` + `C`).

**Display**
- Ultrawide: the HUD sits at the screen edges, and the map cursor is slightly off (aim a little left). 32:9 is experimental. Only use ultrawide sizes on an ultrawide monitor.
- AMD Frame Pacing is experimental. If Frame Generation stutters, turn it off.
- Series S mode only offers the Low and Console profiles.

**Launcher**
- The first Build Cache takes a long time, and some settings changes need a rebuild before Play unlocks.
- Mods are third-party and not vetted by Vesper. If you crash, try again with mods off.

**Hardware**
- Only AMD Radeon GPUs are supported. The launcher blocks NVIDIA and Intel.
- Occasional GPU crashes ("device removed" / "device hung") can still happen. Finish Build Cache, use AMD driver 26.11.2 or newer, close overlays, and turn off Frame Generation if it keeps happening. RX 7900-series cards have rare hangs that aren't explained yet.

---

## Reporting Bugs & Getting Help

**[Join the Vesper Fluxer server](https://fluxer.gg/vn3HEm5r).** Bug reports, help and updates all happen there.

1. **Send a report from the launcher.** This is best for crashes, stutter and low FPS.
   - Open the **Telemetry** tab, pick the run that went wrong, and press **Send Report**.
   - Connect your Fluxer account, or type your Fluxer username, and the report goes straight into the diagnosis queue.
   - If you're in the server, the bot DMs you what it finds. You can also press **Check diagnosis** in the launcher at any time.
   - The launcher offers this by itself when the game exits unexpectedly or a cache build fails.
   - Reports stay on your PC until you send them. Telemetry is never uploaded automatically.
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
