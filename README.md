# RX5700XT-Larp

**larp for the AMD Radeon RX 5700 XT (RDNA 1)**: a build of the
[larp](https://github.com/larpcity/larp) / [VIctory](https://github.com/Marvisak/VIctory) compatibility layer,
which runs an Xbox Series title natively on Windows from files the user supplies. This build is for
**graphics cards without mesh shaders, barycentrics or ray tracing**. It is developed and tested on an
**RX 5700 XT 8 GB with an i5-12400F and 16 GB of RAM**.

**This repository contains no game files, code or assets.** You need your own copy of the game. It is
not affiliated with or endorsed by the game's developer or publisher.

| | |
|---|---|
| **Card** | AMD Radeon RX 5700 XT (RDNA 1, D3D12 mesh shader tier 0) |
| **Frame rate** | about **22 fps** in a heavy street (1080p, FSR Quality), GPU-bound; rooms higher |
| **Mesh shaders** | emulated as compute passes plus our own draws ("mesh records", batched) |
| **Version** | `1.0.7`, based on larp-amd ([CHANGELOG](CHANGELOG.md)) |

### Quick start

```powershell
git clone https://github.com/ahmedahah4/RX5700XT-Larp.git
cd RX5700XT-Larp
.\build-rx5700xt.cmd                      # fat LTO, AVX2 CPU (x86-64-v3)
.\play-rx5700xt.cmd "C:\path\to\game_scarlett_master.exe"
```

Before the first start, add the Agility SDK and FSR DLLs as described in
[Running on an RX 5700 XT](#running-on-an-rx-5700-xt).

---

## Documentation Hub

| Guide | What It Covers |
|---|---|
| **[AMD Radeon RX 5000 (RDNA 1)](#amd-radeon-rx-5000-rdna-1)** | What this branch does on cards without mesh shaders, barycentrics or ray tracing; running on an RX 5700 XT; status and known issues |
| **[CHANGELOG](CHANGELOG.md)** | Every change of this fork, with the runs that measured it |
| **[Setup, Quick Start & Save Migration](docs/setup-and-quickstart.md)** | Required `Larp\` folder structure, `nv-profile`, VRAM presets (`series-s` vs `series-x`), laptop iGPU fix, save transfers, AmericasLauncher |
| **[Troubleshooting, Exit Codes & Crash Offsets](docs/troubleshooting-and-crashes.md)** | Instant fixes for `-2005270523`, `-1073741819` (AMD), `-1073740791` (`WaterTarget`), `-2147483645` (`+0x3e42541`, `+0x247af2d`, etc.) |
| **[Controls, Mouse & Keyboard, DualSense & Mods](docs/controls-and-input.md)** | Raw Input mouse capture, default PC GTA keys, custom [`controls.example.ini`](docs/controls.example.ini), native DualSense USB/BT, `mods\` loader |
| **[Community FAQ (Q&A)](docs/faq.md)** | Why RAM/FPS is better (UMA), Ray Tracing & resolution defaults, 5–10 min 8 GB crash fix, Profile Inspector `victory.exe` mistake, building from source |
| **[CLI & Environment Variables Reference](docs/environment-variables.md)** | Every `larp.exe` command and `LARP_*` environment switch, the RDNA 1 ones included |
| **[RX 5700 XT GPU hang log](docs/rx5700xt-records-hang.md)** | The 18 runs that found and fixed the `DXGI_ERROR_DEVICE_HUNG` in draws of mesh records |
| **[Project map](PROJECT-MAP.md)** | Where each part of the layer lives, for anyone changing the code |
| **[Notes in Arabic](docs/ar/)** | Hardware, RDNA 1 architecture, technologies, porting plan, software RT evaluation and [mesh shader research](docs/ar/MESH-RESEARCH-AR.md) |
| **[Mesh records cost on the RX 5700 XT](docs/plano-2026-12-08-mesh-records.md)** (pt-BR) | Measured runs play23–play40: where the frame's time goes and what each change gave |
| **[Old Wolf v0.3.3 review](docs/oldwolf-v0.3.3-review.md)** | What an RX 580 fork of VIctory fixed, and what of it applies here |

---

## AMD Radeon RX 5000 (RDNA 1)

The RX 5700 XT has shader model 6.8 and resource binding tier 3, but none of three D3D12
features the console's programs use. On such a card the layer answers each by itself (from the
card's own caps); the switches force the same on other cards, for testing.

| Missing on the card | What the layer does instead | Switches |
|---|---|---|
| **Mesh shaders** (tier 0) | Every mesh program is translated a second way, as a compute program that writes what it outputs into a buffer of ours (**mesh records**); a vertex shader of ours draws those records with the game's pixel shader. Indirect mesh executions are run in batches, and the barriers between a part's compute pass and its draw name their stages. | `LARP_MESH_RECORDS=1`, `LARP_MESH_RECORDS_MB` (128), `LARP_MESH_RECORDS_BATCH` (32), `LARP_MESH_RECORDS_SYNC` |
| **Barycentrics** | Pixel programs that read `SV_Barycentrics` or `GetAttributeAtVertex` read inputs a geometry stage of ours writes. | `LARP_BARYCENTRICS=0` |
| **Ray tracing 1.1** | Ray queries miss, and structure walks over title memory answer as an empty structure: the passes run and find nothing. In place of the bounce light, an **ambient fill**: a share of the mean light of the surfaces in view (worked out on the card each frame), times the title's own screen-space ambient occlusion, into the shadows only. The ray-traced reflections' hit shading is left out and their misses (the sky) are scaled down. | `LARP_RAY_QUERIES=0`, `LARP_EMPTY_WALKS`, `LARP_AMBIENT_FILL` (0.15), `LARP_RT_MISS_SCALE` (0.25) |

Also on RDNA 1: pixel programs read heap indices marked non-uniform as one value for the wave
(`LARP_PS_NONUNIFORM_FIRST_LANE`, on by default by the card's PCI id). AMD's own waterfall loops
for those indices hung the GPU (`DXGI_ERROR_DEVICE_HUNG`) seconds to minutes into the world
([investigation log](docs/rx5700xt-records-hang.md)).

larpcity/larp's releases do not run on these cards (v1.2.4 has no mesh records; later ones
refuse such cards at startup): **build this branch.**

### Running on an RX 5700 XT

1. **Build** `larp.exe` ([Building from Source](#building-from-source)); the build also compiles
   the replacement shaders into `target\shader-replace`.
2. **Agility SDK:** put `D3D12Core.dll` and `d3d12SDKLayers.dll` (1.620) in `target\release\D3D12\`.
3. **FSR 3.1:** put AMD's three `amd_fidelityfx_*_dx12.dll` (a Larp release has them in
   `Larp\bin\fsr`) in `target\release\fsr\`. A Series S picks FidelityFX and FSR 3.1 answers it;
   the console's own FSR 4 does not run here. Without them the title's own upscaler is taken,
   but in three test runs its loading screen never ended that way.
4. **Resizable BAR** (optional): on in the BIOS, and on the RX 5700 XT the driver also needs the
   DWORD `KMD_EnableReBarSupport` = 1 under the display adapter's class key, then a reboot. The
   title's graphics heap is then written straight into card memory instead of some 3,600 copies a
   frame (`LARP_FED_MAPPED`); the log's `the title's graphics heap` line says which.
5. **Start** with the game's executable:
   ```powershell
   .\play-rx5700xt.cmd "C:\path\to\game_scarlett_master.exe"
   ```
   It runs as a Series S with a 2500 MB stream budget (`LARP_STREAM_BUDGET`; 2000 if VRAM runs
   out, 1500 starved the title), `LARP_PIPELINE_HOLD=drawn` and two background pipeline workers
   (more took the four cores the game needs).

The first start of a new build compiles the game's pipelines: some 60,000 at the title and about
23,000 on the first loading screen, a long while on a 4-core CPU. The title waits at its menu
with the count shown at the top; what is made is kept on disk. A build whose shader translator
changed translates every shader again.

### Status (15/12/2026: RX 5700 XT, i5-12400F, 16 GB)

- The world, peds and vehicles are drawn, with no GPU hang since `LARP_PS_NONUNIFORM_FIRST_LANE`.
- A heavy street runs at about **22 fps** at 1080p with FSR Quality (1280x720 inside). The card is busy
  about 95% of the frame (42 of 45 ms), so the card is the limit, not the CPU.
- About **19.5 ms** of that frame is the mesh records (their draws 9.0, compute passes 8.8, clamps 1.8) in
  about 174 batches. What was measured and ruled out (memory traffic, vertex work, pixels, call count) is in
  [docs/ar/MESH-RESEARCH-AR.md](docs/ar/MESH-RESEARCH-AR.md). The next step is to make batches bigger.

### Known issues

- **Frame rate drop after an F10 change that rebuilds the frame** (upscaler, its mode, TAA,
  shadows, sync interval...): 11 to 5 fps in one street, until the game is restarted. The title
  runs some 15 passes more from then on. Change those settings, then restart.
- **A GPU hang on this card can take Windows down** (unexpected shutdowns, once a bug check
  `0xD1`). Save your work elsewhere before a test.
- Ray-traced light is a stand-in: the fill is chosen by eye against the console's picture, not
  the console's light. `LARP_EXPOSURE_DROP` (a lower ceiling for the title's auto exposure) is
  there but off by default.

### Diagnostics

| Switch | What it gives |
|---|---|
| `LARP_CARD_TIMES=1` | The card's time per pass in the log |
| `LARP_RECORD_TIMES=1` | The CPU time the title's threads spend in the layer's commands, by kind, with binds, tables and root views split into their parts |
| `card memory:` lines | Every 10 s: the card's own memory and the PC's memory shared with it, the layer's five largest pools |
| `LARP_D3D12_DRED` | Device-removed data; turns on by itself for one run after a run that ended in a GPU failure |

---

## What's New in This Repository

- **VODKA 0.7.5's DXIL optimizer** ([skuza-oss/vodka](https://github.com/skuza-oss/vodka), GPL-3.0):
  register-pressure relief, wave-uniform folding, wide loads, per-program profiles. Every pass has its own
  switch. Offline on all 66,986 programs of the title, the DXIL is 5.5% smaller and validates as before.
- **Bigger mesh records batches:** stencil reference and topology no longer close a batch
  (`LARP_MESH_BATCH_STATE`, +7% fps), and direct `DispatchMesh` calls join the batch
  (`LARP_MESH_BATCH_DIRECT`, -11% card time per draw).
- **Measurement tools:** `LARP_MESH_STEPS=1` (what closes each batch), `LARP_MESH_WASTE=1`,
  `LARP_MESH_PRUNE_REPORT=1`.
- **Frame-rate governor** (`LARP_LOD_AUTO_FPS=30`, floor `LARP_LOD_AUTO_MIN`), **FSR mip bias**
  (`LARP_MIP_BIAS`), and a **stream budget that follows free card memory** (`LARP_STREAM_AUTO`).
- **`build-rx5700xt.cmd`:** fat LTO for AVX2 CPUs.

## Inherited from larp-amd

### For cards without mesh shaders, barycentrics or ray tracing (RDNA 1)

- **Mesh records** in place of mesh shaders, kept in a ring, indirect executions batched 32 at a time, stage-precise barriers ([above](#amd-radeon-rx-5000-rdna-1)).
- **Barycentrics** from a geometry stage of ours; **ray queries that miss**, empty structure walks, and an **ambient fill** that follows the mean light and colour of the surfaces in view.
- **The RDNA 1 GPU hang fixed** (`LARP_PS_NONUNIFORM_FIRST_LANE`), with `CS_ProjDecalCut` left out where mesh programs run as records (it read unmapped memory).
- **CPU time on a 4-core CPU:** table lists built from the best of a root slot's recent lists (`LARP_TABLE_SHELF`), descriptor stage tables swept outside the submit lock, DirectStorage archives read about 4x faster (a file handle per worker).
- **Card memory:** the alias pool's heap let go after an F10 change that rebuilds the frame (some 620 MB were held; `LARP_POOL_LET_GO_STALE`).
- **Black world on a Series S without DLSS or FSR** fixed: the title's FidelityFX pick is detoured to its own upscaler.
- `play-rx5700xt.cmd`, `LARP_PIPELINE_HOLD=none|drawn`, and `larp translate` switches that translate as the runtime does on such a host (`LARP_HOST_AMD`, `LARP_HOST_VIEW_LIMITS`, `LARP_TRANSLATE_ONLY`).

### Ported from [clancy-larp](https://github.com/ka1qux/clancy-larp) 1.5.1 and [larpcity/larp](https://github.com/larpcity/larp)

- **The title's graphics heap written straight into card memory** where Resizable BAR is on (`LARP_FED_MAPPED`).
- **Streaming pause loan** (`LARP_STREAM_LOAN`): no deadlock check while loading a save on an 8 GB card.
- **Device-removed data on by itself** for one run after a GPU failure.
- **`lod_scale` held** at what F10 asks (larpcity #1937).

### Earlier larp-amd releases (RDNA 2 and 3)

The RX 6000 crash fix (`heap_first_lane`), the black picture on AMD (a 1,000,000-view heap), the
launcher and `options.ini`, Darner mouse and keyboard, first-person view (F7), borderless
fullscreen in F10: see the [CHANGELOG](CHANGELOG.md).

### From the upstream Enhanced Fork

Features ported from **Darner** (`GPL-3.0-or-later`) and community patches into `larp.exe`:

- **Phone Call & Voice Audio Fix (`xapu.dll` + `acphal.dll` + XMA2)** — full `DECODE_CONVERT_OPUS` and `CONVERT_PCM` sample-rate/pitch conversion, unaligned output safety, `ApuHeapGetState`, and XMA2 overlap-buffer carry/resume so in-game phone calls play cleanly.
- **Custom Output Resolution Fix (`1440p` / `1080p` / `936p` / `720p`)** — prevents the `System Init` Frame 0 (`+0x247AF2D`) assert when setting custom output resolutions in `settings.ini` or `F10`.
- **7-Language UI Localisation (`--lang` / `LARP_LANGUAGE` / `F10` Language Menu)** — English, Deutsch, Français, Polski, Türkçe, 简体中文, and 繁體中文 with automatic OS language detection and Unicode/CJK overlay rendering (PR #13).
- **Standalone CPU DSP Reverb (`chad.dll`)** — real partitioned frequency-domain FFT convolution for room/tunnel/environment acoustic reverb instead of dry silence (PR #1).
- **Opt-in Stutter-Free Pipeline Wait Budget (`LARP_PIPELINE_WAIT_MS=8`)** — caps per-frame graphics pipeline compilation wait so new shaders while driving don't hitch the render thread (PR #3).
- **Full Mouse & Keyboard Support (`LARP_CONTROLS=auto|mnk|pad`)** — Raw Input (`WM_INPUT`) mouse look, LMB/RMB triggers, MMB/XButton1/XButton2, scroll-wheel cycling, sensitivity/invert options, and custom `controls.ini`.
- **Native DualSense / DualSense Edge / DualShock 4 HID** (USB & Bluetooth) with rumble, lightbar (`LARP_DS_LIGHTBAR=RRGGBB|off`), **adaptive triggers** (`LARP_DS_TRIGGERS=1`), and trigger rumble (`LARP_DS_TRIGGER_RUMBLE=1`).
- **PlayStation & PC Keyboard Button Prompts** (`LARP_PROMPTS=auto|playstation|keys|xbox`); with Darner mouse and keyboard on, the key caps show the keys it binds.
- **Auto NVIDIA Shader Heap Fix (`larp nv-profile`)** — sets `0x001ABC0F` (`1024` or `2048` MiB) via NVAPI without NVIDIA Profile Inspector.
- **AMD `amdxc64` Crash Fixes** — includes both the DXIL `size_view_handle` non-uniform buffer query fix and automatic skip of `cad3ecfdcdcf2a7d` on AMD GPUs (`LARP_LEAVE_OUT` also supported).
- **MFGUnlocker Support (`LARP_MFG_UNLOCKER=1`)** — unlocks DLSS Frame Gen / Multi-Frame Gen on RTX 30-series GPUs.
- **Built-in `mods\` DLL/ASI Loader + Z-ROX Controller Hold (`LARP_TRAINER=1`)**.
- **Display Mode, Refresh Rate & Dark Title Bar** (`LARP_DISPLAY_MODE=borderless|fullscreen|windowed`, `LARP_DISPLAY_REFRESH=<Hz>`, `LARP_DARK_TITLE=auto|1|0`).
- **Live Exposure / Brightness Slider (`LARP_EXPOSURE` + `F10` Menu)** (`-2.0` to `+2.0` EV live).
- **Native HDR10 Output (`LARP_HDR=1`)** (`DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020`).
- **Startup Hardware & Driver Advisor** + **One-Click Log Packager (`larp zip-logs`)** + **DirectStorage & Preload Thread Tuning** (`LARP_DSTORAGE_WORKERS`, `LARP_DSTORAGE_STAGING_MB`, `LARP_PRELOAD_THREADS`).

---

## Building from Source

Requirements: Windows 10/11 x64, Rust `1.98.1` (pinned by [`rust-toolchain.toml`](rust-toolchain.toml); rustup fetches it), Visual Studio 2022 C++ Build Tools, and Windows 10/11 SDK (`dxc.exe`).

```powershell
cargo build --release -p larp
```

The build writes `target\release\larp.exe` and compiles the replacement shaders into
`target\shader-replace`. To run it from the repository on an RDNA 1 card, add the Agility SDK and
FSR DLLs as in [Running on an RX 5700 XT](#running-on-an-rx-5700-xt); otherwise copy `larp.exe`
into your `Larp\bin\` folder.

---

## Credits & License

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and contributors (`GPL-3.0-or-later`).
- **[gamingwithhomie/larp](https://github.com/gamingwithhomie/larp)**, **[larp-amd](https://github.com/iceboerg00/larp-amd)** and **[larpcity/larp](https://github.com/larpcity/larp)** and their contributors.
- **[clancy-larp](https://github.com/ka1qux/clancy-larp)** by ka1qux and contributors, for the fed heap in card memory, the streaming pause loan and the automatic device-removed data.
- **[Darner](https://github.com/tyr0nsur/Darner)** and contributors (`GPL-3.0-or-later`) for DualSense HID, button prompts, `nv-profile`, HDR10, exposure, AMD `amdxc64` fixes, mouse and keyboard, and Z-ROX controller hold.
- **[Old Wolf](https://github.com/bymsec/victory-rx580)** (VIctory for the RX 580), reviewed for its fixes to cards without mesh shaders or ray tracing ([review](docs/oldwolf-v0.3.3-review.md)).
- **[VODKA](https://github.com/skuza-oss/vodka)** by skuza-oss and contributors (`GPL-3.0`) for the DXIL optimizer passes.
- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors (`GPL-2.0-only`) as behavioral reference.

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).
