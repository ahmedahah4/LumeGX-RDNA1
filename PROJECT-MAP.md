# PROJECT-MAP: a quick-start guide for working in this repo

Read this first in a new session. It is written for an agent, in English to match the code.
The user's PC (RX 5700 XT + i5-12400F 6C/12T, 16GB) is described in `docs/ar/HARDWARE-AR.md`.
The Arabic overview is in `docs/ar/TECHNOLOGIES-AR.md`. Snapshot date: 2026-12-14, version `1.0.7`.

## 0. Orientation in 30 seconds

- **What it is:** larp-amd (LumeGX) for **RDNA 1** (RX 5700 XT). It runs an Xbox Series title's
  original x86-64 `game_scarlett_master.exe` **natively** on Windows. This is not emulation:
  - the CPU code runs as-is;
  - the system APIs are reimplemented (HLE);
  - D3D12.X is translated to host D3D12;
  - console GFX10 shaders are translated to DXIL.
- **Fork chain:** VIctory → gamingwithhomie/larp → iceboerg00/larp-amd → this RDNA1 branch.
  Issues are referenced as "LumeGX-RDNA1 #N".
- **What this fork adds:** stand-ins for missing **mesh shaders** (mesh records), **barycentrics**
  (a geometry shader stage) and **ray tracing** (rays miss, plus an ambient fill).
- **The title:** a GTA-like game, build "1.0.2.1" (`GTA6.Xbox.v1.0.2.1` in `play-rx5700xt.cmd`).
  Builds are identified by the BLAKE3 hash of the exe (`larp_game::identify`).
- **Rule #1** (`larp-core/src/policy.rs`): nothing derived from the game is ever written inside
  the repo. Every writer calls `ensure_outside_repo`.
- **Project `CLAUDE.md`:** "Fale sempre em português". The user, however, writes in **Arabic**,
  so answer in Arabic.
- **Platform:** Rust 1.98.1, edition 2024, Windows-only target `x86_64-pc-windows-msvc`, ~268k
  lines across 318 `.rs` files. A built `target/release/larp.exe` already exists.
- **Graphify graph:** `graphify-out/` exists, with community names in Portuguese. Use
  `graphify query/explain/path` before grepping.

## 1. Workspace layout and dependency direction

```
apps/larp ──► larp-hle ──► larp-gpu ──► larp-shader
   │             │            │  └────► larp-pipeline, larp-formats
   │             ├──► larp-loader ──► larp-pe
   │             └──► larp-game ──► larp-formats
   └──► (all)           everything ──► larp-core, larp-tracy
apps/larp-launcher ──► larp-net, larp-core   (separate GUI process; spawns larp.exe)
```

| Crate | Size | Role |
|---|---|---|
| `larp-core` | small | config (`LARP_CACHE_DIR`, `LARP_DATA_DIR`, `LARP_GAME_DIR`), logging, i18n, `switch.rs` (env flag parsing), `pad.rs`, policy |
| `larp-pe` | small | read-only PE32+/COFF parsing (`object` crate) |
| `larp-loader` | 22 files | maps the title exe as a DLL; detours, thunks, TLS, clzero, crash naming, sampling profiler |
| `larp-hle` | 60 files | console API implementations (`modules/*`), the F10 settings menu, input hooks |
| `larp-gpu` | **129 files** | D3D12.X → D3D12: device, lists, draws, memory shadowing, pipelines, upscalers |
| `larp-shader` | 58 files | DXBC/DXIL container parsing → GFX10 decode → IR → structurize → DXIL bitcode emit |
| `larp-formats` | 7 files | texture layouts (RDNA2 tiling), BCPack (rANS), XMA2, Scaleform GFx |
| `larp-game` | 11 files | title-specific: per-build hook offsets, button prompts, settings, SGD5 shader file, subrender |
| `larp-pipeline` | 2 files | offline conversion cache (content-addressed by BLAKE3) |
| `larp-net` | 1 file | WinHTTP downloads, CNG SHA-256, WinTrust signatures, zip extraction via `tar` |
| `larp-tracy` | 1 file | Tracy zones; a no-op without the `tracy` feature |
| `apps/larp` | 18 files | CLI (clap) plus **all hook installation** at startup (`run.rs`, `hooks.rs`, `mips.rs`, `pieces.rs`, `copyback.rs`, `heap_events.rs`, `subrender.rs`) |
| `apps/larp-launcher` | 11 files | egui "LumeGX Launcher.exe": settings, dependency downloads (`deps.rs`), updates, crash reports |

