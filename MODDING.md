# Vesper Modding Guide

For mod authors, and for the AI coding agents that package their mods, so a mod installs cleanly through the **Mods** tab in `VesperLauncher.exe`.

Everything here describes what Vesper 1.0.0 (launcher and runtime) actually does. Anything not confirmed from code is marked **(unconfirmed)**.

---

## 1. Summary

Vesper is a Windows DX12 runtime (`vesper.exe`) that runs the title inside its own process, plus a launcher (`VesperLauncher.exe`). The launcher's Mods tab installs a mod from one of four sources: a one-click catalog card, a GitHub repo link, a dropped `.zip`, or a `.zip` picked with **Choose a .zip**. It downloads or opens one `.zip`, works out where each file belongs relative to the folder that holds `vesper.exe`, and stores the result in a mod library. It then copies the files of every mod that is switched on into the `vesper.exe` folder. Vesper loads no mods itself and has no mod API. Your mod gets into the process the usual Windows way: a proxy DLL (such as `xinput1_4.dll` or `version.dll`) placed next to `vesper.exe`, or a loader such as VISE that loads `.asi` plugins. **There is no manifest file.** The launcher reads only file names, folder layout, the zip and release names, and a few byte patterns inside your DLLs.

Paths in this guide:

| Name | Default location | Meaning |
|---|---|---|
| install folder | folder holding `VesperLauncher.exe` | |
| `vesper\` | `vesper\` inside the install folder | the folder holding `vesper.exe`. Mods are copied here. |
| `vesper\mod-library\` | | the launcher's mod library |

If the user moves `vesper.exe` in **Settings > Paths**, the copy target follows `vesper.exe`, and the library follows the configured Vesper root.

---

## 2. Quick checklist

- [ ] Ship **one Windows `.zip`** (not `.7z`, `.rar` or an installer). It must contain at least one `.asi` or `.dll`.
- [ ] Inside the zip, put your files in a folder named **`vesper/`**, laid out exactly as they should sit next to `vesper.exe`. This is the most reliable layout (see 3.2).
- [ ] Name the zip `YourMod-1.2.3-windows-x64.zip` and use the same version number in the release tag `v1.2.3`.
- [ ] Publish it as an **asset on a GitHub release**. The automatic "Source code" zips don't count.
- [ ] Don't ship any protected file (section 5). Ship no `.exe`, `.bat`, `.cmd`, `.ps1`, `.py`, `.msi` or `.lnk` that the mod needs at runtime, because these are never installed.
- [ ] Load through a proxy name that `vesper.exe` imports (`xinput1_4.dll`, `version.dll`, `winmm.dll`; see section 8), or ship it as a VISE plugin. Don't ship `dxgi.dll`, because that slot belongs to ReShade.
- [ ] Don't use a repo name that matches another mod's id (`vise`, `menyoo-dx12`, `modmee`, or any mod the user already has).
- [ ] Optional: publish a `SHA256SUMS.txt` asset with a line for your zip.

---

## 3. How to distribute

### 3.1 GitHub releases

The user pastes any of these into the Mods tab:

| Input | Read as |
|---|---|
| `https://github.com/owner/repo` | `owner/repo` |
| `github.com/owner/repo/` | `owner/repo` |
| `https://github.com/owner/repo/releases/tag/v1.0` | `owner/repo`. The path after the repo is ignored, so the newest release is installed, not that tag. |
| `owner/repo` | `owner/repo` |

Owner and repo may contain only `A-Z a-z 0-9 - _ .`. Only `github.com` links are accepted, and the repository must be public.

**Choosing the release:**
1. The launcher reads the **10 most recent releases** (`GET /repos/{owner}/{repo}/releases?per_page=10`, without signing in). Drafts are ignored.
2. It takes the newest **non-pre-release** that has a usable asset. If none of those has one, it takes the newest **pre-release** that does.
3. A release with no usable asset is skipped. If no release has one, the install fails with "has no Windows .zip in its releases".

