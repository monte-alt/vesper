# Vesper 2.0 beta

**Open to everybody, and a lot faster.** Here is what you get, and how to switch.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/beta-2.0-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/media/beta-2.0-light.svg">
  <img src="docs/media/beta-2.0-dark.svg" alt="City driving: Vesper 2.0 beta compared with v1.2.1">
</picture>

Three fixed city drives, the average of two runs each, on one PC: the renderer v1.2.1 uses against the new one. Other PCs will differ. If you try it, type `!stats` on [Fluxer](https://fluxer.gg/vn3HEm5r) and show us yours.

## How to get it

1. Update Vesper to **[v1.2.2](https://github.com/monte-alt/vesper/releases/latest)**.
2. In the launcher, open **Settings → App & Updates** and press **Beta**.
3. Connect a free Fluxer account and press **Switch to Beta**. It installs by itself.

Your saves, settings and mods stay. **Release** in the same place takes you back at any time.

> [!IMPORTANT]
> **Before you switch**
> - You need **10 GB** of free space on the drive of your Cache folder.
> - The first start prepares shaders once. That can take **15 minutes or more**. It has not frozen, let it finish.
> - It is a beta. It can crash or look wrong in places.
> - After each session a report is sent: logs, settings and pictures of problems, never your saves. You can switch that off.

---

# Everything new since v1.2.1

## Speed
- **A new renderer.** It draws the game with far less work for your processor, so you get more FPS and much steadier ones.
- **Fewer hitches on your first drive.** About 5,300 shaders that city driving needs are now loaded before you play, not on the road.
- **Smoother frames on processors with 8 cores or more.**
- **XeSS Frame Generation costs your graphics card less.**
- **The game rests when you tab out.** It drops to 15 FPS behind another window and is back at full speed at once. Pick another limit, or turn it off, in the `~` menu under **Perf**.

## NVIDIA RTX
- **Vesper now runs on RTX cards**, from the RTX 20 series up.
- **DLSS and DLAA** are built in, and DLSS is the default there.
- **DLSS Frame Generation**, up to 6x. On RTX 20 and 30 the launcher fetches the extra files it needs. RTX 30 works, RTX 20 has not been tried yet.
- **NVIDIA Reflex** is what Low Latency uses on these cards.
- The launcher and the `~` menu turn green on NVIDIA. You can switch that off.

## Picture
- **Five presets:** Performance, Balanced, Console, High and Pro. Each one now looks the same on every PC.
- Cars no longer vanish from reflections and shadows in busy streets.
- Power cables no longer flicker with FSR, XeSS or DLSS.
- **High and Pro:** smoother fog and lamp beams, and trees keep their shape in reflections. **Pro** also keeps the sun's shadows sharp.
- **Heat haze switch:** turn off the shimmering air over hot roads.
- **Frame generation is easier to set:** pick the kind first, then how many frames.
- **Vesper NR (AMD):** neural rendering as an experiment, in its own tab of the `~` menu. It costs a lot of FPS and is off unless you turn it on.

## Keyboard, mouse and controller
- **Every action has its own key**, instead of keys that press controller buttons.
- **Change any key, mouse button or controller button** in **Settings**. Keyboard and mouse changes work while the game runs, and the hints in the game show your keys.
- **Some keys moved:** map `M`, camera `V`, horn `H`, headlights `L`, interact `E`, handbrake `Space`, ability `Caps Lock`.
- **The mouse works everywhere:** menus, map, phone, weapon wheel and minigames. Hold the left button to steer with it.

## Report a bug with F9
- Press `F9` when something looks wrong. Press it again within 10 seconds to describe it right there.
- The new **Reports** tab in the launcher shows what became of it: received, being looked at, fixed.
- Menyoo uses `F9` too. If you have it, change one of them in `~`, **Keybinds**.

## Mods
- **More VISE mods work with the Mod Sandbox on:** replaced models, archives and other files now load.
- Vesper waits for VISE before the game starts, so these mods no longer load only sometimes.

## Launcher
- **A new look**, and a Release / Beta switch that leads you through each step.
- **A fairer benchmark:** nothing blocks the road, no police, and you can compare two runs. Don't compare its scores with those from 1.2.1.
- **Your own FPS card:** connect Fluxer, play, then type `!stats` on our server. It shows your PC, your FPS and your playtime.
- **Shared FPS:** the launcher asks first. No name and no account is sent.

## Known issues
- New areas can hitch for a moment the first time.
- NVIDIA cards with 8 GB can run out of memory and stutter. Try **Performance**.
- The small pictures of decals in the vehicle shop can be empty.
- We test on an RX 9070 XT. **RX 6000, RX 7000 and NVIDIA have been tried by few people**, so your reports help most there.
- **Something wrong with the new renderer?** **Settings**, **Renderer**, **Old (fallback)** brings back the one from 1.2.1. Please send a report first.