Biggest files (the hotspots): `larp-shader/src/emit/lower.rs` (16.4k), `larp-gpu/src/host.rs`
(15.1k), `larp-gpu/src/draw.rs` (9.3k), `larp-hle/.../gameinput/mouse.rs` (5.4k),
`larp-gpu/src/shadow.rs` (5.2k), `larp-gpu/src/rt.rs` (5.1k), `larp-gpu/src/texevents.rs` (4.9k),
`larp-gpu/src/descriptor/host.rs` (4.5k).

## 2. Startup flow (`apps/larp/src/run.rs::run`, the `larp run <exe> --execute` command)

1. `lifecycle::wait_for_previous()` waits if the title relaunched itself. `Config::load()` follows.
2. Read the exe, then `larp_loader::prepare()`:
   - mark the image as a DLL;
   - strip the entry point and import directory;
   - detach the TLS callbacks;
   - hash it with BLAKE3, then `larp_game::identify(hash)` gives the build.
3. Set up the caches under `LARP_CACHE_DIR`: `images`, `shaders`, `dstorage`. Open the shader
   replacements (`shader_replace::open`).
4. `larp_loader::load()` maps the prepared copy through the real Windows loader, which handles
   relocs, static TLS and unwind tables. Then come the watchdog heartbeat and setting the
   runtime main image.
5. Read the title manifest (`MicrosoftGame.config`) for the title id. Mount the virtual drives
   `G:` (the package) and `T:` (temp). Pick the console: `--console`, then the settings choice,
   then Series X. Set the card budget.
6. Load the title DLLs and bind imports through `HleResolver`, in this order:
   - an HLE module;
   - the host DLL, if `HostPolicy` allows it;
   - a title DLL;
   - otherwise a missing thunk (`--unimplemented trap|zero`).
7. Without `--execute`, print the report and stop.
8. Before any title code runs:
   - prompts hook (PS or keycaps), DualSense triggers;
   - `xmem::reserve_low4g_cushion` (so the 32-bit descriptor heap fits);
   - CPU placement, settings load, crash logging (DRED on automatically if the last run was a
     GPU failure);
   - `subrender::recording_threads` (more recording threads; must run **before** other hooks);
   - `clzero::run_zero_loops_natively`;
   - `bvh_builder`;
   - then about 30 `crate::hooks::*` installers: constant uploads, stream pager, mips, pieces,
     render phases, reflex, descriptor tables, wcheap, dlss, settings, lod_scale, population,
     copyback, heap_events, mouse/vehicle hooks.
9. `image.spawn_main()` runs the title's main thread, and the process waits for it with `join`.

Other CLI commands (`apps/larp/src/main.rs`): `inspect`, `census` (import coverage),
`lib-exports`, `shader-info`, `translate` (offline batch through the translator, validated by
`dxil.dll`), `config`, `zip-logs`, `settings export|import`, `nv-profile`.

## 3. Core architecture ideas (know these before touching larp-gpu)

- **Commands arrive as calls.** D3D12.X normally writes packets inline. The layer keeps the
  list "put limits" at 0, so every command becomes a method call into `larp-gpu`
  (`lib.rs` doc).
