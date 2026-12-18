<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/hero-dark.svg?v=11">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/hero-light.svg?v=11">
  <img src="docs/media/hero-dark.svg?v=11" alt="Vesper v1.1.0 - AMD Radeon DirectX 12 Compatibility Runtime for Windows x64">
</picture>

<div align="center">

**[Join the Vesper community on Fluxer](https://fluxer.gg/vn3HEm5r)** for project updates, setup help, and AMD Radeon benchmark reports.

[![Release: v1.1.0](https://img.shields.io/badge/Release-v1.1.0-DC3E42?style=flat-square&labelColor=101216)](https://github.com/monte-alt/vesper/releases/latest)
[![GPU: AMD Radeon RDNA 2+](https://img.shields.io/badge/GPU-AMD%20Radeon%20(RDNA%202%2B)-DC3E42?style=flat-square&labelColor=101216)](#requirements)
[![Native Shaders: 307](https://img.shields.io/badge/Native%20Shaders-307%20SM%206.6-2EC27E?style=flat-square&labelColor=101216)](#whats-new-in-v110)
[![Distribution: Freeware Win64](https://img.shields.io/badge/Distribution-Freeware%20Win64-2EC27E?style=flat-square&labelColor=101216)](LICENSE)

**Windows x64 DirectX 12 compatibility and renderer-porting runtime for Xbox Series ("Scarlett") titles, built for AMD Radeon GPUs.**

[Download v1.1.0](https://github.com/monte-alt/vesper/releases/latest) · [Requirements](#requirements) · [What's New in v1.1.0](#whats-new-in-v110) · [Benchmarks](#benchmarks) · [Known Issues](#known-issues) · [Report a Bug](#reporting-bugs--getting-help) · [Credits](#credits)

</div>

---

> [!IMPORTANT]
> **Bring Your Own Lawful Dump.** Vesper ships zero game files, proprietary executables, decrypted assets, keys, or downloads. Everything runs locally against user-supplied files. Vesper is distributed as pre-built Windows x64 binaries through [GitHub Releases](https://github.com/monte-alt/vesper/releases/latest).

> [!NOTE]
> **Updating from v1.0.x or v0.9.3?** Press **Update** in the launcher, or extract `Vesper-v1.1.0-win64.zip` over your existing Vesper folder and replace files; your saves, settings, and installed mods stay intact. Run **Build Cache / Rebuild Cache** once after updating so the new native shaders and translator are cached (warming is much faster in v1.1.0).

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

DirectX 12 Agility SDK `1.621.0`, AMD FidelityFX `4.1.2` (FSR 4 / FSR 4 Lite / FSR 3.1), and Intel XeSS `3.0.2` (Super Resolution, Multi-Frame Generation, XeLL) are all bundled in the zip. NVIDIA and Intel GPUs are not supported yet.

---

## Getting Started

1. Download **`Vesper-v1.1.0-win64.zip`** from [Releases](https://github.com/monte-alt/vesper/releases/latest) and check it against **`SHA256SUMS.txt`**:
   ```powershell
   Get-FileHash .\Vesper-v1.1.0-win64.zip -Algorithm SHA256
   ```
2. Extract it to a local folder (for example `D:\Vesper\`).
3. Run **`VesperLauncher.exe`**, point **Paths** at your own game folder, and clear anything red in **System Prechecks**. The launcher checks your AMD driver version, ReBAR/SAM, SDKs, and Windows GPU timeout setting.
4. Open **Graphics** to run the quick **Calibration Studio** hardware check (it picks sensible defaults for your GPU, CPU, RAM, and monitor), then run **Build Cache** once.
5. Hit **Play**.

**Keys:** `~` in-game Control Center · `F3` performance HUD · `F12` screenshot · `F2` mouse look · full keyboard, mouse and controller bindings are in `CONTROLS.md`.

---

## What's New in v1.1.0

### Upscaling, Frame Generation & Pacing
- **Intel XeSS 3.0.2 bundled out of the box:** XeSS Super Resolution (recommended default on RX 6000 / RX 7000) and **Intel XeSS Multi-Frame Generation (2x, 3x, 4x)** with **XeLL** low latency.
- **AMD FSR 4.1.2 & FSR 4 Lite (INT8):** full FP8 FSR 4 on RX 9000, fast INT8 FSR 4 Lite option for older RDNA cards, FSR 3.1, and native TAA2.
- **Sharper upscaling:** pre-seeded negative mip LOD bias so FSR / XeSS stay crisp instead of softening textures.
- **Cleaner multi-frame pacing:** removed submission stalls, fixed fast-pan camera ghosting under FG, automatically suppresses title motion blur during FG (with an optional 0–10 post-FG slider), added a real GPU-finish HUD clock on `F3`, and added an opt-in **Adaptive Smooth** toggle.
- **Dedicated Low Latency option:** moved out of Window & Sync into its own Graphics row and defaulted to **Off** for the highest FPS and smoothest 1% lows (`On` and `Ultra` clearly show their FPS impact).

### Performance, Shaders & Stutter Fixes
- **307 native SM 6.6 replacement shaders** (220 new shaders added since v1.0.1) plus shader translator optimizations.
- **Much faster Build Cache:** single-process packed warming, a pre-seeded early pipeline list (`6,393` keys), and an isolated AMD driver shader cache folder so startup doesn't hang.
- **Major stutter & drop fixes:** pooled staging buffers (kills back-to-back 150–250 ms traversal hitches), fixed 16 GB+ VRAM texture-keep cliff drops, fixed a Bluetooth DualSense haptics polling loop that burned a full CPU core, render-thread CPU cuts, unbuffered RPF pre-flight reads, and **16x anisotropic filtering** on texture samplers.
- **Experimental VRAM Saver** toggle (Off by default under **Graphics → Advanced → Engine Tuning**) for tight 8–12 GB VRAM cards.

### Controllers & Input
- **Full Controller Configuration in Settings → Input & HUD:** live USB/Bluetooth/XInput detection plus a manual controller type selector (**DualSense**, **DualSense Edge**, **DualShock 4**, **Xbox / XInput**) that syncs two-way with the in-game `~` **Controller** tab.
- **DualSense & DualSense Edge:** native adaptive triggers (Engine / Synth, strength, softness, R2 vehicle throttle notch), USB 4-channel WASAPI + Bluetooth 3 kHz audio haptics with gain slider, RGB lightbar modes & custom color picker, LED brightness, player/mic LEDs, touchpad map/swipe gestures, 6-axis gyro aiming (ADS / Always), PlayStation button prompts, and **DualSense Edge back paddle** bindings.
- **DualShock 4 & Xbox:** enhanced rumble, DS4 lightbar/touchpad/gyro, Xbox vibration strength + impulse trigger blend.
- **Fixed DualSense car-entry crash**, added Light/Dark PC keycap styles, automatic cursor hide when using a controller, custom `~` **Keybinds** (with modifier combos), and `F12` screenshots (`Hide UI in Shots`).

### Launcher, Mods & Stability
- **Calibration Studio** hardware scan with 4 calibrated presets (**Performance**, **Balanced**, **Console**, **High**), live VRAM/RAM/FPS budget estimates, Home Quick-Launch controls, and detailed Benchmark run cards.
- **Mod Sandbox** (`AppContainer` isolation, cursor broker, PE checks) plus one-click **GTA VI Rich Presence** (Discord status bridged safely by the launcher with no third-party `.exe`).
- **Crash Diagnostics** (`Off / Light / Full`), single-instance launcher guard, fixed a resource-drop use-after-free crash, added a pool-walk hang guard, and fixed Low/Ultra RTGI flicker.

---

## Benchmarks

### v1.1.0 Standardized 5-Scene Stress Suite (`1440p Native · HW RT`, no upscaling, no FG)
Measured foreground on **Ryzen 7 5800X3D · Radeon RX 9070 XT 16 GB · 32 GB DDR4 · Windows 11**, `0` hitches >= 100 ms, `15/15` visual QA pass:

| Metric | v1.1.0 (`1440p Native · HW RT`) |
|---|---:|
| **Composite Avg FPS** | **42.36 FPS** |
| **1% Low** | **23.64 FPS** |
| **0.1% Low** | **19.74 FPS** |
| **P99 Frame Time** | **42.3 ms** |
| **Hitches >= 100 ms** | **0** |
| **Boot to Gameplay** | **32.1 s** |

### Community 7-Scene Benchmark (`v1.0.0` reference)
Launcher **7-Scene Benchmark**, **Console** profile, run by a community tester on **Ryzen 7 7800X3D · Radeon RX 9070 · 32 GB DDR5**:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/perf-progression-dark.svg?v=8">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/perf-progression-light.svg?v=8">
  <img src="docs/media/perf-progression-dark.svg?v=8" alt="Vesper 7-scene benchmark progression">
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

---

## Known Issues

**Performance**
- Your first session after installing streams textures more slowly while the local texture cache fills.
- The picture can pause briefly right after loading into a save while the surrounding area streams in.
- Setting **Low Latency** to `On` or `Ultra` trades FPS and 1% lows for slightly lower input lag — keep it `Off` for the smoothest performance.

**Controls**
- The Focus prompt says "hold C", but Focus is `T` (or `Shift` + `C`).

**Display**
- Ultrawide: the HUD sits at the screen edges, and the map cursor is slightly off (aim a little left). 32:9 is experimental. Only use ultrawide sizes on an ultrawide monitor.
- 3x and 4x Multi-Frame Generation work best when your base framerate stays at 30–40+ FPS.

**Launcher**
- Mods are third-party and not vetted by Vesper. If you crash, try again with mods off (or keep Mod Sandbox enabled).

**Hardware**
- Only AMD Radeon GPUs (RDNA 2 / 3 / 4) are supported. The launcher blocks NVIDIA and Intel GPUs.
- Occasional GPU crashes ("device removed" / "device hung") can still happen on some setups. Finish Build Cache, use AMD Adrenalin 26.11.2 or newer, close third-party overlays, and try turning Frame Generation off if it keeps happening.

---

## Reporting Bugs & Getting Help

**[Join the Vesper Fluxer server](https://fluxer.gg/vn3HEm5r).** Bug reports, help and updates all happen there.

1. **Send a report from the launcher.** This is best for crashes, stutter and low FPS.
   - Open the **Telemetry** tab, pick the run that went wrong, and press **Send Report**.
   - Connect your Fluxer account, or type your Fluxer username, and the report goes straight into the diagnosis queue.
   - If you're in the server, the bot DMs you what it finds. You can also press **Check diagnosis** in the launcher at any time.
   - For GPU crashes, set **Crash Diagnostics** to **Full**, reproduce the crash once, and send that report.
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