**Choosing the asset** (for any repo that isn't a catalog entry):
1. The asset name must end in `.zip` (any case).
2. It is dropped if its lower-cased name **contains** any of `linux`, `macos`, `darwin`, `sdk`, `source`, `src`, `symbols`, `pdb`, `debug`, `aarch64`, `arm64`. These are substring matches, so `MyMod-debugfix.zip` is dropped too.
3. Each remaining zip gets a score: contains `vesper` +8, `win` +4, `x64` +2, `runner` +1. The highest score wins. On a tie, the asset listed **last** wins.

| Release assets | Picked |
|---|---|
| `MyMod-1.2.0-windows-x64.zip`, `MyMod-SDK-1.2.0-windows-x64.zip`, `MyMod-linux.tar.gz` | `MyMod-1.2.0-windows-x64.zip` |
| `MyMod-1.2.0-vesper.zip`, `MyMod-1.2.0-windows-x64.zip` | `MyMod-1.2.0-vesper.zip` (score 8 beats 6) |
| only `MyMod-src.zip` | nothing; install fails |

Best practice: attach **one** player zip with `windows-x64` (or `vesper`) in its name, and give SDK or source zips names that contain `sdk` or `src`.

**Limits and checks:**
- The download must be 512 MiB or less (checked against both the listed size and the bytes received).
- **Checksums:** if the release has an asset whose name contains `sha256` (any case), the launcher downloads the first such asset. It reads lines of the form `<64 hex chars> <file name>` (a leading `*` before the name is allowed). If a line names the chosen zip and the hash differs, the install stops and nothing is installed. If no line names the zip, nothing is checked.
- GitHub's limit for clients that aren't signed in is shared by everything on the user's PC. When GitHub refuses, the user is told to try later or drop the zip by hand.

**Name and version shown:** the mod's name is the **repo name**, and its version is the release **tag**.

### 3.2 Zip files (dropped or chosen)

The file must have a `.zip` extension. If its name matches a catalog entry's pattern, it is installed as that catalog mod (see 6.2). Otherwise these rules apply.

**Name and version from the file name.** The version is the first match of `v?<digits>(.<digits>)+` with an optional `-alpha|-beta|-rc|-pre|-preview` suffix, or `local` if there is none. The name is the file name with everything from the version onward removed, and `_` and `-` turned into spaces.

| Zip file name | Name | Id | Version |
|---|---|---|---|
| `Cool_Mod-v1.2.3-windows-x64.zip` | `Cool Mod` | `cool-mod` | `1.2.3` |
| `CoolMod-2.0.zip` | `CoolMod` | `coolmod` | `2.0` |
| `CoolMod.zip` | `CoolMod.zip` | `coolmod-zip` | `local` |

Always put a version in the zip name. Zip installs are **never checked for updates** (section 7).

**Rules that apply to every zip:**
- An entry with an absolute path, a drive letter or `..` makes the launcher **refuse the whole zip**.
- Entries inside `__MACOSX` or inside any file or folder whose name starts with `.` are ignored. For example, `plugins/.disabled/x.asi` and `.github/...` are skipped.
- The files it keeps may add up to 2 GiB at most.
- After filtering, at least one `.asi` or `.dll` must remain, or the install fails with "Nothing to install was found in this zip".

**Layout detection (Auto), in this order:**

1. **A `vesper` folder wins.** If any folder in the zip is named `vesper` (any case, at any depth), the shortest such path is used as the `vesper.exe` folder. Only files under it are installed, and **everything outside it is ignored**.
2. **Otherwise, the deepest common folder of the payloads becomes the root.** The launcher finds the deepest folder that contains every `.asi` and `.dll`, then backs out of any trailing `plugins` or `scripts` folders so those names are kept. That folder is mapped to the `vesper.exe` folder. **Files outside it are silently left out.**
3. **Documentation, source and tools are removed** (table below).

What is never installed (all checks ignore case):

| Rule | Examples |
|---|---|
| Name starts with `readme`, `license`, `licence`, `changelog`, `changes`, `credits`, `notice`, `copying`, `sha256sums`, `install`, `authors` or `third_party_notices`, **and** the extension is none, `.md`, `.txt`, `.pdf`, `.png`, `.jpg`, `.jpeg`, `.gif`, `.url` or `.html` | `README.txt`, `LICENSE`, `install_notes.txt`, `credits.png` |
| Any `.md` at the root of the mapped layout | `USAGE.md` |
| Anything under a top folder named `source`, `src`, `docs`, `doc`, `licenses`, `licences`, `sdk`, `include`, `tools`, `examples-src`, `.github` or `relay` | `tools/config-ui.exe`, `docs/…` |
| Extension `.rs`, `.c`, `.cpp`, `.h`, `.hpp`, `.lock`, `.def`, `.cmake` or `.pdb` | `mod.pdb` |
| Extension `.bat`, `.cmd`, `.ps1`, `.sh`, `.py`, `.exe`, `.msi` or `.lnk` (anywhere) | `Install.cmd`, `helper.exe` |
| A protected name (section 5) | `SDL3.dll` |

**Good trees:**

```text
CoolMod-1.2.3-windows-x64.zip
└── vesper/                  <- rule 1: this is the vesper.exe folder
    ├── xinput1_4.dll        -> vesper\xinput1_4.dll
    ├── coolmod.ini          -> vesper\coolmod.ini
    └── coolmod/data.bin     -> vesper\coolmod\data.bin
README.md                    (ignored: outside vesper/)
```

```text
CoolMod-1.2.3.zip
└── CoolMod-1.2.3/           <- wrapper folder, stripped (rule 2)
    ├── plugins/coolmod.asi  -> vesper\plugins\coolmod.asi
    ├── plugins/coolmod.ini  -> vesper\plugins\coolmod.ini
    ├── README.md            (ignored)
    └── install.bat          (ignored)
```

**Bad trees:**

```text
CoolMod.zip
├── bin/coolmod.asi          -> vesper\coolmod.asi (root became "bin")
└── config/coolmod.ini       LOST: outside the root, silently left out
```

```text
CoolMod-src.zip              rejected: no .asi or .dll ("looks like source code")
└── src/main.cpp
```

```text
CoolMod.zip
├── vesper/x.asi             only this is installed (rule 1)
└── scripts/y.luau           LOST: outside vesper/
```

---

## 4. Where files end up

| Stage | Location |
|---|---|
| Download and unpack (temporary) | `vesper\mod-library\dl-*\` (deleted afterwards) |
| Library copy of your mod | `vesper\mod-library\<id>\files\…`, laid out exactly as it will sit next to `vesper.exe` |
| Installed-mods list (launcher state, not a manifest) | `vesper\mod-library\mods.json` |
| GitHub latest-release cache (1 hour) | `vesper\mod-library\catalog-cache.json` |
| Live copy the game loads | `vesper\<same relative path>` |
| Record of what the launcher copied in | `vesper\vesper-mods.deployed.json` (file, mod id, size, modified time) |
| A user's own file that your mod replaced | moved to `vesper\mod-library\_replaced\<path>`, then put back when your mod goes off or is removed |
| Hand-installed files switched off in the tab | `vesper\mod-library\_parked\<path>` |

**Mod id:** catalog mods use the catalog id. A GitHub mod uses its repo name, and a zip uses the name from its file name. The id is lower-cased, every character other than `a-z` and `0-9` becomes `-`, and it is cut to 48 characters. **Installing anything with an id that is already installed replaces that mod.** For example, a repo `someone/VISE` would replace the catalog VISE.

**When the `vesper\` folder is updated ("sync"):**

| Event | What happens |
|---|---|
| Install, update, switch on/off (game not running) | Synced **at once** |
| Same, while the game or a benchmark is running | Saved. Applied at the next Play. |
| **Play** | Synced just before `vesper.exe` starts. Every mod that is on and has its requirements on is copied in, and the rest are taken out. |
| **Benchmark** | Every Mods-tab file is taken out before the run. They stay out until the next Play or the next change in the Mods tab. |
| Remove | Refused while the game is running. Otherwise the files are taken out, then `mod-library\<id>\` is deleted. |

**Copy rules:**
- A file is copied when it is missing, or when it is still the launcher's untouched copy and the library version changed.
- If a file **the launcher didn't put there** already exists at the same path, the launcher compares them. If it is identical, it is adopted. If it differs, it is moved to `_replaced\`, and the copy notes this in the log ("set aside your own …").
- **Settings files** are those ending in `.ini`, `.json`, `.toml`, `.cfg`, `.conf`, `.yaml`, `.yml` or `.xml`. If the game or user changed one in `vesper\`, which is detected by size or modified time, it is **not** overwritten. When the mod is switched off it is copied back into the library first, so the user's settings survive off/on. On an update, a settings file that exists in both the old and the new version keeps the user's copy over your new default.
- Only files in your zip are tracked. **Files your mod creates at runtime** (logs, caches, new configs) are not removed when the mod is switched off or removed.
- Empty folders left behind after removal are deleted.

**Two mods shipping the same path:** one copy wins. A dependency beats the mod that requires it. Otherwise the mod installed first wins. If the same proxy DLL name shows up in two unrelated mods, the second install gets a note saying the first one keeps its copy.

---

## 5. Files you must not ship or overwrite

The launcher silently skips these at unpack and never copies them into `vesper\`. Names are matched without regard to case. This is the launcher's exact list:

**At any depth in your layout:**
`sdl3.dll`, `d3d12core.dll`, `d3d12sdklayers.dll`, `vcruntime140.dll`, `vcruntime140_1.dll`, `msvcp140.dll`

**Anything inside these top folders:**
`d3d12/`, `fsr/`, `native-shaders/`, `telemetry/`, `reshade/`, `mod-library/`, `cache/`

**These names at the top level:**
`vesper.exe`, `vesperlauncher.exe`, `launcher.json`, `launcher-probes.json`, `vesper.toml`, `sdl3.dll`, `msvcp140.dll`, `vcruntime140.dll`, `vcruntime140_1.dll`, `d3d12core.dll`, `reshade.ini`, `vesper-mods.deployed.json`, and any name starting with `vesper.exe.`

**Also avoid these** (they are not on the protected list, but they collide with Vesper or with other mods):

| Name | Why |
|---|---|
| `dxgi.dll` | The launcher's ReShade feature stages its own `dxgi.dll` next to `vesper.exe`. The catalog installs Menyoo DX12's `dxgi.dll` as `version.dll` for this reason. |
| `d3d12.dll` | `vesper.exe` uses the D3D12 Agility SDK in `vesper\D3D12\`. A proxy here sits in Vesper's graphics path. |
| `xinput1_4.dll` | VISE loads through this name. If you ship it, your mod can't run alongside VISE. |
| `data/…` | `vesper\data\` is the default folder for Vesper's own data. It isn't protected (unconfirmed whether anything there could be harmed). |

---

## 6. Dependencies and requirements

### 6.1 There is no way to declare them

The launcher reads **no manifest**. No `mod.json`, `vesper.json` or similar file is parsed. (`vise-bundle.json` in VISE's zip is VISE's own file. The launcher only copies it.) A mod gets requirements in only two ways:

1. **Catalog entries** list them in the launcher's built-in catalog. For example, Modmee Character Editor requires `vise`.
2. **Automatic detection**, which can only detect a **VISE** requirement. Your mod is marked as needing VISE if any of these is true:
   - it contains a `.luau` file (anywhere);
   - any of its `.asi` or `.dll` files contains the bytes `vise_plugin_init` (VISE's plugin entry export) or the file name of VISE's hook DLL. VISE's own files (its hook DLL, `vise_core.dll` and `xinput1_4.dll`) are skipped by this check.

   Detection is off for a zip that contains `vise_core.dll` (that zip is VISE itself).

### 6.2 What happens when VISE is detected (non-catalog mods)

- The launcher adds `vise` to the mod's requirements. If VISE isn't installed, it downloads VISE from the catalog. If VISE is installed but off, it switches VISE on.
- The files are re-homed for VISE:
  - `.asi` files at the top level, or directly in `mods/`, are moved to `plugins/<name>.asi`;
  - a folder named after such a plugin (`Foo/` beside `Foo.asi`) is moved to `plugins/Foo/`;
  - `.luau` files at the top level are moved to `scripts/`;
  - bundled copies of VISE's own files (its hook DLL, `vise_core.dll`, `xinput1_4.dll`) are dropped.
- Any file at the same relative path as one VISE already provides is dropped. VISE's copy is used.

So, for a VISE plugin: ship `plugins/YourMod.asi` (plus `plugins/YourMod/...` for data) and `scripts/*.luau`, and **don't** bundle VISE's own files.

### 6.3 Switching and removal

- Switching a mod on also switches on everything it requires, down the whole chain.
- Switching a requirement off leaves the mods that need it switched on but **idle**. They show "Waiting for …" and their files are not copied in.
- Removing a requirement warns the user that its dependents will stop loading.

### 6.4 Catalog entries (for reference)

| Id | Repo | Asset the launcher takes | What is installed |
|---|---|---|---|
| `vise` | `letilav0/VISE` | `^VISE-Runner-Bundle-\d+(\.\d+){1,3}-windows-x64\.zip$` | `xinput1_4.dll`, `vise_core.dll`, VISE's hook DLL, `vise-bundle.json`, `vise.ini`, `profiles/`, `plugins/`, `scripts/`, `mods/` |
| `menyoo-dx12` | `joeplenty/menyoo-dx12` | `^Menyoo-DX12-v[\d.]+-Windows-x64\.zip$` | `dxgi.dll` installed **as `version.dll`**, plus `menyooStuff/` |
| `modmee` (requires `vise`) | `Modmee/modmee-character-editor` | `^ModmeeCharacterEditor-[\d.]+\.zip$` | `plugins/` only |

Catalog mods use an exact file map: one wrapper folder is stripped, and unmapped files are left out. If you maintain one of these mods, **keep your asset names matching these patterns.** A renamed asset stops one-click install and updates until the launcher is updated. Adding a mod to the catalog needs a launcher release.

---

## 7. Updates

- Update checks only cover mods installed **from GitHub**. That includes catalog mods, and dropped zips whose name matches a catalog pattern.
- The launcher checks GitHub on opening the Mods tab (results are cached for 1 hour) and again on **Check for updates**. It picks the latest release with the same rules as install (section 3.1) and compares that release's **tag** with the installed version.
- **Comparing versions:** the numbers in both strings are compared (leading `v` and leading zeros ignored), plus whether the string contains `rc`, `beta` or `pre`. The table shows the effect.

| Installed | Latest tag | Update shown? |
|---|---|---|
| `v1.2.3` | `1.2.3` | no |
| `v1.2.3` | `v1.2.4` | yes |
| `v1.2.0-rc.2` | `v1.2.0` | yes |
| `v1.2.0-alpha` | `v1.2.0` | **no** (`alpha` isn't one of the words checked) |
| `1.2` | `1.2.0` | yes (numbers differ in count) |

- **Update** reinstalls from the repo, which replaces `mod-library\<id>\files\`. The mod's on/off state is kept. So are settings files the user changed that exist in both versions.
- Use plain, increasing tags (`v1.2.3`). If your pre-release tags use `alpha`, include a number that changes between releases.

---

## 8. Runtime notes

**How mod code gets in.** Vesper has no ASI loader and exports no API for mods. The only exports of `vesper.exe` are the Agility SDK's `D3D12SDKPath` and `D3D12SDKVersion`. Mod code enters the process through the normal Windows DLL search: a DLL named like a system DLL that `vesper.exe` imports, placed next to `vesper.exe`, is loaded first.

| Proxy name next to `vesper.exe` | Loaded? |
|---|---|
| `xinput1_4.dll`, `version.dll`, `winmm.dll`, `dxgi.dll`, `d3d12.dll` | Yes: the 1.0.0 `vesper.exe` imports these directly. (`SDL3.dll` also imports `winmm.dll` and `version.dll`.) |
| `dinput8.dll`, `dsound.dll`, `winhttp.dll`, `wininet.dll`, `d3d11.dll`, `xinput1_3.dll`, `xinput9_1_0.dll` | **(unconfirmed)** Not imported by `vesper.exe` or `SDL3.dll`. The launcher still treats them as loader names. |

- `.asi` files load only if a loader loads them, such as VISE (`xinput1_4.dll`), which scans `plugins/`.
- The title's own calls to load DLLs go through Vesper. Windows DLLs that the title may use are loaded **only from System32**, and other host DLLs (for example `wininet.dll`) are refused. A proxy in `vesper\` is therefore loaded by `vesper.exe`, not by the title's own calls.
- The process is `vesper.exe`, and the title's executable is mapped into it by Vesper. In host code, `GetModuleHandle(NULL)` returns `vesper.exe`, not the title. How a mod should locate the title image is not documented by Vesper **(unconfirmed)**. Follow your loader's documentation (VISE's docs list Vesper as supported).

**ReShade.** The launcher's ReShade option copies ReShade as `vesper\dxgi.dll` at Play and writes a marker file `vesper\.vesper-managed-reshade`. It never overwrites a `dxgi.dll` it didn't place. `VESPER_RESHADE=1` only changes a log line in the runtime (`post-FX proxy active …`); it doesn't load anything. To coexist with ReShade, **use a proxy name other than `dxgi.dll`**.

**Benchmarks run without Mods-tab mods.** Before a benchmark, the launcher takes out every file it copied in, and also unstages its managed ReShade. Files a user put in `vesper\` by hand are **not** taken out (see the note in section 9).

**How mods show up in logs and crash reports.** About 5 seconds after start, the runtime logs one warning line for each DLL or `.asi` in the process that doesn't belong to Windows, the GPU driver or Vesper. Each module that loads later gets its own line within about 2 seconds of loading:

```text
WARN vesper_loader::foreign: third-party module in the process name=vise-menu.asi kind="ASI plugin (a mod)" place="the Vesper folder"
WARN vesper_loader::foreign: third-party module loaded into the process later name=vise_core.dll kind="unknown" place="the Vesper folder" after_s=640
```

- Only the **file name** and the kind of folder are recorded (`the Vesper folder`, `Program Files`, `AppData` or `another folder`), never a full path.
- `kind` is guessed from the file name:

| Name | `kind` |
|---|---|
| `*.asi` | `ASI plugin (a mod)` |
| `dxgi.dll` or `*reshade*` | `ReShade or another dxgi.dll proxy` |
| `winmm`, `dinput8`, `version`, `d3d11`, `d3d12`, `xinput1_3`, `xinput1_4` or `dsound` `.dll` | `proxy DLL (often a mod or ASI loader)` |
| anything else | `unknown` |

- Every crash report ends with `third-party modules: name (kind, from place[, loaded N s in]); …`, or `none`.
- The launcher copies these into the run summary under `[THIRD-PARTY MODULES IN THE GAME]`. When a run crashes, it says mods may be the cause; a lone `dxgi.dll` is not counted.

Give your DLLs distinctive file names so users and reports can tell your mod apart.

---

## 9. Testing your mod with Vesper

1. Build the release zip exactly as you will publish it.
2. In the launcher, open **Mods**, then drop the zip on the page or use **Choose a .zip**. Read the message: it lists the version, anything also installed (such as VISE), and notes such as "placed in VISE's plugins folder" or "set aside your own …".
3. Click **Mod library** and open `mod-library\<id>\files\`. It must look exactly as you want `vesper\` to look. If a file is missing, it was filtered out (section 3.2 or 5).
4. Press **Play**. The launcher log shows `Mods: N file(s) copied in, M taken out …`.
5. Check the logs:

| What | Where (defaults) |
|---|---|
| Runtime console output for a Play session | `vesper\telemetry\runs\<run id>\drive_telemetry.log`, and `summary.txt` beside it (not written by the **Clean Play** profile) |
| Crash log | `crashes.log` in the runtime's data folder: `vesper\data\<title id>\crashes.log`, or under `%LOCALAPPDATA%\vesper\data\` if that is where the user's data lives |

   Search the log for `third-party module` to confirm your DLL was loaded and when.
6. Test switching the mod off and on, **Remove**, and a benchmark. After each, `vesper\` should hold none of your files except ones your mod created at runtime.
7. To test the GitHub path, publish a pre-release and paste the repo link. A pre-release is only picked when no stable release in the last 10 has a usable zip.

**Hand-installed files.** `.asi` files in `vesper\`, `vesper\plugins\` or `vesper\scripts\`, and top-level proxy DLLs other than `dxgi.dll`, show up under **Found in your Vesper folder**. Switching one off moves it to `mod-library\_parked\`. These files are not removed for benchmarks.

---

## 10. Instructions for your AI agent

Copy this block into your agent's prompt:

```text
TASK: Package this mod so the Vesper launcher's Mods tab installs it correctly.
FACTS (Vesper 1.0.0; no manifest file is read; do not create one for the launcher):
1. Deliver exactly ONE .zip. Name: <ModName>-<X.Y.Z>-windows-x64.zip. Publish it as a GitHub
   release asset; tag v<X.Y.Z>. The asset name must not contain: linux macos darwin sdk source
   src symbols pdb debug aarch64 arm64. Other zips in the release: put "sdk" or "src" in their names.
2. Zip layout: put every runtime file under a top folder "vesper/", laid out exactly as it must
   sit next to vesper.exe. Files outside "vesper/" are ignored.
3. At least one .asi or .dll is required. No absolute paths, no "..", no names starting with ".".
4. Never shipped (silently dropped): .exe .bat .cmd .ps1 .sh .py .msi .lnk .pdb .c .cpp .h .hpp
   .rs .lock .def .cmake; anything under top folders source src docs doc licenses licences sdk
   include tools examples-src .github relay; any .md at the top; readme*/license*/changelog*/
   credits*/notice*/install*/authors* etc. with .txt/.md/.pdf/.png/.jpg/.html/no extension.
   The mod must not need any of these at runtime.
5. Protected (never installed): sdl3.dll d3d12core.dll d3d12sdklayers.dll vcruntime140.dll
   vcruntime140_1.dll msvcp140.dll (any depth); folders d3d12/ fsr/ native-shaders/ telemetry/
   reshade/ mod-library/ cache/; top-level vesper.exe vesperlauncher.exe launcher.json
   launcher-probes.json vesper.toml reshade.ini vesper-mods.deployed.json vesper.exe.*
6. Loading: Vesper has no ASI loader and no mod API. Standalone mods use a proxy DLL that
   vesper.exe imports: xinput1_4.dll, version.dll or winmm.dll. Do NOT use dxgi.dll (ReShade)
   or d3d12.dll. xinput1_4.dll belongs to VISE; using it conflicts with VISE.
7. VISE plugins: ship vesper/plugins/<Mod>.asi, vesper/plugins/<Mod>/<data>, vesper/scripts/*.luau.
   Do NOT bundle any of VISE's own files (xinput1_4.dll, vise_core.dll, VISE's hook DLL).
   The launcher detects VISE (export vise_plugin_init, an import of VISE's hook DLL, or any
   .luau) and installs VISE itself.
   No other dependency can be declared.
8. Config files (.ini .json .toml .cfg .conf .yaml .yml .xml) that users edit are preserved
   across off/on and updates. Files the mod creates at runtime are never cleaned up; keep
   them inside the mod's own folder.
9. The GitHub repo name becomes the mod id (lower-case, non-alphanumerics -> "-"). It must not
   equal vise, menyoo-dx12 or modmee.
10. Optional: add a release asset SHA256SUMS.txt with a line "<sha256>  <zip name>".
11. Limits: download <= 512 MiB; unpacked <= 2 GiB.
12. Benchmarks run with all Mods-tab mods removed; Play copies them back.
VERIFY: unzip and list files; confirm everything is under vesper/, at least one .asi/.dll,
nothing from rules 4-5, no dxgi.dll/d3d12.dll, and the version in the zip name matches the tag.
```

---

## 11. Questions and the one-click catalog

Ask in the **[Vesper Fluxer server](https://fluxer.gg/vn3HEm5r)**. That's also where to ask about getting a mod into the Mods tab's one-click catalog, which needs a launcher release. Report a launcher install problem with your mod using `!bug` there.

---

## 12. Disclaimer

Vesper doesn't make, maintain, review or vet any mod, including the ones in the one-click catalog. Mods are downloaded from their authors' GitHub pages and run their own code with the user's permissions. Support for a mod comes from its author. If the game crashes or misbehaves, switch mods off first. Run and crash reports list the third-party modules that were loaded.