- **Unified memory.** A title GPU address *is* a CPU address. The host GPU cannot read title
  memory, so:
  - `shadow.rs` gives host copies of title buffers, refreshed per submission from the
    **write-watched** pages that changed (`watch.rs`: `GetWriteWatch` at 4 KiB granularity;
    for physical-page views, read-only guards at 64 KiB caught by the vectored handler). Shader
    writes are copied back to title memory by a relay thread.
  - `heapfeed.rs`: the title's graphics heap lives as one card buffer, fed only at the moments
    the title *announces* a range is written (hooks in `apps/larp/src/heap_events.rs`). With
    ReBAR it is written mapped instead (`LARP_FED_MAPPED`).
  - `wcheap.rs` / `wcdemand.rs` handle the write-combined heap. `pager.rs` replaces the title's
    streaming pager with an arena. `pieces.rs` and `mips.rs` keep streamed buffers and mips
    on the card.
- **Descriptors.** Title descriptor heaps are plain memory. `descriptor/host.rs` builds host
  heaps that keep the **title's slot order**, so shader-computed indices still work (SM 6.6
  `ResourceDescriptorHeap[]`). `descriptor/stage.rs` stages per-draw table lists.
  `slotfree.rs` delays slot reuse while lists are in flight.
- **Queues.** The title has 1 graphics + 4 compute queues. The host has **2 queues** (graphics,
  and one compute for all four) plus a copy queue. Cross-queue order uses fence waits only
  where needed (`queues.rs`).
- **Submission.** `host.rs` sends submissions to a "late" thread. Draw state is in `draw.rs`:
  each draw syncs pipeline, root signature, user data, shadow copies, descriptors and texture
  states.
- **Pipelines.** `pipeline/make.rs`: worker threads build every pipeline known from earlier
  runs (`pipeline/created.rs` keeps the list on disk; `blobs.rs` keeps compiled blobs).
  - `LARP_PIPELINE_HOLD=drawn|none|all` controls how long the title is held at its menu, with
    a progress count on screen.
  - The title has about 84k–95k pipelines.
  - Graphics pipelines are released after creation and rebuilt from their blob on first use
    (this saved 11.7 GB of RAM).
- **Mesh records** (RDNA1):
  - `larp-shader/emit/mesh_records.rs` translates a mesh program a second time, as a compute
    program writing a record per group: counts, packed 10-bit indices, per-primitive and
    per-vertex outputs.
  - `larp-gpu/meshrecords.rs` plus `draw.rs` (`flush_mesh`) then run
    `DrawInstanced(maxPrims*3, groups)` with our VS (`mesh_records_vs`).
  - Record placement uses a ring buffer (fewer barriers).
  - Indirect mesh executions are batched (`LARP_MESH_RECORDS_BATCH` = 32).
  - `recordshortcuts.rs` caches the command signature per run of equal keys.
  - `records_learned.rs` remembers mesh programs that removed the device.
- **Barycentrics:** `emit/bary.rs` (geometry shader stage).
- **Rectangle lists:** `emit/rect.rs` (geometry shader) and `primitive.rs`.
- **Ray tracing:**
  - `rt.rs` builds host structures when the host supports DXR.
  - `bvh.rs` stands in for `XboxBvhBuilder.dll`.
  - `emit/sites.rs` (with its by-hash table `sites/table.rs`) replaces the console compiler's
    inlined BVH walks with ray queries, or with "empty walks" on RDNA1.
  - `ambient.rs` computes the ambient fill. `exposure.rs` holds the exposure ceiling.
- **Upscalers:**
  - `dlss.rs` intercepts the 4 imports of `amd_fidelityfx_loader_xbox.dll`, and a context
    becomes DLSS or FSR 3.1 (`fsr.rs`, `ffx.rs`).
  - Frame generation: `dlssfg.rs`, `fsrfg.rs`, `xefg.rs` (XeSS FG).
  - Also `sharpen.rs`, `hdr.rs`, `reflex.rs`, `antilag.rs`, `hudless.rs`, `planes.rs` (display
    planes into the back buffer).
- **AMD generation by PCI id:** `amdgen.rs`. RDNA1 workarounds such as
  `LARP_PS_NONUNIFORM_FIRST_LANE` hang off it.

## 4. Shader translator pipeline (`larp-shader`, "decision 0003")

1. `dxbc.rs`: parse the container's FourCC parts.
2. `dxil.rs` / `native.rs`: the `DXIL` part holds an `XDAT` table, `xbop` options and
   zlib-compressed **GFX10** native code.
3. `gfx10/`: decode by following control flow (`mod.rs`); `fields.rs`, `opcodes.rs`, and
   `sp3.rs` (prints AMD SP3 syntax).
4. `ir.rs`: one-to-one SSA. Scheduling instructions are dropped. SCC, M0 and EXEC become
   explicit.
5. `io.rs` (I/O raising), `resource.rs` (descriptor tracking), `spill.rs`.
6. `structure.rs`: removes EXEC and turns lane masks into per-lane bools. The CFG must be
   reducible. Pixel kill and quad liveness need special handling.
7. `emit/`:
   - `lower.rs` (16k lines): one machine instruction at a time into DXIL, with helpers
     `lower/perm.rs`, `wave.rs`, `alike.rs`, `made.rs`, `own_bits.rs`, `counted.rs`,
     `threading.rs`, `buffer_tests.rs`, `halves.rs`, `sampler.rs`, `intersect.rs`,
     `rayquery.rs`.
   - `bitcode.rs` writes **LLVM 3.7 bitcode** by hand. `bitcode/opt.rs` does cleanup.
     `bitcode/pairs.rs` handles wave64→32 lane pairs.
   - `container.rs` builds the PC container and its hash. **No DXC at runtime.**
   - `by_hash.rs` and `by_hash/*` hold per-program rules keyed by shader hash.
   - `key.rs` and `src_hash.rs`: the cache key is a BLAKE3 of the translator sources, so any
     change re-translates everything.
8. Binding model for translated shaders (`emit/mod.rs` doc), SM 6.6:
   - user data at `b0`;
   - descriptors through directly-indexed heaps;
   - table lists through raw SRV `t<SLOT_TABLES>`;
   - immediate samplers as static samplers.
9. Hand-written overrides: `shaders/replace/<hash16>.<stage>.hlsl` (153 compute, 2 pixel).
   `apps/larp/build.rs` compiles them to `target/shader-replace`. The rule: **replace the code,
   not the interface** (see `shaders/replace/README.md`).

## 5. HLE modules (`larp-hle/src/modules/`)

| Module | Console DLL / API |
|---|---|
| `xgameruntime`, `xgame`, `xuser`, `xstore`, `xpackage`, `xsystem`, `xgameui`, `xnetworking` | an offline console with one signed-in user |
| `xasync` | XTaskQueue, XAsync |
| `xmem` | `xmem.dll`: console memory from host memory, write-watched GPU ranges |
| `d3d12x` | `d3d12_xs.dll`: device creation, entry into `larp-gpu`, shader cache and replace hooks |
| `xg` | `xg_xs.dll`: texture layouts |
| `dstorage` (+`store`, `stats`) | `XCRDAPI.dll` DirectStorage: worker pool, zlib/BCPack decode, decoded-result cache |
| `audio`, `apu`, `dsp` | `AcpHal.dll`, `xapu.dll` (Opus), `chad.dll` (convolution) → WASAPI |
| `gameinput` (+`mouse`, `mnk`, `playstation`, `haptics`, `touchpad`, `sdl`, `script`, `ps5_trigger`) | input: XInput, SDL3, raw HID DualSense/DS4, mouse and keyboard |
| `files`, `storage`, `xgamesave` | virtual drives, local storage, saves |
| `kernel`, `waits`, `placement`, `lifecycle` | Windows API overrides, Sleep, CPU affinity, relaunch |
| `net` | loopback only |
| `media`, `speech`, `display`, `theme` | Media Foundation pass-through, TTS, HDR mode, title bar |

Title-specific HLE extras: `settings/` (the F10 overlay menu, `look.rs`, export/import),
`mousehook.rs` (1:1 mouse camera), `mapmouse.rs`, `vehicle.rs`, `firstperson.rs`,
`population.rs`, `rainrange.rs`. Most are tied to build 1.0.2.1 RVAs.

## 6. Loader details (`larp-loader`)

- `prepare.rs` → `windows.rs` (load as module, bind) → `resolve.rs` / `thunks.rs` (missing
  imports become 32-byte stubs that log).
- `detour.rs`: an E9 jump into a relay page within ±2 GB; the original stays callable.
- `callhook.rs` (ported from Darner), `after.rs`, `replay.rs` (re-run a title function for
  extra threads).
- `console_insn.rs`: emulates console-only instructions through the vectored handler.
  `clzero.rs` patches the zeroing loops.
- `tls.rs`, `tls_watch.rs`, `threads.rs`, `relocate.rs` (moves static arrays out of the image to
  make room).
- Diagnostics: `crash.rs` (names the faulting title code), `sample.rs` (`LARP_SAMPLE`),
  `stacks.rs` (`LARP_STACKS`), `insn_counts.rs`.

## 7. Configuration and switches

- Almost all behaviour is controlled by `LARP_*` environment variables, read through
  `larp-core/src/switch.rs` and `larp-gpu/src/perf_flags.rs`. The full list is in
  `docs/environment-variables.md`.
- RDNA1-relevant switches:
  - `LARP_MESH_RECORDS`, `_MB`, `_BATCH`, `_SYNC`, `LARP_SKINNED_RECORDS`
  - `LARP_BARYCENTRICS`, `LARP_RAY_QUERIES`, `LARP_EMPTY_WALKS`
  - `LARP_AMBIENT_FILL` (0.15), `LARP_AMBIENT_FILL_SWEEP`, `LARP_RT_MISS_SCALE`,
    `LARP_EXPOSURE_DROP`
  - `LARP_PS_NONUNIFORM_FIRST_LANE`, `LARP_STREAM_BUDGET`, `LARP_PIPELINE_HOLD`,
    `LARP_PIPELINE_BACKGROUND_THREADS`
  - `LARP_DSTORAGE_WORKERS`, `LARP_FED_MAPPED`, `LARP_HEAP_PASS_THREADS`,
    `LARP_RECORD_SHORTCUTS`, `LARP_CLZERO_NATIVE`
- Diagnostics:
  - `LARP_CARD_TIMES`, `LARP_RECORD_TIMES`, `LARP_PHASE_COUNTS`, `LARP_MESH_STEPS`,
    `LARP_TABLE_STEPS`, `LARP_ENTRY_STEPS`, `LARP_FRAME_TIMELINE`, `LARP_CENSUS`,
    `LARP_DRAW_CALLS`
  - `LARP_D3D12_DRED`, `LARP_AFTERMATH`, `LARP_PIX`, `LARP_HEAP_CHECK` (diag build)
  - A/B toggles: `*_ALTERNATE=<n>` flips old/new code paths every n seconds, used to measure
    changes.
- Settings files:
  - the in-game F10 menu writes a settings ini per title under `LARP_DATA_DIR/<titleid>/`;
  - the launcher keeps `launcher.ini`;
  - `docs/controls.example.ini` is a template for controls.

## 8. Build, run and test

- `cargo build --release -p larp`. Variants:
  - `--profile diag --features diagnostics`
  - `--profile tracy --features tracy`
  - `--features aftermath` (on larp-hle/larp-gpu)
- `build.rs` scripts:
  - `larp-gpu` compiles D3D12MA (`d3d12ma/*.cpp`) with `cc`;
  - `apps/larp` exports the Agility SDK symbols and compiles the replacement HLSL (needs a
    Windows SDK `dxc`);
  - `larp-shader` and `larp-core` produce source hashes.
- Run on RDNA1 with `play-rx5700xt.cmd <exe>`. It needs:
  - `target/release/D3D12/D3D12Core.dll` 1.620;
  - `target/release/fsr/amd_fidelityfx_*_dx12.dll`.
- Tests are mostly inline `#[cfg(test)]`, plus `crates/larp-formats/tests`. Layout tests use the
  `assert_layout!` macro (larp-hle) against the console ABI. Run with `cargo test -p <crate>`.
- Lints: workspace `unsafe_op_in_unsafe_fn = deny`, `unused_must_use = deny`, clippy `all`
  warnings.

## 9. Project conventions (from reading the code)

- Doc comments are long and narrative. They explain *why*, often citing measured runs (e.g.
  "run ds1 of 2026-12-11"). Keep this style: every perf change in `CHANGELOG.md` states its
  measurement, and "inside the noise" when there was no gain.
- Wording style: plain words ("the title", "the card", "the host", "the layer"); few acronyms
  in prose.
- New behaviour goes behind a `LARP_*` switch with the old path kept, often with an
  `_ALTERNATE` A/B mode.
- References to "decision 0003" (shader translation) and "decision 0007" (draws / copies of
  title memory) point to design docs that are **not in this repo**.
- Code ported from other forks is credited in its header (Darner, jaxe/RedHex, Old Wolf,
  clancy-larp).

## 10. Current state and open problems (as of 2026-12-11)

- **Performance:** about 13 fps on a heavy street (18–20 with `lod_scale` 0.5), 21–27 in rooms.
  The **CPU-bound** limit is an i3-10105 with 4 cores and 8 threads: 140–160 ms of CPU per frame
  in layer commands, mostly binds. Recording threads ran only 31–53% of their time in phases.
- **GPU** is busy 46–54 ms per frame.
- **Known issues:**
  - the frame rate drops after an F10 change that rebuilds the frame (until restart);
  - a GPU hang can bugcheck Windows (`0xD1`);
  - the ambient fill is tuned by eye;
  - crashes in the title's script interpreter (`+0x3de5030`, `+0x3de5cea`, issues #7 and #8).
- **Docs worth reading for context:**
  - `docs/rx5700xt-records-hang.md` (the 18-run hang hunt);
  - `docs/plano-2026-12-08-mesh-records.md` (pt-BR, frame cost breakdown);
  - `docs/troubleshooting-and-crashes.md` (exit codes and crash offsets);
  - the top `[Unreleased]` section of `CHANGELOG.md` for the latest work.

## 11. Where to look for a given task

| Task | Start at |
|---|---|
| A crash at title offset `+0x...` | `docs/troubleshooting-and-crashes.md`, `larp-loader/src/crash.rs`, `larp-game/src/hooks.rs` (per-build offsets) |
| GPU hang / device removed | `docs/rx5700xt-records-hang.md`, `amdgen.rs`, `records_learned.rs`, DRED/Aftermath |
| CPU cost of binds | `larp-gpu/src/draw.rs` (bind, `flush_mesh`), `bindhead.rs`, `descriptor/stage.rs`, `tablefill.rs`, `fillclose.rs`; measure with `LARP_RECORD_TIMES` |
| A wrong picture in one pass | find the shader hash in the log → `shaders/replace/` or `emit/by_hash/` |
| Mesh records | `larp-shader/src/emit/mesh_records.rs`, `larp-gpu/src/meshrecords.rs`, `draw.rs` `flush_mesh`, `recordshortcuts.rs` |
| Streaming / VRAM | `pager.rs`, `pieces.rs`, `mips.rs`, `cardmem.rs`, `hostmem.rs`, `hle/modules/dstorage.rs` |
| Input | `hle/modules/gameinput/*`, `mousehook.rs`, `vehicle.rs`, `docs/controls-and-input.md` |
| Launcher UI / downloads | `apps/larp-launcher/src/ui.rs`, `deps.rs`, `play.rs` (writes the game's ini files) |
| A new console API import | `larp-hle/src/registry.rs` and `modules/*`; check coverage with `larp census` |
