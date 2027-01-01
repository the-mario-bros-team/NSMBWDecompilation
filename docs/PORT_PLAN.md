# PORT PLAN — a runnable, fully playable NSMBW on Windows (Rust + Vulkan)

Written 2026-11-16, after wave 293. This is a plan, not a status report.

## 0. Why a new architecture is needed

The existing crate (`src/`, ~52 MB) is a source-level reconstruction. It cannot
run as a game, for three structural reasons:

- `src/platform.rs` dereferences Wii virtual addresses (`0x80xxxxxx`) as host
  pointers, which crashes on the first read on Windows.
- 22,203 call sites call other functions **by Wii address**
  (`platform::callN(0x801C6AF0, ...)`) through `transmute`, and the helpers pass
  only integers (float arguments in `f1..` are lost).
- Nothing replaces the hardware the game drives: GX (graphics), AX/DSP (audio),
  DVD, Wiimote over Bluetooth, NAND, the OS scheduler, interrupts, VI, and IOS.

In addition, no body has ever been executed, so its behavioural correctness is
unknown. Making those 20,000 bodies runnable would require fixing the memory
model, every call site, and every behavioural bug found along the way.

**Decision: the runtime runs the game's own machine code, translated
mechanically.** The CPU code comes from the shipped `main.dol` and the four RELs,
first through an interpreter and then through a static recompiler that emits
Rust. The hardware is replaced by Rust high-level emulation (HLE) at a small
number of well-defined boundaries. Graphics go to Vulkan.

The existing work is still useful, as **analysis** rather than as runtime code:

- The ledger (20,252 addresses), the gap-function corpus and the pointer-table
  survey seed the recompiler's function list and indirect-branch targets.
- Measured extents and recovered jump tables become recompiler hints.
- Names and `# Original` blocks become a symbol map, so crash logs show
  `OSLink (0x801B1F20)` instead of a bare address.
- Identified SDK entry points (`OSLink` `0x801B1F20`, `OSCreateThread`
  `0x801B5130`, and others in `src/runtime/*`) are the hook points HLE needs.

Recommendation: **pause the translation waves.** Each wave adds bodies that the
runtime will not execute. Resume them later only if you want idiomatic Rust
replacements for specific functions (mods, fixes), and validate each one against
the recompiled original.

## 1. Inputs and environment (checked on this PC)

| Item | State |
|---|---|
| Rust | `cargo 1.97.1`, `rustc 1.97.1` |
| GPU | NVIDIA GeForce RTX 5070 Ti (Vulkan 1.3 capable); `vulkan-1.dll` present |
| Vulkan SDK | **not installed** (`VULKAN_SDK` unset). Needed only for validation layers during development. |
| Dolphin | user data present (`%APPDATA%\Dolphin Emulator`); used as the reference implementation and for FIFO logs |
| `work/dol/main.elf`, `work/rels/*.rel`, `work/rels/elf/*.elf` | present |
| Extracted disc filesystem (`sys/`, `files/`) | present at `E:\mariobroswii` (SMNE01 rev 1), set in `port.toml`. `nsmbw-port --check` confirmed it is byte-identical to `work/dol/main.elf` and `work/rels/*.rel`. Other regions and revisions fail the check: the PAL disc (SMNP01) differs from `text0` onward. |

**Legal boundary:** every game byte (code, `fst.bin`, assets) is read at runtime
from the user's own extracted disc. Recompiler output is derived from
Nintendo's code: generate it locally into a git-ignored folder and never publish
it. Dolphin is GPL-2.0+: read it as a reference for behaviour, and do not copy
its code unless the port is also licensed under the GPL.

## 2. Architecture

```
            +-------------------------- frontend (winit window, config, menus) ---+
            |                                                                     |
 user's     |   guest-cpu          guest-mem             hle-os                   |
 extracted  |   - interpreter      - MEM1 24 MiB         - boot (low-mem globals) |
 disc  ---> |   - recompiled fns   - MEM2 64 MiB         - threads (coroutines)   |
            |   - dispatch table   - MMIO router         - interrupts, timebase   |
            |        |                  |                - OSLink hook (REL map)  |
            |        v                  v                                         |
            |   hle-ios (IPC regs 0xCD000000)    gx (WGPipe 0xCC008000, CP/PE)    |
            |   - /dev/fs  -> host save dir      - FIFO decoder                  |
            |   - /dev/di  -> extracted files    - vertex loader, XF, BP state   |
            |   - /dev/es, /dev/stm, stubs       - texture decode + cache         |
            |   - /dev/usb/oh1 -> emulated BT    - EFB/XFB model                  |
            |       HID Wiimotes <- input        |                                 |
            |                                    v                                 |
            |   dsp-ax (DSP mailbox 0xCC005000)  vk-render (ash): TEV ubershader,  |
            |   - AX ucode HLE mixer -> cpal     pipelines, present to swapchain   |
            +---------------------------------------------------------------------+
```

### 2.1 Cargo workspace

The existing `nsmbw` library stays as it is and remains the only
`default-members` entry. A plain `cargo check` (and `scripts/check.ps1`)
therefore still checks only the reconstruction. Build the port with
`cargo build -p frontend`. Crates are added when their milestone starts, not as
empty placeholders; P0 added only `crates/frontend`.

| Crate | Role |
|---|---|
| `crates/guest-mem` | Big-endian MEM1/MEM2, cached and uncached mirrors (`0x8/0xC`, `0x9/0xD`), physical masking for DMA, locked-cache scratch at `0xE0000000`, MMIO routing for `0xCC00xxxx`/`0xCD00xxxx`. |
| `crates/guest-cpu` | `Cpu` context (GPRs, FPRs as paired `f64`, CR, XER, LR, CTR, FPSCR, GQRs, MSR, SRR0/1), instruction decoder, interpreter, and the address → host-function dispatch table. |
| `crates/ppc-recomp` | Build-time tool: reads `main.elf` and the REL ELFs plus the ledger's function list, and writes Rust into `gen/` (git-ignored). |
| `crates/game-recomp` | Thin crate that `include!`s the generated shards and registers them in the dispatch table. |
| `crates/hle-os` | HLE boot, thread coroutines, exception and interrupt delivery, decrementer and timebase, `OSLink` hook, symbol map. |
| `crates/hle-ios` | The IOS devices listed in 2.4 (request handling in guest memory, NAND folder, disc reads). |
| `crates/hw` | Hardware registers: PI interrupt cause/mask and CPU FIFO, IPC registers, VI timing, DSP/ARAM/AI, EXI (RTC, SRAM), SI, and the CP/PE registers in front of `gx`. Added in P2; `dsp-ax` takes over its audio stub. |
| `crates/gx` | FIFO decode, CP/XF/BP register state, vertex loader, transform and lighting (on the CPU for now), texture decoders, encoder and cache, TMEM. Outputs draw batches, EFB copies and per-draw records for frame interpolation (`interp`); reads and writes Dolphin FIFO logs (`dff`). Free of Vulkan types, so it can be unit-tested. |
| `crates/vk-render` | `ash` + `gpu-allocator`: the TEV ubershader (WGSL, compiled by `naga`; indirect texturing, fog, Z textures, destination alpha by dual-source blending), pipelines and their on-disk cache, textures, EFB render target, the EFB copy pass (format conversion, RAM writeback, CPU peeks), XFB images, swapchain present with V-Sync on or off, an overlay, PNG screenshots, and a headless mode. |
| `crates/render` | What every renderer shares: the `Backend` trait the frontend draws through, its types, the WGSL ubershader and copy pass, and the GX state decoding (blend keys, samplers). |
| `crates/d3d-render` | Direct3D 12 and Direct3D 11 renderers (Windows): the same WGSL as HLSL (naga, compiled by `d3dcompiler_47`), the same design as `vk-render` (section 17). |
| `crates/dsp-ax` | DSP mailbox model, AX microcode HLE mixer, AI output through `cpal`. |
| `crates/input` | Keyboard and `gilrs` gamepads mapped to Wiimote state (buttons, sideways layout, shake, tilt), up to 4 players. |
| `crates/frontend` | The binary: the game on its own thread, the `winit` window with frame pacing and interpolation, display settings (`settings.toml`, hotkeys), the performance monitor, FIFO-log replay, screenshot and trace tools. |

Shaders: write GLSL and compile it to SPIR-V at build time with `naga`, which is
pure Rust and needs no Vulkan SDK. Install the Vulkan SDK anyway for the
validation layers.

### 2.2 CPU: interpreter first, then the recompiler

**The interpreter comes first** because it is:
1. the quickest path to booting the game,
2. the correctness oracle for the recompiler (lockstep comparison), and
3. a permanent fallback for any address the recompiler did not cover, such as
   code reached only through computed jumps.

Instruction semantics need particular care in these places:

- Integer: carry and overflow (`addc/adde/subfe/addze`, `srawi` carry), `rlwinm`
  and `rlwimi` masks, `cntlzw`, `divw` edge cases (result undefined but
  deterministic on hardware), and `lwarx`/`stwcx.`.
- Floating point: single-precision operations round through `f32` the way
  `frsp` does. `fmadd`-family instructions are fused (`f64::mul_add`, then round).
  `fres` and `frsqrte` need the hardware estimate tables, not exact division,
  because physics code can depend on them. `fctiwz` truncates. `fsel` is exact.
- Paired singles: `ps_*` arithmetic, `ps_merge*`, `ps_sum*`, and `psq_l`/`psq_st`
  with GQR quantisation (u8/s8/u16/s16 scaled). The stock Ghidra language could
  not decode these, so expect them in hot code.
- Cache operations: `dcbz` **must** zero 32 bytes. `dcbf`, `dcbst`, `dcbi`,
  `icbi` and `sync` are no-ops, except where `dcbi` interacts with the locked
  cache's DMA.
- `mftb` and the decrementer derive from a guest cycle counter, with the
  timebase at 60.75 MHz (bus clock divided by 4).

**Recompiler design.** It emits one Rust function per guest function:
`fn f_802b3b00(c: &mut Cpu, m: &mut Mem)`.

- Function list: Ghidra `functions.tsv` (all images), the gap corpus, and the
  pointer-table targets from the ledger. Extents use the descent rules from the
  handoff, section 4 (`bcctrl` falls through, and so on).
- Control flow inside a function: a `loop { match block { ... } }` state
  machine over basic blocks. It is simple, always correct, and LLVM optimises
  it well.
- Direct `bl` becomes a direct Rust call. Indirect calls (`bctrl` through
  vtables, function pointers) go through the dispatch table, and miss to the
  interpreter.
- Jump tables (`bctr`) become a `match` when the table is recovered; otherwise
  the interpreter handles them.
- Interrupt and timing checkpoints sit at function entry and on loop
  back-edges: subtract an instruction-count budget, and when it runs out,
  service timers and interrupts.
- REL code: the guest's own `OSLink` runs normally and patches guest memory. A
  hook after `OSLink` records each module's section load bases. Recompiled REL
  code reads relocated values (`lis/addi` pairs, cross-module `bl`) through
  `rel_base(module, section) + addend`, using the ELF relocations, so it is
  correct wherever the heap places the module.
- Output is sharded into about 64 modules for parallel and incremental
  compilation. If `rustc` compile times become unworkable, the fallback is a
  Cranelift JIT, which is still pure Rust.

**Lockstep validator:** run each recompiled function and the interpreter from the
same snapshot, then compare registers and dirtied memory. Run it at boot over
every function the game executes, and on random inputs for leaf functions.

### 2.3 OS layer (`hle-os`)

- **Boot:** skip the apploader. Load the DOL sections and `fst.bin` into MEM1 the
  way the apploader would, populate the low-memory globals (arena low/high,
  memory sizes, console type, bus and CPU clocks, FST pointer, MEM2 bounds, IOS
  version), then enter at the DOL entry point (`__start`).
- **Threads:** the Wii OS does its own context switches through
  `OSSaveContext`/`OSLoadContext`/`rfi`, which are among the "machine-state"
  partials in the ledger. In the interpreter these work naturally, since they
  only swap register state. In recompiled code each guest thread runs on its
  own stackful coroutine (`corosensei`) on one host thread, which is
  deterministic and matches the single-core Broadway. `OSLoadContext(ctx)`
  resumes the coroutine that owns `ctx`.
- **Interrupts:** at a checkpoint, save an `OSContext` exactly as the vector stub
  would, then run the guest handler (`__OSDispatchInterrupt` path). Sources: VI
  retrace, PE finish/token, DSP/AI, IPC (IOS replies), decrementer, and the
  EXI/SI stubs.
- **Timing:** the guest cycle counter advances by instructions executed. Host
  vsync paces VI retrace at 59.94 Hz, and the guest catches up to it.

### 2.4 IOS layer (`hle-ios`) — one boundary: the IPC registers at `0xCD000000`

IOS decodes the first 32 bytes of each submission into an owned
`RequestHeader` before dispatch. This includes the command, descriptor
and five argument words. Legacy STM recovery uses the same decoder.
Vector descriptors hold addresses and lengths, not copies of payloads.
Deferred requests keep their guest address so the reply still updates
the live header after the device completes.

| Device | Behaviour |
|---|---|
| `/dev/di` | Disc reads, served from the extracted `files/` tree by mapping partition offsets back through `fst.bin`. |
| `/dev/fs` + NAND paths | A host folder (`saves/nand/`). The save file goes in the title's data directory. `SYSCONF` and `setting.txt` are generated with sane defaults (language, 16:9 flag, sensor bar). |
| `/dev/es` | Title ID, ticket views and IOS version: canned answers. |
| `/dev/stm/*` | Reset and power events, wired to window close. |
| `/dev/usb/oh1/57e/305` | Emulated Bluetooth: HCI, L2CAP, and the Wiimote HID report protocol (documented on WiiBrew). It feeds up to four virtual Wiimotes from `crates/input`, with no game-symbol knowledge needed. |
| `/dev/net/*`, WiiConnect24, SD | Report "absent"; the game handles this. |

Bring-up shortcut: before Bluetooth works, hook `KPADRead` once it is located
in the image, so testing can start earlier. Treat this as temporary.

### 2.5 Graphics (`gx` + `vk-render`) — the largest piece

1. **Capture:** guest writes to the write-gather pipe (`0xCC008000`) append to a
   command stream. CP/PI FIFO registers and watermark interrupts are modelled
   enough for the SDK's FIFO handling. PE token and finish raise interrupts,
   since `GXDrawDone` waits on them.
2. **Decode:** NOP, `LOAD_CP_REG`, `LOAD_XF_REG`, `LOAD_INDX_A..D`, `CALL_DL`
   (display lists read from guest memory), `INVL_VC`, `LOAD_BP_REG`, and all
   draw primitives (quads, triangles, strips, fans, lines, line strips, points).
3. **Vertex loader:** VAT and VCD formats (direct, index8, index16; component
   types and fractional bits), converted on the CPU into one host vertex format
   and uploaded per batch.
4. **XF in the vertex shader:** position, normal and texture matrix memory,
   projection and viewport, 2 colour channels × 8 lights, and up to 8 texgens
   including post-transform matrices.
5. **TEV in a fragment ubershader** driven by packed BP state in a uniform or
   storage buffer: 16 stages, colour and alpha combiners, swap tables, konst
   colours, 4 indirect stages (NSMBW water and lava distortion), alpha compare,
   z-texture, fog, and destination alpha. Specialised pipelines can come later,
   behind a cache, if performance needs them.
6. **Textures:** CPU decode of I4, I8, IA4, IA8, RGB565, RGB5A3, RGBA8 and CMPR
   to RGBA8, plus C4/C8/C14X2 with TLUT palettes. The cache is keyed by address,
   format and content hash, and covers mips, LOD bias, wrap, clamp, mirror and
   filtering.
7. **Raster state:** blending, logic ops, depth, culling, scissor and scissor
   offset, colour and alpha update masks.
8. **EFB/XFB:** the EFB is an offscreen target at internal resolution × scale.
   EFB-to-texture copies (with the format conversions, including Z) feed effects
   and screen wipes. EFB-to-XFB copies are virtual: VI presents whichever copy
   matches the XFB address it is pointed at on retrace. CPU EFB peeks and pokes
   get a slow readback path.

**Verified independently of the CPU work:** record Dolphin FIFO logs (`.dff`) of
representative scenes (title, world map, 1-1, underground, water, lava, ghost
house, airship, boss, 4-player), replay them through `gx` + `vk-render`, and
compare against Dolphin screenshots at native resolution. This lets graphics
progress in parallel with sections 2.2–2.4.

### 2.6 Audio (`dsp-ax`)

The game uploads AX microcode to the DSP through the mailbox (`0xCC005000`).
Identify it by hash and run an HLE AX mixer every 5 ms frame:

- parameter blocks from guest memory
- ADPCM and PCM8/16 decode
- polyphase sample-rate conversion
- volume and pan ramps
- the aux A/B/C buses that the game's effect callbacks use
- AI DMA output at 32 kHz, resampled to the device rate for `cpal`

NW4R `snd` (BRSAR and streamed BRSTM music) is guest code and works on top of
this once DVD and AX work. The Wiimote speaker can be silent at first.

## 3. Milestones (each ends with a check you can run)

Estimates assume one experienced developer working full-time with agent help.
They are honest ranges, not promises; graphics accuracy is the main source of
variance.

| # | Milestone | Done when | Estimate |
|---|---|---|---|
| P0 | Workspace and inputs | `cargo run -p frontend -- --check` finds the extracted disc, `main.dol`, the RELs and `fst.bin`, and opens a Vulkan window that clears to a colour, with no validation errors | 2–4 days |
| P1 | Guest core | Instruction test suite passes (≥1 test per opcode form, with special cases for the list in 2.2). The interpreter runs `__start` through `OSInit` until the first wait on emulated hardware. (Reaching `main` moved to P2: `OSInit` itself waits on DSP/ARAM, and IPC comes after that.) | 3–5 weeks |
| P2 | Boot HLE | With GX and DSP stubbed: the game reaches its main loop and VI retrace runs at 60 Hz; save-folder files are created; the log shows the REL modules linked through the `OSLink` hook | 4–6 weeks |
| P3 | GX → Vulkan (parallel with P1–P2) | All reference FIFO logs replay, each within a set PSNR threshold of Dolphin's frame, with no validation errors | 10–16 weeks |
| P4 | Title to World 1-1 | Live game: title screen, file select, world map, and 1-1 played to the flagpole on keyboard and gamepad, through emulated Bluetooth Wiimotes | 4–6 weeks |
| P5 | Audio | Music and SFX in 1-1 and the world map; streamed BRSTM loops cleanly; an A/B comparison against a Dolphin audio dump has no audible defects | 3–5 weeks |
| P6 | Recompiler | Every function executed during a scripted run passes lockstep; 60 fps in 4-player 1-1 with headroom; the interpreter fallback rate is logged and near zero | 6–10 weeks |
| P7 | Whole game | Completion checklist (section 4) passes on a fresh save | 8–16 weeks |
| P8 | Polish | 16:9, internal resolution scaling, controller remapping UI, borderless fullscreen, a one-folder release build (code and assets still read from the user's disc) | 2–4 weeks |

Sequenced with P3 running in parallel: roughly **9–15 months** to "entirely
playable".

## 4. Definition of "entirely playable"

All on a fresh save, through the normal UI:

- [ ] Boot through the strap and warning screens, file select, and a new game
- [ ] Worlds 1–8: every level, tower, castle, airship, ghost house and cannon
- [ ] Every boss fight (Larry through Bowser and the final sequence) and the credits
- [ ] World 9 unlocked via Star Coins and completed
- [ ] Toad houses and their minigames
- [ ] Save, quit, reload: progress, Star Coins and lives persist
- [ ] 2–4 players simultaneously, with bubbles, deaths and rejoining
- [ ] Shake (spin, pick up, carry), tilt platforms, and propeller suit flights work from the mapped controls
- [ ] Super Guide and hint movies play
- [ ] 60 fps with no audio dropouts during a full 4-player level
- [ ] No validation-layer errors and no interpreter-fallback spikes in a full playthrough log

## 5. Risks and mitigations

| Risk | Mitigation |
|---|---|
| GX edge cases (indirect textures, EFB copy formats, TEV precision) | FIFO-log regression suite from day one; Dolphin as a behaviour reference |
| Float divergence (estimates, fused ops, paired-single quantisation) | Exact estimate tables; lockstep against the interpreter; per-op unit tests against values captured in Dolphin |
| Thread and interrupt semantics | Coroutines plus checkpoint delivery; interpreter mode as the simple, trusted fallback |
| Recompiler compile times on ~1M instructions | Sharding, `opt-level=2` for generated crates, and the interpreter during development; Cranelift JIT as a fallback |
| Indirect branches the recompiler missed | Dispatch misses go to the interpreter and are logged, then fed back as new function seeds |
| Bluetooth HID emulation is larger than expected | Temporary `KPADRead` hook so gameplay testing is not blocked |
| Timing-sensitive game code (loading, audio sync) | Cycle-budget tuning; DSP and AI interrupts at their real cadence |

## 6. P0 status (2026-11-16)

Run from `D:\nsmbw`:

- `cargo run -p frontend -- --check` checks the game folder named in
  `port.toml` (or `--game <folder>`): `boot.bin` ID and revision, the DOL
  header, the DOL sections against `work/dol/main.elf`, every `fst.bin` entry
  against `files/`, and the four `*.rel.LZ` modules (LZ11-decompressed) against
  `work/rels`. **Passes** for `E:\mariobroswii`, and fails as intended for the
  PAL disc.
- `cargo run -p frontend -- --frames 300` opens a 1280×720 window on the RTX
  5070 Ti, clears it every frame through a FIFO swapchain, and exits. **Passes**:
  300 frames presented.

Still open:

1. Install the Vulkan SDK, then re-run `--frames 300` in a debug build. P0 is
   done when it reports 0 validation errors **with the layer on**. Today it
   prints `validation layer: not available`, so the "0 errors" it reports means
   nothing yet.
2. Resizing and minimising rebuild the swapchain in code, but have not been
   exercised by hand.
3. Record the first Dolphin FIFO logs (title screen, 1-1) into `work/fifo/` for P3.

## 7. P1 status (2026-11-16)

Added `crates/guest-mem` and `crates/guest-cpu`, plus `--boot` in the frontend.

- **Memory:** MEM1/MEM2 with their cached, uncached and physical mirrors, the
  locked cache at `0xE0000000`, and MMIO routing for `0xCC/0xCD/0xC8`.
- **Interpreter coverage:** every integer, branch, CR, load/store (including
  string, byte-reversed and `lwarx`/`stwcx.`), system (`sc`, `rfi`,
  `mfspr`/`mtspr` with timebase and decrementer), FP and paired-single
  instruction, plus `psq_*` quantisation and locked-cache DMA.
- **FP behaviour:** `lfs`/`stfs` are bit-exact (NaN payloads, denormals), FMA is
  fused, and the frC input of single-precision multiplies is rounded to 25 bits.
- **Tests:** `cargo test -p guest-mem -p guest-cpu` runs 26 tests, all passing.
  They target carries, masks, CR logic, divide edge cases, FP conversions,
  quantisation and DMA.
- **Known approximation:** `fres`/`frsqrte` use exact maths, not the hardware
  estimate tables (see 2.2).
- **Boot:** `cargo run --release -p frontend -- --boot` loads the DOL and FST,
  sets up low memory, and runs from `__start`. It completes `__init_hardware`
  and `__init_data`, then enters `OSInit` (`0x801AA800`),
  where the OS prints, through its own report routine:
  `L2 cache initialized`, `Exceptions initialized...`, and the RVL_SDK EXI and
  SI build banners (`Feb 27 2009`).
- **First hardware wait:** `0x801AC248..50` polls DSP CSR `0xCC00500A` for bit
  `0x20` (ARAM DMA done) inside the audio-system init. That is the start of P2.
- **Speed:** about 32 M instructions/s in a release build, roughly 4% of
  Broadway's 729 MHz. That is fine for boot bring-up but far too slow to play.
  P2–P4 will want a decoded-block cache in the interpreter, and P6 (the
  recompiler) is required for full speed.
- **Low-memory values** in `crates/frontend/src/boot.rs` follow Dolphin's
  direct-boot setup as recalled. P2 checks each one against what `OSInit`
  actually reads.

## 8. P2 status (2026-11-17)

Added `crates/hw`, `crates/hle-ios` and `crates/hle-os`. The boot loader moved
from the frontend into `hle-os`; `--boot` now only reports.

- **Run loop** (`hle-os`): runs 500-instruction slices, then advances the
  hardware and delivers an external (0x500) or decrementer (0x900) exception
  when MSR[EE] is set.
  - **Idle skipping:** when the scheduler's idle loop (`0x801B4FF0`) finds an
    empty run queue (`0x8042A708`), the loop jumps to the next video line
    instead of spinning. About 97% of guest time is skipped this way.
  - **`OSLink` hook:** logs each REL's section addresses.
- **Hardware** (`hw`):
  - PI interrupt cause and mask.
  - VI line timing: 525 lines at 29.97 Hz, with the four display interrupts.
  - The IPC registers, with ack then reply, as IOS does.
  - DSP: ARAM DMA (into MEM2, as Dolphin does on the Wii), the boot-ROM and
    task-boot mail handshakes, and AX command lists answered with a yield
    mail after 2000 cycles. AI DMA interrupts at the real 48 kHz cadence.
  - EXI: the RTC and SRAM chip; memory-card slots report empty.
  - SI: every GameCube port answers "no response".
  - CP/PE stubs plus a gather-pipe command walker:
    - It tracks vertex formats and display-list calls, and raises the PE
      draw-done and token interrupts.
    - It only parses bursts written while the CPU FIFO is linked to the GPU,
      so display lists being recorded are skipped.
    - The FIFO write pointer advances per 32-byte burst, at write time.
- **IOS** (`hle-ios`):
  - `/dev/fs` and NAND files in `saves/nand/`, plus generated `SYSCONF` and
    `setting.txt`.
  - `/dev/es`: title ID, title dir, ticket view, consumption.
  - `/dev/stm`: the event hook is held, as on hardware.
  - `/dev/di`: disc reads mapped through `fst.bin` to the extracted files;
    the trace names each file.
  - `/dev/usb/oh1/57e/305`: an HCI controller with no remote devices. It
    returns command-complete and command-status events, and inquiry finds
    nobody. `/dev/net/*` opens fail, which the game accepts.
- **Tests:** `cargo test -p guest-mem -p guest-cpu -p hle-ios -p hw -p hle-os`
  runs 32 tests, all passing. New this milestone: the `SYSCONF` and
  `setting.txt` formats, NAND path containment, the gather-pipe walker, DSP
  mail handshakes and ARAM DMA.
- **Result:** run `cargo run --release -p frontend -- --boot --steps 20000000000`
  (about 27 s of guest time; the limit counts guest cycles).
  - **Startup:** `main` is reached after 9.8M instructions. Every SDK library
    initialises and prints its banner (GX, VI, WPAD, KPAD, AI, AX, DSP, NW4R
    G3D/LYT/SND/EF), and the Bluetooth stack comes up.
  - **RELs:** all four are linked: `d_profile`, `d_bases`, `d_enemies`, `d_en_boss`.
  - **Loading:** the game loads the strap screen (`wiiStrap.arc`), fonts,
    messages, the HOME-button menu, the sound archive, scene wipes and effects.
  - **Frame loop:** it then settles into its frame loop. The game thread is in
    `frame_loop` → NW4R layout drawing.
  - **Rates:** VI retraces run at 59.9 per guest second, with about 2 draw-done
    syncs and 1.5k draw commands per frame. The host runs about 180 retraces
    per second, 3× real time, at 60–75 M instructions/s.
- **Not done (P2 criteria):**
  1. The game's own save file is not created yet. NSMBW writes it after the
     strap screen, which waits for a button press, so this needs the
     emulated Wiimotes (P4). Only `SYSCONF` and `setting.txt` exist in
     `saves/nand/` so far.
  2. 60 Hz is reached in guest time, not paced to the host clock. Real-time
     pacing belongs with the window loop (P3/P4).
- **Open approximations:**
  - The AX microcode only acknowledges command lists. It writes no mixed
    audio and no voice-state updates (P5). Streams that wait on voice
    progress may stall.
  - The low-memory boot values are still unverified one by one. The boot
    succeeds with them.

## 9. P3 status (2026-11-17, first pass)

Added `crates/gx` and `crates/vk-render`. The frontend's P0 clear-screen
presenter is gone: with no mode flag, `nsmbw-port` now runs the game in a
window, one video field per host frame, paced to 59.94 Hz.

- **`gx`** replaces the P2 command walker in `hw`.
  - **Commands:** decodes every FIFO command, including display-list calls
    and indexed XF loads. The BP mask register is honoured.
  - **Register state:** CP (VCD, VAT, arrays), XF (matrices, lights,
    texgens, viewport, projection), BP (TEV, PE, textures, TLUT loads into a
    TMEM model).
  - **Vertex loader:** all component formats; direct, index8 and index16
    attributes; NBT with three indices.
  - **Transform, on the CPU:**
    - position and normal matrices, projection and viewport;
    - both colour channels with eight lights (diffuse functions, spot and
      specular attenuation);
    - texgens with post-transform matrices.

    The output is already in Vulkan clip space for a 640×528 EFB. This
    differs from the plan in 2.5, which put it in the vertex shader; it can
    move there later behind the same output.
  - **Primitives:** quads, triangles, strips and fans become triangle lists.
    Lines and points become screen-space quads.
  - **Textures:** all ten formats, with TLUTs and mip levels. A cache keyed
    by address, format and a content hash makes each texture decode and
    upload once.
  - **Copies:** EFB copies, both to XFB and to texture, with clears.
- **`vk-render`:**
  - **Ubershader:** one WGSL pair, compiled to SPIR-V at startup by `naga`
    (no SDK needed). The fragment stage runs the TEV in integer maths from
    each draw's packed BP state, found by instance index:
    - 16 stages, swap tables, konst colours, compare modes;
    - clamp and scale;
    - alpha test with both comparisons.
  - **Pipelines:** keyed by blend mode. Cull, depth and scissor are dynamic
    (Vulkan 1.3, dynamic rendering).
  - **Textures and samplers:** bound as descriptor arrays, rewritten per
    frame.
  - **EFB and XFB:** the EFB is RGBA8 + D32 at `--scale` × native (default
    2). XFB copies are kept per guest address, and the one VI register
    0x1C points at is presented, letterboxed to 16:9.
  - **Screenshots:** `--screenshot` saves that XFB as a PNG.
- **Result:**
  - **Strap screen:** renders correctly at 1× and 2×, including the fade-in
    from black and the animated second panel.
  - **Steady state:** about 9 draws per field. The host runs about 117
    fields/s unpaced, and 59.94 when paced.
  - **Commands:**
    ```
    cargo run --release -p frontend -- --frames 400 --unpaced --screenshot shot.png
    cargo run --release -p frontend -- --frames 300   # 0 validation errors reported
    ```
  - The game draws the strap screen identically whether `SYSCONF` says 4:3
    or 16:9. (Because the SDK rejected that `SYSCONF`; fixed in 11.2.)
- **Tests:**

  ```
  cargo test -p guest-mem -p guest-cpu -p hle-ios -p hw -p hle-os -p gx -p vk-render
  ```

  runs 39 tests, all passing. New this milestone:
  - texture formats (I8, RGB5A3, RGBA8, CMPR) and the texture cache;
  - the vertex loader (direct and indexed);
  - viewport mapping;
  - the FIFO decoder and BP mask;
  - a WGSL validation test for the ubershader.
- **P3's criterion (reference FIFO logs replayed against Dolphin) is not met
  yet.** No `.dff` logs exist (P0 item 3), the validation layer is not
  installed (P0 item 1), and every screen after the strap needs input (P4).
- **Not implemented yet** (each needs a scene that uses it to verify; all eleven are done in section 10):
  1. Indirect textures (the state is already packed for the shader). Water
     and lava need these.
  2. Fog.
  3. Constant and destination alpha. This needs dual-source blending.
  4. Z textures and z-freeze.
  5. Logic ops other than clear, copy and no-op.
  6. Per-channel clear masks.
  7. TMEM preloading (BP 0x60–0x63).
  8. Emboss texgens, which are approximated.
  9. EFB copy format conversion: intensity, Z and 6-bit formats.
  10. EFB copies stay on the GPU and are not written to RAM, so CPU reads
      of a copy's destination see stale bytes.
  11. CPU EFB peeks and pokes.

## 10. P3 second pass: the GX features, speed, and display settings (2026-11-17)

### 10.1 Interpreter speed

Measured with Windows' sampling profiler (`xperf`, a new `profiling` build
profile with debug info): nearly all host time was the interpreter. Fetch and
bookkeeping in `Cpu::step` took 27%, decode and simple instructions 33%,
loads and stores 14%. GX, hardware and rendering were under 1% together.

- **Guest memory:** one buffer for MEM1, MEM2 and the locked cache, with a
  4 MiB page table and inlined fast paths. Slow paths (MMIO, edges) are cold
  functions.
- **Decoded-block cache** (`guest-cpu/src/blocks.rs`):
  - Straight runs of up to 32 instructions are decoded once into
    (handler, word) pairs and checked against memory on every entry, so
    rewritten code is decoded again.
  - Blocks end at branches and before the run loop's special PCs (the idle
    loop and `OSLink`).
  - The windowed game uses it (`System::run_fast`); `--boot` keeps the
    per-instruction path for its instrumentation.
- **Dedicated handlers** (`fast.rs`) cover the ~40 most common instruction
  forms, skipping `execute`'s large prologue and two-level dispatch.
  `tests/fast_paths.rs` checks each one against the interpreter on random
  states.
- **Multiply-add:** `fmadd`-family instructions use the host FMA
  instruction; `f64::mul_add` without it is a software routine.

| Path | Before | After |
|---|---|---|
| Game window (`--frames 60 --unpaced`) | ~87 M instructions/s (estimated) | 170–195 M/s |
| `--boot` report (instrumented) | 74 M/s | 77 M/s |
| Tight synthetic loops (`tests/speed.rs`) | 80–120 M/s | 116–228 M/s |

The strap screen still matches the P3 reference pixel for pixel, and
`--boot` runs the same instruction count. **This is still not full speed for
gameplay.** A busy field (about 12 M instructions, as during boot loading)
takes about 60 ms, so expect 15–20 fps where the game is busy until the
recompiler (P6).

### 10.2 GX features

All eleven items section 9 left open are built, each with a test:

1. **Indirect texturing:** lookups with scales, the three static and dynamic
   matrices, bias, wrapping, add-previous, and alpha bump (normalised too).
2. **Fog:** all functions, perspective and orthographic, with range
   adjustment.
3. **Destination alpha:** dual-source blending. The EFB gets the constant
   alpha while blending uses the TEV's.
4. **Z textures:** u8, u16 and u24, add and replace. **Z-freeze:** the depth
   plane of the last unfrozen triangle.
5. **Logic ops:** all sixteen, through Vulkan's logic ops.
6. **Per-channel clear masks:** a masked full-rectangle draw.
7. **TMEM preloading** (BP 0x60–0x63), including RGBA8's split banks.
   Preloaded textures are read from TMEM.
8. **Emboss texgens:** the light direction in tangent space.
9. **EFB copy formats:** a copy pass converts to every copy format,
   intensity and depth copies included, with an exact 2×2 box filter. This
   also fixes a decoding bug: the copy format bits were read unscrambled.
10. **RAM writeback:** each texture copy is also rendered at native size and
    read back; the game thread encodes it into RAM in the copy's texture
    format (`gx::texture::encode`), and the GPU copy stays valid for those
    bytes.
11. **CPU EFB peeks and pokes** at physical `0x08000000`. Pokes are ordered
    with the gather-pipe data. Peeks read a snapshot the renderer refreshes
    each frame while the game keeps peeking.

Also: the texture-coordinate scale registers (BP 0x30–0x3F) now apply to
every lookup.

`vk-render/tests/gx_features.rs` drives hand-built command streams through
`gx` and a headless renderer on the GPU and reads back the EFB. It covers:
- fog, XOR logic op, destination alpha;
- the alpha-only clear, a poke, z-freeze, a Z texture;
- an indirect lookup shifted by four texels;
- an RGB565 copy written back as `F8 00`.

**Caveat:** RAM writeback and EFB peeks arrive one to two frames late,
because the GPU runs after the field. Exact timing would need a GPU sync at
every copy.

### 10.3 P3's check: FIFO-log replay

```
nsmbw-port --replay log.dff [--frame n] [--scale 1] [--screenshot out.png] --compare dolphin.png [--min-psnr 30]
```

- **Format:** `gx::dff` reads Dolphin's FIFO-log format (versions 1–6), laid
  out as in Dolphin's `FifoDataFile.cpp`.
- **Replay:** the starting state is loaded the way `FifoPlayer::LoadRegisters`
  and `ClearEfb` do it. Each frame's RAM updates are applied at their FIFO
  positions, and EFB copies are written back to RAM.
- **Result:** the chosen frame's XFB is captured, and the exit code fails
  below the PSNR threshold or on validation errors.
- **Tested** with a synthetic log written by `gx::dff::write`.

**Still to do for the formal criterion:**
1. Record logs and frame dumps in Dolphin (Graphics > Advanced > Dump
   Frames; Tools > FIFO Player > Record).
2. Install the Vulkan SDK for the validation layer.

The scenes worth recording (title, 1-1, water, lava, world map) need P4's
input to reach in this port, but not in Dolphin.

### 10.4 Frame rate and display settings

These follow the design of WitherBlitz's NSMB-Wii-Recompilation (aurora's
`frame_interpolation.cpp`, its display settings), rewritten for this
interpreter-based port.

- **Game thread:** the game runs on its own thread, paced to 59.94 Hz, and
  hands each field's GX output to the render thread. Renderer results (RAM
  writebacks, EFB snapshots) go back over a channel.
- **Frame rates:** 60 (native), 90, 120, 144, 165, 180, 240, 300, 360, or
  unlocked (`--fps`, or F5/F6).
  - Above 60, frames are drawn one field behind real time, between the two
    newest fields.
  - Draws are paired by identity and nearest screen position. Large jumps
    don't pair.
  - Position matrices are interpolated rigidly: quaternion rotation, linear
    scale and translation, with a linear fallback for shear. Projection and
    viewport are blended.
  - The game still advances 59.94 times a second.
- **Measured on this PC** (RTX 5070 Ti):
  - 90–240 fps hold their target.
  - 300 and 360 reach about 270, because each present costs about 2 ms in
    the driver's present path.
  - Unlocked runs at about 570.
- **Settings and hotkeys:**
  - V-Sync (F7; off uses mailbox).
  - Borderless fullscreen (F11).
  - Resolution 1–8× or `native` (next start).
  - Aspect 16:9 or 4:3 (F9): the picture changes at once; the game reads
    `SYSCONF` `IPL.AR` at its next start.
  - Performance monitor (F3): FPS, game FPS, CPU and render milliseconds,
    and a frame-time graph.
  - Battery saver (F4): draws every other field.
  - F1 lists the keys. Changes are saved to `settings.toml`.
- **Process:** on Windows, the process runs at above-normal priority with
  power throttling off. Fields slower than 20 ms are logged. The Vulkan
  pipeline cache is kept in `cache/pipelines.bin`.

### 10.5 Features from NSMB-Wii-Recompilation, mapped to this plan

That port is a static recompilation built on WiiCompiled with aurora/Dawn
(C/C++). Its code cannot be dropped into this Rust port, so its features are
rebuilt here following its design. Windows first.

| Feature there | Here |
|---|---|
| Frame interpolation, V-Sync, fullscreen, battery saver, performance monitor | Done (10.4). The monitor has no size slider yet. |
| Aspect 4:3 / 16:9 | Done. Applies at the next start, as there. |
| Fill, 16:10, ultrawide (Hor+, via the widened `EGG::Screen` canvas) | P8: a game-side hook like their `dynamic_aspect.cpp`. Needs P4 to verify in levels. |
| Resolution 0.5×–4× and Native | Integer 1–8× and native done; 0.5× not. |
| Graphics on a second core, above-normal priority, drop reports, pipeline cache | Done. |
| Direct3D 12/11 renderers, Android, Linux builds | Android started (16); the others not planned now (Windows, Vulkan 1.3). |
| Keyboard, mouse, controllers, rebinding, combinations, Space Smart Spin, mouse as gyro, key prompts, rumble, real Wiimotes, Bluetooth passthrough | P4 (`crates/input`, emulated Bluetooth Wiimotes); rebinding UI in P8. |
| Clicking the game's menus and map | P8 (needs input plus game hooks). |
| Gameplay options (character pick, autosave, exit course, no time limit, infinite lives, power-up) | P8, as game hooks once P4 makes them testable. |
| Settings window, F10 bar | For now hotkeys and `settings.toml`; an in-game window in P8. |
| Spinning coins, depth-blur toggle | P8 (needs the game's draws identified in levels). |
| LAN and Tailscale lockstep multiplayer | New milestone after P7 (P9). The deterministic core already fits input-only lockstep. |
| HD texture pack | P8: replacement textures keyed by `gx`'s texture hash. |
| Languages, Newer Super Mario Bros. Wii, disc image picker, update button | Languages with P4 (`SYSCONF` `IPL.LNG`); the rest after P7. |

### 10.6 Tests and checks

```
cargo test -p guest-mem -p guest-cpu -p hle-ios -p hw -p hle-os -p gx -p vk-render -p frontend -p input
cargo test --release -p guest-cpu --test speed -- --ignored --nocapture   # interpreter throughput
nsmbw-port --frames 400 --unpaced --screenshot shot.png                   # identical to docs/img/p3_strap.png with aspect = "4:3" (see 11.2)
nsmbw-port --frames 300 --fps 144                                         # interpolated
```

`scripts/check.ps1` and `--check` print OK.

## 11. P4 status (2026-11-17): done

Added `crates/input` and the emulated Wii Remotes. **P4's criterion is
met:** `scripts/1-1.press` plays from boot through the title, file select,
the opening, the World 1 map and World 1-1 to the flagpole and back to the
map with 1-1 cleared, all through the emulated Bluetooth Wii Remote
(11.10). With GX on its own threads (11.8), every scene measured runs at
full speed and 240 fps. Still open: gamepads (`gilrs`) are untested on
real hardware; the keyboard and the scripted remote are tested.

### 11.1 Emulated Bluetooth Wii Remotes

- **Controller** (`hle-ios/src/bt.rs`): HCI commands and events, ACL data,
  and L2CAP signalling for up to four remotes.
  - A remote pages the Wii once page scan is on. The Wii accepts, reads the
    remote's name, features, version and clock offset, and authenticates.
  - The remote then opens the HID control (PSM 0x11) and interrupt
    (PSM 0x13) channels, and both sides configure them.
  - Every ACL packet from the Wii is answered with Number Of Completed
    Packets.
  - If the Wii disconnects a remote, it stays off until a button is pressed.
- **Remote** (`hle-ios/src/wiimote.rs`): the HID report protocol.
  - Output reports: LEDs, reporting mode, status, memory and register reads
    and writes, IR, and speaker.
  - Input reports: status, read data, acknowledgements, and every data
    mode.
  - EEPROM: Dolphin's IR and accelerometer calibration.
  - Accelerometer: the remote is held sideways and flat. Tilt rolls gravity
    towards Y; shaking swings all three axes at 6 Hz.
  - Not attached or not modelled: extension controllers and MotionPlus
    (reads fail as "unavailable"), IR points (reported empty), speaker
    output.
  - Reports run at 200 per second in continuous mode, as Dolphin's do.
- **Pairing:** at every start the remotes are written to `SYSCONF`
  `BT.DINF` (Dolphin's addresses). Read Stored Link Key returns a key per
  remote.

### 11.2 Fixes found on the way (they affected every scene)

1. **`SYSCONF` was rejected.** The generator wrote a null byte after each
   array item. The SDK's parser (reconstructed at `0x801DBEB0`) checks that
   each item ends where the next begins, so it threw the whole file away
   and used defaults.
   - Effects: aspect ratio, language and the paired-remote list were never
     read. That is why section 9 found the strap screen identical at 4:3
     and 16:9.
   - Fixed, plus `nand::sysconf_valid`; a stale file is regenerated.
   - With `aspect = "4:3"` the strap screen is still pixel-identical to
     `docs/img/p3_strap.png`. At 16:9 (the default) the game now draws its
     anamorphic widescreen layout.
2. **No FP-unavailable exception.** The OS saves FPU registers lazily: it
   clears MSR[FP] on a thread switch and relies on exception 0x800 to swap
   them. Without it, threads saw each other's FPRs.
   - Seen on the title screen: an angle loop got `f0` = 0.9 instead of
     65536.0 and spun forever, freezing the game.
   - Now an FP instruction with MSR[FP] clear traps (interpreter and block
     cache), with a test.
3. **Save files:** the title's data directory is created at start, and
   ReadDirectory on a file returns "invalid" (-101), which the SDK takes to
   mean "exists". The game now creates `wiimj2d.sav` and `banner.bin`, which
   closes P2's open item 1.
4. **AX voices progress:** each 3 ms frame, the command list's `0x0004`
   command gives the voice list.
   - Every running voice moves through its samples at its rate, wraps at
     its loop point, or stops at its end; the position and running flag go
     back to its PB.
   - Streams now refill at the real rate.
   - Still no mixing or output (P5).

### 11.3 Game functions answered on the host

`hle-os` answers some functions on the host:

| Address | What | Why |
|---|---|---|
| `0x801A3450`, `0x801A3880`, `0x801A48F0`, `0x801A5C10`, `0x801A6580`, `0x801A6D30`, `0x801A7A80`, `0x801A88B0`, `0x801A93F0` | AX aux effect callbacks return at once, only with `NSMBW_AUXFX=off` | Since P5 they run (reverb natively, `0x8026C210` below) and the DSP mixes their output back; turning them off also leaves the aux returns out. |
| `0x8026C210` | `nw4r::snd::FxReverbHi::UpdateBuffer`, computed natively (13) | Interpreted, the effects added 35% to the guest instructions of the run to 1-1; with the reverb native, 3% (most of it the delay, still interpreted). Ported from the recomp's `axfx_reverb_native.cpp`. |
| `0x801AC440/70/A0` | DC range loops return at once | Cache operations do nothing in this emulator. |
| `0x802E8620` | fdlibm `sqrt`, computed natively | Correctly rounded either way; skipped while the FPU is off. |
| `0x802CD4B0` | `EGG::LightTextureManager::drawAndCaptureTexture` skipped when nothing it reads changed (11.9) | A speed-up, not a workaround: kept after P5. `NSMBW_LIGHTTEX=off` turns it off. |
| `0x802E1AB4` | MSL `strcmp`, computed natively | Same result (difference of the first unequal bytes); 2% of guest time, mostly scene loads comparing effect names. Kept after P5. |

### 11.4 Controls (defaults from WitherBlitz's NSMB-Wii-Recompilation)

| Wii Remote (sideways) | Keyboard | Xbox-layout gamepad |
|---|---|---|
| D-pad | arrows | D-pad, left stick |
| 2 (jump) | X, Space | A |
| 1 (run, fire) | Z, Left Shift | B, X |
| Shake (spin, pick up) | C, Ctrl | Y, LB, RB |
| Tilt | Q / E | LT / RT, right stick |
| A | B | — |
| + / − / HOME | Enter or Esc / Tab or − / Home | Start / Back / Guide |

- The keyboard is player 1. Gamepads take players 1–4 in the order they
  connect, and a player's remote switches on with their first device.
- Not yet: Space Smart Spin, rebinding, rumble to gamepads, mouse as gyro.

Scripted input for tests: `--press <frame>:<buttons>[:<frames>]`, plus
`--shot <frame>:<png>` and `--trace-ios`. `--profile-guest` prints the
hottest guest functions. `--log-fps` prints, once a second, the frames
shown, the game's speed, and the emulation and render times.

```
nsmbw-port --frames 7200 --unpaced --press 600:a --press 1550:2 --press 2600:2 --press 3000:2 --press 3400:2 --press 5150:down:900 --press 6100:2 --press 6300:2 --press 6700:2
```

With an existing save this runs, in order:
1. the strap screen and "Hold the Wii Remote sideways";
2. the title screen;
3. file select and Select Players (1);
4. the opening cutscene (Peach's birthday, the airship);
5. the castle: Mario walks out (the remote's D-pad down is screen right);
6. the World 1 map;
7. World 1-1, where the script's jumps run Mario into the first Goomba.

On a fresh save, "save data has been created" adds an OK prompt after
step 1, which shifts the later frame numbers.

### 11.5 Speed (unpaced, host time per field; 16.7 ms is full speed)

| Scene | Start of P4 | After the first pass | Now |
|---|---|---|---|
| Strap screen | 2–3 ms | 2–3 ms | 2–3 ms |
| Title screen | frozen (FP bug) | 11–13 ms | 11–13 ms (full speed) |
| Opening cutscene (11k draws, 77k vertices per field) | 60–76 ms | 47 ms | 27 ms |
| World map | — | 30–35 ms | 28–29 ms |
| **World 1-1** | — | — | **14 ms (full speed)** |

What changed, roughly in order of effect:

1. **Indexed geometry.** `gx` keeps each draw's vertices once and emits
   triangle-list indices (`Output::indices`); `vk-render` draws indexed,
   with the indices after the vertices in the frame's buffer. `Draw` ranges
   are index ranges; `DrawRecord` ranges stay vertex ranges.
2. **No per-vertex allocation.** The vertex loader borrows attribute bytes
   instead of allocating per attribute; triangle vertices are transformed
   straight into the output.
3. **Recycled output buffers.** The renderer hands each field's `Output`
   back (`ToEmu::Recycle`), so its vectors keep their capacity.
4. **Frame-interpolation records only when interpolating** (`ToEmu::Interpolate`;
   switched between fields so `model` stays aligned with `vertices`).
5. **Per-draw XF setup** (lights, channel colours, post matrices) decoded
   once and cached by an XF generation that position and texture matrix
   loads do not bump.
6. **Interpreter:**
   - Blocks are checked by per-page write generations kept by guest memory
     (stores and `ram_mut` bump pages that hold decoded code), not by
     re-reading their instructions; a test covers stores and DMA.
   - A 256-bit filter skips the special-address checks for almost every
     block.
7. **EFB copies to RAM are off by default** (`efb_copies_to_ram` in
   `settings.toml`; Dolphin's default is the same). They cost a readback,
   an encode and a hash per copy, about 15 per field.

**A bug found on the way:** written back late, a copy could land on memory
the game had already reused, corrupting it. Some runs faulted at
`0x802E1AB8`; with writebacks off, runs were identical. Each copy now
carries a hash of its destination at copy time (`CopyTex::ram_hash`), and
a writeback is applied only if that memory is unchanged. In one run 64,795
were applied and 3,423 skipped.

### 11.6 Game speed capped at 100%, and 240 fps (second speed pass)

Measured in real time (paced) with `--fps 240 --log-fps` at EFB 2x in a
1280x720 window:

| Scene | Before | Now |
|---|---|---|
| World 1-1 | game 100%, shown ~110 fps | game 100%, shown 240 fps |
| World map, opening cutscene | game ~50%, shown ~70 fps | game ~50%, shown 240 fps |
| After a slow stretch | game up to 106% while catching up | never above 100% |

1. **Pacing:** a late field no longer makes the game thread run the next
   fields back to back to catch up (it did for up to six fields, so the
   game briefly ran at 106%). Lateness over half a field restarts the
   schedule from now. No field starts before its slot, so the game cannot
   run faster than 59.94 fields a second.
   - Later (section 14): a field up to two fields late (33 ms, a scene
     load's slow field) keeps the schedule, and the next fields skip their
     sleep until it is met again; later than that restarts from now. This
     is not the old catch-up: it never makes up more than two fields, and
     still no field starts before its slot, so over anything longer than a
     couple of fields the game never runs faster than real time. A field's
     frame keeps its scheduled time (`GameFrame::time`), so interpolated
     frames stay evenly placed during the catch-up. The per-second game
     speed reading can show up to ~103% just after such a field.
   - Later (2026-11-23, the Practice tab): 100% is now the default game
     speed, not a cap. `ToEmu::Speed` sets 50-300% or Unlimited, and the
     Fast Forward binding (held) its own speed; the field slot is
     `FIELD * 100 / speed` and the catch-up scales with it. Net games
     ignore it (100%). Sound is time-stretched (`stretch.rs`, WSOLA) to
     last real time at its own pitch, steered by the output queue's fill;
     Unlimited is silent. Above 100% the window shows fields as they come
     (no interpolation) and only partly draws the ones it does not show;
     below 100% interpolation lags one (longer) field.
2. **GPU time per frame** (world map, timestamp queries): 3.65 ms became
   1.2 ms, with identical pixels (world map frame 5700, and the 4:3 strap
   screen).
   - The ubershader indexed local arrays by run-time values (texture
     coordinates and their derivatives, TEV registers, the konst table).
     GPUs keep such arrays in slow memory. They are now plain values chosen
     by `switch`; this was most of the gain.
   - Draws whose depth is the rasterised one (no z-freeze, no Z texture)
     use a fragment entry point without `frag_depth`
     (`fs_early`, pipeline key bit `EARLY_DEPTH`), so the GPU can test
     depth before shading.
3. **Render thread per displayed frame:**
   - Pairing draws for interpolation (`gx::interp::pair`) took 11 ms per
     field pair. Each record's screen position is now computed once, and a
     group whose draws come in the same order and barely move is paired in
     order: about 1 ms.
   - Interpolated vertices are written straight into the frame's mapped
     vertex buffer (`Renderer::render_with`, `interp::interpolate_into`),
     saving a copy of every vertex (11 MB per frame on the world map).
   - Retired textures and buffers are freed when the frame that last used
     them completes, instead of waiting for the whole GPU each time one is
     retired (1.4 ms per frame in 1-1).
   - Immediate present mode was tried and changed nothing: the present
     waited for the GPU, which the shader work fixed.

**Then still slow (fixed in 11.8): game speed on the world map and in
cutscenes (~50%).** GX decoding took about 15 ms of each 30 ms field on
the game thread:
vertex loading 5.4 ms, transform and lighting 6.4 ms, interpolation
records 2.1 ms, shading state 1.2 ms. The interpreter takes the rest.
Both of the field's PE finishes fall at its edges (one at the start, one
after all GX work), so a GX thread would overlap almost the whole field.
Next steps were, in order: a GX thread (done, 11.8); the vertex transform
in the vertex shader (plan 2.5, step 4); a display-list cache with write
generations from DC flushes and DMA; the recompiler (P6).

### 11.7 What carries over from NSMB-Wii-Recompilation's optimisations

That port is the same build (SMNE01 rev 1), and its `projects/nsmbw/MAP.txt`
names every function: the hooks above were found with it. Reviewed for this
port:

| There | Here |
|---|---|
| Vertex decode, transform and lighting on the GPU (aurora's generated shaders) | To do: 11.6's second step |
| Interpolation once per game frame; displayed frames only re-blend matrices | Partly done (pairing once per field pair, written straight to the GPU); the rest comes with the GPU transform |
| GX on its own thread (16 KB chunks, waits only where needed) | Done, as two threads (11.8) |
| `EGG::LightTextureManager::drawAndCaptureTexture` (0x802CD4B0) skipped when its inputs are unchanged | Done (11.9) |
| Write generations from DC flushes and DMA; texture hashes and a display-list cache keyed on them | To do, with the GX thread |
| Battery saver that skips the game's own drawing (`dGraph_c::painter`) every other frame | To do (P8); ours skips only the host render |
| Adaptive interpolation (fewer inserted frames while the game is late) | Not needed now that 240 holds |
| Native `strcmp`; `breffSearchName`/`breftSearchName` | `strcmp` done; the name searches later (load spikes only) |
| Merged gather-pipe stores, bigger GX chunks | Later (with the GX thread) |
| Native `nw4r::lyt` quad drawing, ~150 native GX functions | After P6 |
| Translator optimisations (register residency, leaf inlining, GQR hoisting) | P6 started (14); these are still to do |
| Draw merging, pipeline cache, bind-group cache, above-normal priority, async readback | Already here, or not needed |
| Native AX reverb and mixing | P5 (the callbacks are stubbed until then) |
| Exact-product FMA shortcut | Not needed: the host FMA instruction is used |

### 11.8 GX on its own threads

GX decoding now runs beside the interpreter, in two stages:

1. **Scanner, on the game thread** (`gx::thread::Scanner`): walks the FIFO
   stream for command lengths and raises the PE events (finish, tokens,
   with the BP write mask) at the same point inline decoding did. It also
   rewrites the commands that read RAM by address: a display list's
   commands are copied inline, and indexed XF loads become plain XF writes
   with the words as they are now. About 1 ms per field on the world map.
2. **Decode thread** (`gx` thread): the `Gpu` as before (register state,
   vertex loading, textures, TMEM, EFB copies). It reads vertex arrays and
   textures from guest RAM through `guest_mem::RamView`, a read-only view
   that shares RAM's allocation, as the real GPU reads RAM.
3. **Transform thread** (`gx-transform`, `gx/src/back.rs`): transform,
   lighting, the z-freeze plane, interpolation records and building the
   field's `Output`. It keeps its own XF state, fed every XF write in
   stream order, so it never reads RAM. The decode stage sends it ops in
   batches of 1,024.

**Synchronisation:** the game thread waits for the decode thread whenever
the scanner raised a PE event (twice per field on the world map), and for
both threads when it takes a field's output. At a finish the GPU has read
everything sent before it, as on hardware, so the game may reuse those
buffers. Emulated time does not move while waiting, so runs stay
deterministic.

**Checks:**
- Unpaced to 1-1, inline (`--gx-inline`) and threaded give the same guest
  instruction count, and screenshots at frames 1000, 2500, 3500, 4500,
  5700, 6500 and 6800 are byte-identical to each other and to the build
  before the split.
- `gx::thread::tests::threaded_matches_inline` runs a stream with a display
  list, an indexed XF load and masked tokens both ways.
- The 4:3 strap screen still matches `docs/img/p3_strap.png`.

**Interpolating, a new field is only prepared:** its textures are uploaded
and its copy targets made, but it is not drawn on its own, since the
in-between frames draw it anyway (unless its EFB is read back: copies to
RAM, CPU peeks, the last frame). `--shot` then saves the next in-between
frame, which is what the window shows.

| Scene (paced, `--fps 240`) | Before 11.6 | After 11.6 | Now |
|---|---|---|---|
| World map, opening cutscene | 50%, 70 fps | 50%, 240 fps | **100%, 240 fps** (game thread 14–18 ms) |
| World 1-1 | 100%, 110 fps | 100%, 240 fps | 100%, 240 fps (game thread ~10 ms) |

Unpaced to 1-1, the game thread's total time fell from 124.7 s (inline) to
80.3 s. Short dips remain at scene loads (title to file select, entering
the map or a level), where the guest decompresses and builds the scene.

**What carries over from the recomp next:** a display-list cache and the
GPU vertex transform (11.7); the light-texture skip is done (11.9).

### 11.9 Light textures redrawn only when they change

Every frame, courses and the world map redraw their light textures (the
normal-sphere maps their models are lit with) into a corner of the EFB and
copy each one out, around a save and restore of the EFB. While the lights
hold still that is the same picture each time.

`hle_os::light_texture` (after the recomp's `light_texture_cache.cpp`)
hooks `EGG::LightTextureManager::drawAndCaptureTexture` (0x802CD4B0). It
hashes what the call reads:
- its float arguments;
- the manager, its screen and its light textures;
- their light set, light objects and ambient colours;
- the EGG statics 0x8042AEC0..0x8042AF58.

Objects are hashed whole as heap blocks (the expanded heap's `UD` header
gives the size). When the key matches the manager's last call, the hook
only sets the manager's drawn-this-frame bit and returns. The last call's
EFB copies are still the textures at those addresses, because the GX
texture cache keeps a copy until its address is copied to again or its RAM
changes. The hook keeps the call's own early-outs (light textures off,
already drawn this frame, none to draw), which then run the game's code.

**Checks:**
- Unpaced to 1-1, 4,905 of 5,549 calls were skipped. Guest instructions
  fell from 8.72 to 8.25 billion, and screenshots at frames 1000, 2500,
  3500, 4500, 5700, 6500 and 6800 are byte-identical with the hook on and
  off.
- With it off, the instruction count is the same as before the hook.
- `light_texture::tests::repeats_are_skipped_until_a_light_changes`.
- When the window closes, the frontend prints how many redraws were
  skipped.

**Effect** (paced, `--fps 240`, game-thread time per field):

| Scene | Off | On |
|---|---|---|
| World map | 16.0–16.1 ms; seconds at 92–97% | 14.6–15.3 ms; never below 98% |
| World 1-1 | 11.1 ms | 10.1 ms |

The only dips left are while a scene loads.

### 11.10 World 1-1 to the flagpole (P4's check)

```
nsmbw-port --unpaced --press-file scripts/1-1.press --frames 9700
```

- `--press-file` reads `--press` entries from a file (spaces or lines,
  `#` comments). `scripts/1-1.press` explains each part of the run.
- Run: hold right and run (`down+1` on the sideways remote) from frame
  6300 and hop for 20 frames every 40, with changes where the rhythm
  failed:
  - an extra hop before the first Koopa;
  - no hops under the brick row with a Goomba on it;
  - a 4-frame tap onto the hilltop step under a ? block (a full jump
    hits the block and drops Mario back);
  - hops timed for the first pit and for the two groups of three Goombas.
- Mario reaches the flagpole at about frame 8880 with all five lives, the
  course is cleared at 9150, and by 9700 he is back on the World 1 map
  with 1-1 cleared and the path to 1-2 open. Screenshots:
  `docs/img/p4/1-1_start.png`, `1-1_flagpole.png`,
  `1-1_course_clear.png`, `1-1_back_on_map.png`.
- Unpaced runs are deterministic, so the file replays exactly (the replay
  matched the attempt's positions at the flagpole). Paced runs are not:
  renderer feedback (EFB snapshots) reaches the game at host-dependent
  times.
- `--watch-player` prints player 1's position every 10 frames. It finds
  the player through `daPyMng_c`'s IDs (0x80354E10) and
  `fManager_c::searchBaseByID`'s lists (0x80377A70), and reads the actor's
  position at +0xAC. The run was scripted from these numbers and the
  screenshots before each death.


## 12. P9: online multiplayer with drop-in and a camera per player (plan, 2026-11-18)

Replaces the restart-based lockstep netplay of NSMB-Wii-Recompilation
(`runtime/src/netplay`, read for ideas only).

### 12.1 Decisions (WitherBlitz, 2026-11-18)

| Question | Decision |
|---|---|
| Where players are | **Online first**: two PCs over LAN or Tailscale. Each PC shows its own player's view. Local split-screen later, on the same camera hooks. |
| When a player can join | **Any time**, mid-level too. The host sends its whole emulator state; nobody restarts. |
| The game's shared camera | **Active around everyone.** The game's own camera becomes a box around all players, so enemies, coins and blocks near any player run. No bubbling or pushing for being off-screen. Bubbles from A, deaths and pits stay. Each PC draws a normal-size view centred on its player. |
| Auto-scroll, boss rooms, zone changes | **The game's rules there.** In auto-scrolling zones and boss rooms both views follow the game's camera, with its bubbles and pushes. Pipes and doors to another zone move everyone, as now (one zone is loaded at a time). |

### 12.2 How it works

1. **Lockstep on inputs.** Every PC runs the whole game. Each field, every
   PC sends its local remote's input for field *n + delay*; field *n* runs
   once all inputs for it are in. The guest never sees anything else from
   the network, so the games stay identical.
2. **No host-dependent feedback in a net session.** Paced runs are not
   deterministic only because the renderer feeds the game: EFB copies
   written back to RAM, and EFB snapshots for CPU peeks. In a net session
   writebacks are off and peeks are answered without the renderer. Each PC
   also draws a different view, so this is needed anyway.
3. **Join by save state.** A joiner connects; at the next field boundary
   the host serialises its state (CPU, RAM, hardware, IOS with the
   Bluetooth stack, HLE OS, GX register state, NAND files) and sends it
   compressed. Both continue in lockstep from that field, and the joiner's
   remote switches on. The joiner writes saves to a session folder, never
   over its own.
4. **Desync check.** Every 120 fields each PC sends a hash of MEM1 and
   MEM2; a mismatch stops the session with the field number.
5. **Camera (12.1).** The game's camera (the scroll and zoom state in
   `dBg_c` and the screen in `dBgParameter_c`) is replaced, outside
   auto-scroll and boss zones, by a box around all players, so actor
   activation, sprite spawning and the off-screen checks cover everyone.
   Each player's view is drawn by running the draw pass once per player
   with the screen moved onto that player. Every PC runs every view, so
   the guest stays identical; each PC renders only its own player's. The
   frame (`dSys_c::execute`, 0x800E4E40) draws with `dGraph_c::painter`
   (0x800B64E0) and then runs `fManager_c::mainLoop` (0x80162E10), whose
   last pass is the actors' draw walk.

### 12.3 Phases (each ends with a check)

| # | Phase | Done when |
|---|---|---|
| M1 | Scripted remotes 2–4 (`--press p2:…`) | A two-player script joins player 2 on the World 1 map without restarting, and both play 1-1 on one PC with the game's shared camera |
| M2 | Net-safe determinism | With feedback off, a paced run gives the same RAM hashes per field as an unpaced one |
| M3 | Save states | Save at field *f*, load in a new process, run to *g*: RAM hash and screenshot match a run that never stopped |
| M4 | Lockstep netplay and joining | Host and joiner on 127.0.0.1: the joiner connects on the map and mid-level, and the hashes agree every 120 fields to the end of the run |
| M5 | Mid-level join | The joiner's player appears in the running level |
| M6 | Camera per player | Each PC's view is centred on its player; enemies and coins near either player work; two players finish 1-1 online |

The solo path must not change: `scripts/1-1.press` still reaches the
flagpole and the 4:3 strap screen still matches `docs/img/p3_strap.png`.

### 12.4 Status

**M1 (scripted remotes): done.** `--press p2:<frame>:<buttons>` drives
remote 2 (p1–p4); a remote switches on at its first scripted press
(`p2:5100:` with no buttons) and stays on. `--watch-player` prints every
player found in `daPyMng_c`'s ID list (0x80354E10, one word per player).
- A connected remote does not add a player by itself. The game adds one
  through the World Map menu (+, then Add/Drop Players): the new remote
  gets a slot with a character picked, and pressing 2 on it brings the
  player in. Checked from a saved map state: `5200:plus 5260:left 5300:2`,
  then `p2:5420:2` brought Luigi onto the map.

**M3 (save states): done.**
- `guest_mem::snap` is one walk over each type's fields that either writes
  them or reads them back in place (`Snapshot`), so saving and loading
  cannot disagree. Implemented for the CPU, RAM, hardware (PI, VI, CP/PE,
  IPC, DSP/AI, EXI, SI), IOS (open files relative to the NAND root, the
  Bluetooth stack, the Wii Remotes), the HLE OS (linked modules, the
  light-texture keys) and GX (the scanner, and the decoder's BP, CP, XF,
  TEV and TMEM, resent to the transform thread on load).
- Left out on purpose: decoded blocks (loading counts as a write to every
  code page), statistics, the renderer's EFB, host textures. Saving forgets
  the light-texture keys on the saving machine too, so both redraw them.
- The RTC now runs on emulated time from its power-on value (`hw::exi`),
  so it is the same on every machine in a session.
- `--save-state <f>:<file>`, `--load-state <file>`, `--hash-every <n>`
  (prints a 64-bit hash of RAM), `--dump-ram <f>:<file>`. Screenshot
  frames (`--shot`) are now field numbers, so they carry on after a load.
- **Check:** saved at field 6400 in 1-1 (88 MB uncompressed), loaded in a
  new process: RAM hashes match the run that never stopped at every 100
  fields to 7000, and screenshots at 6500 and 6990 are byte-identical.

**M4 (lockstep and joining): done for two machines.** `crates/frontend/src/net.rs`
(now `crates/netplay/src/net.rs`, shared with the Android app).
- `--host <port>` plays remote 1 and listens; `--join <host>:<port>`
  joins at any time. At its next field the host saves its machine and
  sends it with its NAND files (deflated); the joiner writes the files to
  `saves/net-join/nand`, boots, loads, and plays the next free remote from
  two fields later. Input delay: 2 fields once someone has joined, none
  for a solo host.
- Every 120 fields each machine sends a RAM hash; a mismatch stops with
  the field number. A joiner leaving switches its remote off at a field
  every machine agrees on; the host leaving ends the session.
- In a session nothing from the renderer reaches the game (`--no-feedback`,
  implied): EFB writebacks are dropped and peeks read zero. A full 1-1 run
  makes no EFB peeks, and writebacks are off by default, so the solo game
  does not change.
- **Checks** (two processes on 127.0.0.1, unpaced):
  - joined during boot (field 304, 15.8 MB, 0.5 s): hashes agree to 1984;
  - joined on the World 1 map (`--wait-join 5100`, 22.3 MB, 0.6 s to
    build): both went into 1-1 together; hashes agree at every 300 fields
    to 6600, and screenshots at 5400 (map) and 6790 (1-1) are
    byte-identical between host and joiner;
  - the host's hashes before the join equal a plain solo run's.

**M6 (camera per player): done** (2026-11-19/20). `crates/hle-os/src/camera.rs`.
- **The box.** Two hooks in `hle_os::SPECIAL`:
  - at `dBgGm_c::execute`'s first instruction (0x80154F60), every word the
    box wrote gets the game's value back, unless the `dBg_c` or its zone
    changed since (a zone set up again). The game's camera code also runs
    outside `execute` (the multiplayer zoom at 0x8007AC40, 0x80068620,
    0x80077060), so a first "only if unchanged" rule left the box's zoom in
    its state and the camera grew on it;
  - at its only `blr` (0x80156814), the box is written. It covers a window
    of the game camera's size around every player the camera follows, kept
    inside the zone, and is then grown about its centre to the camera's
    width:height. That way width, height and zoom agree, and the game draws
    it without stretching (a first version with free width and height was
    seen "super squished").
- **Words written.**
  - `dBg_c` (`*(r13 − 0x58B0)`): left/top +0x8FE88/+0x8FE8C, size
    +0x8FE78/+0x8FE7C, the copies at +0x900AC/+0x900B0, the zoom and its
    copies (+0x9000C, +0x90088, +0x9009C: base 408.7 ÷ box width), and
    +0x90028, the furthest zoom-out. Actors stay active within a screen of
    base ÷ that value around the camera's centre (`0x800B56E0`), so it is
    lowered until that screen covers the box.
  - `dBgParameter_c` (`*(r13 − 0x5880)`): left/top +0x38/+0x3C, size
    +0x40/+0x44, centre +0x48/+0x4C, and the copy at +0x60/+0x64.

  The game draws through the box's projection, and places its background
  layers for it, from these words. Writing only `dBgParameter_c` changed
  neither; leaving the zoom alone dropped tiles.
- **When the box is used.** On by default (`--game-camera` turns it off
  locally; always on online), and only if all of these hold:
  - two or more players the camera follows (`daPyMng_c::getActScrollInfo`,
    0x8005FC70: in the game per `0x80354E50[i]`, and actor +0x153C ≠ 1,
    the scroll mode a bubble has);
  - a course played normally (`*(r13 − 0x547C)` = 0; the title's demo is 2
    and has four players);
  - zone camera mode 0 (`dBg_c` +0x900FE);
  - no auto-scroll (+0x900C6), camera calculation on (+0x909CA), not
    locked (+0x90117).

  Otherwise guest RAM is exactly what the game wrote. Boss rooms,
  auto-scroll and the other camera modes keep the game's rules. The zone
  is +0x90030 (left), +0x90034 (right), +0x90038 (top) and +0x9003C
  (bottom), y up.
- **Bubbles must not be in the box.** A revival bubble is placed relative
  to the camera. With bubbles in the box, it spawned at the box's edge, the
  box grew to include it, and it ran away to x ≈ 5700.
- **The live camera.** In a multiplayer course `dBg_c`'s rectangle
  (+0x8FE88) is not where the camera is: it stayed at x 630 while the
  screen followed Mario to x 4400. `dBgParameter_c`'s rectangle is the live
  one, and it is what windows are placed against when there is no box.
  The box itself still unites `dBg_c`'s rectangle with the players'
  windows, which keeps the course start inside it. Built on the live
  camera instead, the second player was pushed and Mario dragged back:
  open issue 1 below.
- **Checks** (two players in 1-1 via Add/Drop Players; Mario runs the 1-1
  inputs and Luigi stands at the start):
  - with the game's camera, it zooms out and Mario is held back by the
    screen edge (and died);
  - with the box, Mario runs on and Luigi stays at x 748, never pushed or
    bubbled by the edge;
  - a Goomba near Luigi stays active and walks into him, so enemies near
    the far player run;
  - after that death, Luigi's revival bubble appears beside Mario and
    floats to him;
  - the hooks leave a solo run unchanged: the 1-1 script gives the same RAM
    hashes with and without them (every 100 fields to 6800). Note:
    `--save-state` makes the light-texture keys be forgotten, which changes
    the timing from then on, so references are recorded without it.

**Own game windows** (2026-11-20, as asked: "the multiplayer views on their
own character on their own game windows"; `gx::World`, `gx::backdrop`,
`frontend/src/play.rs`).
- **GX** no longer changes the projection while transforming. The
  transform half records the vertex ranges drawn through the game camera's
  projection, and how their clip space maps to the screen (`gx::World`).
  The camera hook sends the game camera (`gx::WorldCamera`: size, centre,
  normal size, whether it is the game's own) and every player's window
  (`gx::xf::View`: a normal-size window around the player, kept in the zone)
  with each frame. A window is an affine map of those ranges' clip
  positions (`World::apply`, tested against projecting through the window
  directly), so one frame can be shown in any number of windows.
- **The front end**:
  - the main window shows its player (this machine's online,
    `--view-player`, else player 1);
  - locally, each other player in a course gets a window of its own with
    its own renderer. When it opens, that renderer is given every live
    texture, since a renderer only receives a texture in the frame it is
    new;
  - closing a player's window closes only it;
  - `--shot` also saves `<name>-p<n>.png` for those windows.
- **Background layers** (world draws behind view-space z −10020) are not
  just cut from the box: the game scales them up with the box and places
  them for its centre and height, so they appeared enlarged in a player's
  window. `gx::backdrop` learns each layer (named by its depth) on the host
  from the frames drawn:
  - its scale is linear in the camera's width (1-1's far hills:
    0.502 + 0.00122 × width, so 1.107 at the normal 496);
  - divided by the zoom, its x translation is a constant minus a share of
    the camera's x, its parallax (13.8% for those hills; 1.0 for layers
    fixed in the world);
  - divided by the zoom, its y moves with the camera's height at a rate
    learned per height (median of recent estimates, from frames 16 units
    of height apart with the camera still vertically).

  In each window a layer is drawn at its normal scale and normal-height
  place, moved by its parallax share of the window's offset. Layers fixed
  in the world, or not learned yet, move like the course.
- **Checked:** in 1-1 with Mario running ahead and Luigi at the start, both
  windows show a normal-size background, positioned for each player, as
  the box grows to 2300 units. Solo hashes are unchanged.

**M5 (mid-level join): done** (2026-11-19). `crates/hle-os/src/join.rs`.
- **Requesting the join.** At the field a joiner's input starts
  (`Session::joining_at`), every machine calls `System::joins.request(slot)`.
  At the next end of `dBgGm_c::execute` in a course played normally
  (`*(r13 − 0x547C)` = 0; it is 2 in the title's demo), the slot is brought
  in:
  - it is marked in the game (`0x80354E50[slot]` = 1), given a character
    no one else plays (`0x80354E60`), and given the per-character "start in
    a bubble" flag (bit 4 of `0x80354E80[char]`, read by
    `daPyMng_c::isCreateBalloon`);
  - its `dRemoconMng_c::dConnect_c` (`*(*(r13 − 0x5658) + 4 + 4·slot)`) is
    marked allowed (+0x54 = 1). Otherwise the game disconnects a remote
    that connects in a course;
  - its remote pages the Wii once even though the game turns page scan off
    in courses (`Remote::force_page`).
- **The calls.** The CPU, at the `blr`, is sent into
  `daPyMng_c::create(slot, &pos, 0, 0)` (0x8005EEE0), in a stack frame of
  our own holding `pos` (`dActor_c::construct` keeps only a pointer to
  it). When that returns to the same `blr`, it is sent into
  `dAcPy_c::setBalloonInDamage` (0x80138E60) for the new actor. Then the
  flag, r1, r3 and LR are put back and `execute` returns as usual.
- **Why the second call.** `create` alone gives the course-start kind of
  bubble (`setBalloonInNextgoto`: demo "none" with argument 1, bubble type
  2), which never moves. The second call makes it a revival's bubble
  (demo "none" 0, type 0): the player waits below the zone (`pos`), then
  the bubble comes in from the screen edge and floats to the others.
- Pending joins and a call in flight are in the save state (layout
  `NSMBWst7`). A join on the map waits for the next course, and is dropped
  if the player is in the game by then (Add/Drop Players).
- **Checks** (host and joiner on 127.0.0.1, interpreter):
  - joined at the start of 1-1: RAM hashes agree every 100 fields;
  - the bubble comes in at field 6530 and floats to Mario;
  - Mario stomps the Goomba and hops into the bubble at 7820;
  - Luigi then runs and jumps on remote 2.
- **Shaking does not move a bubble faster.** A bubble pops when a player
  touches it.
- **Known gap:** the HUD has no lives counter for a player who joined in
  the middle of a course (it shows them from the next course).

**Other P9 checks (2026-11-20)** — all on branch `p9`, with the recompiled code regenerated for
the new hooks (9549 functions):
- **Solo 1-1** (`scripts/1-1.press`, 9700 fields, `--no-feedback`):
  recompiled and `--interpreter` runs give the same RAM hashes at all 98
  points and the same 13,194,609,027 instructions as P6's check. The
  flagpole is reached at the same place (x 6704.0 at field 8880), and the
  run is back on the map. Recompiled code ran 99.34% of instructions.
- **M2, paced:** the same run paced (59.94 fields a second, 512 slow
  fields) with `--no-feedback` gives the same hashes as unpaced at all 98
  points.
- **Online, mid-course join** (host and joiner on 127.0.0.1, recompiled):
  RAM hashes agree at all 19 points to field 8200. Luigi comes in by
  bubble, is popped when Mario hops into it, and runs on the joiner's
  remote. Each machine's window is centred on its own player, and no
  extra windows open online.
- **Online, joined on the map** through Add/Drop Players: hashes agree at
  all 45 points to field 10400 (open issue 2 is about the scripts).
- **Title demo:** its four players get no windows of their own (fixed after
  a first run opened three).
- The 4:3 strap screen (400 fields) is byte-identical to
  `docs/img/p3_strap.png`, and `--check` prints OK.
- `scripts/check.ps1` passes `cargo check` (run through the CPU-limited
  wrapper), doc-lint, source integrity and merge-ledger. `verify-ledger`
  needs the untracked `work/ghidra` exports, which a worktree does not
  have; `src/`, `ledger/` and `tools/` are unchanged from `main`.

**Merged into `main` (2026-11-22).** Notes on how P9 fits main's later work:
- **Ultrawide and 16:10.** The camera projection is recognised from the
  game's own projection registers (`Xf::game_projection`), before main's
  widening; the widening factor goes into `World.map`. The box is written
  on top of the widened stage width, so the two compose.
- **The main window** uses its player's view only while the box is active.
  Then the vertices are moved on the CPU and the frame is shown without
  main's GPU in-between frames. Otherwise the main window is drawn exactly
  as on main, in-between frames included. Player windows take the main
  window's picture shape and stretch.
- **Android** does not apply views: with two or more players there it shows
  the whole box.
- **Checks** (recompiled code regenerated, 12,805 functions):
  - Unit tests pass, and the Android release build compiles.
  - Solo 1-1: RAM hashes match main's at all 98 points on both engines.
  - 4p with `--game-camera`: RAM hashes match main's at all 111 points.
  - 4p with the box: recompiled and `--interpreter` agree at all 111 points.
  - Windowed: players 2–4 each get a window, 16:10 gives 1152×912 for every
    window, and an online host and joiner agree at all 18 shared hashes.
    The joiner's Luigi stayed in his bubble, so per-machine views were not
    exercised online in this run.

**Open issues and next steps:**
1. **The box is built around `dBg_c`'s stale rectangle** (see "The live
   camera" above). In a multiplayer course it keeps the course start inside
   the box, so the game draws a far wider area than needed. Building the
   box on `dBgParameter_c`'s live rectangle let the game push the second
   player and drag Mario back: some camera code after `dBgGm_c::execute`
   recomputes the camera before the players read it. Find that code (trace
   writes to `dBgParameter_c` +0x38 across a frame) and write the box after
   it.
2. **Scripted two-player runs do not reach the flagpole.** With the solo
   inputs on both remotes Luigi falls into the first pit; with Luigi idle,
   Mario's run (aligned to x 772 rather than 760 by starting 4 frames
   later) gets stuck at x ≈ 4440. That is the scripts, not the lockstep:
   host and joiner hashes agreed at all 45 points of such a run.
3. Background layers: a window opened mid-course draws not-yet-learned
   layers like the course (enlarged) until they have been seen at two
   widths. Vertical placement is extrapolated below the smallest box seen,
   so the 1-1 castle sits a little low when the players are far apart.
4. The HUD shows no lives counter for a player who joined mid-course.
5. A joiner who leaves mid-course leaves its player with a disconnected
   remote; the game's own handling of that (a pause) is untested online.
6. **Occasional nondeterminism with renderer feedback on.** One
   `--interpreter` boot run of 300 fields gave different RAM hashes from
   field 100; three reruns of the same binary matched. The likely source
   is EFB snapshots answering CPU peeks in timing order. Net sessions turn
   feedback off; comparisons should use `--no-feedback`.
7. **A player floating back in a bubble is not in their own window.**
   Bubbled players are not followed, so the box covers only the others and
   that player's window stays inside it. Seen in 1-1 at field 7000: Mario's
   bubble at x 1152 was just off the right edge of his window.


## 13. P5 status (2026-11-18)

Developed in a copy while the multiplayer session edited this folder, then
merged back (three-way, with `git merge-file`).

**Done:**
- **AX microcode on the host** (`crates/hw/src/ax.rs`, the newer AXWii
  command layout NSMBW uses, found by dumping its lists):
  - setup;
  - adding the last frame's surround into L/R;
  - processing the voice list;
  - aux A/B/C exchange with the effect callbacks;
  - compressor (ignored);
  - output (surround as `s32`, the stereo frame as right then left,
    big-endian);
  - Wii Remote speakers (silent).
- **Voices:**
  - ADPCM, PCM16 and PCM8 through an accelerator model;
  - at its end address the accelerator always moves to the loop address
    (with the loop predictor; streams keep their history), and a voice that
    does not loop then stops;
  - 4-point cubic SRC (`src_type` 0), linear (1) or none (2);
  - volume envelope, one-pole low-pass, Q14 biquad;
  - the twelve bus channels the mixer-control word selects (bits 0-4 main,
    16-20 aux A, 21-25 aux B, 26-30 aux C: L, R, L/R ramp, S, S ramp), with
    per-sample volume ramps, written back to the PB with the de-pop values.
- **Effects:**
  - the game's aux callbacks run again, and their output is mixed back;
  - `FxReverbHi::UpdateBuffer` runs natively (`crates/hle-os/src/reverb.rs`,
    ported from the recomp);
  - `NSMBW_AUXFX=off` skips both.
- **AI DMA:** each block plays from the address latched when it started;
  its samples go to `Dsp::audio` at 32 kHz.
- **Frontend** (`crates/frontend/src/audio.rs`, `cpal` 0.15):
  - the default output device, resampled linearly;
  - a 100 ms pre-buffer, at most 250 ms queued;
  - dropouts counted;
  - `--wav <file>` records what was played;
  - `--no-audio` turns output off;
  - unpaced runs are silent.
- **The "is sound playing?" hook is gone.** `SE_VOC_MA_PLAYER_DECIDE` is a
  sequence (`nw4r::snd::detail::SeqSound`) that waits for its note's voice.
  `AxVoice::IsPlayFinished` (0x80261E70) counts a voice finished when its
  current address, as the AX library copies it back to the CPU's `AXVPB`,
  lies in NW4R's zero buffer: the first 0x200 nibbles of `AxManager`'s
  zero buffer (`0x803FC810 + 4`). NW4R makes that buffer a one-shot's loop
  address. The accelerator used to leave a stopped voice at its end address,
  so the sequence never ended. Found by logging `isSndPlaying`'s results,
  naming the sound object's vtable, and comparing the DSP's and the CPU's
  PB copies in a `--dump-ram` image (`__AXPB` at `r13 - 0x5078` =
  0x8042A608; `AXVPB` array 0x80385E20, index at +0x18).

**Checks:**
- Unit tests:
  - a PCM16 voice reaches the left channel, then stops with its address at
    its loop address;
  - ADPCM header skipping.
- `scripts/1-1.press` reaches the flagpole and returns to the map with the
  hook removed, with effects on and with them off.
- The music's spectral peaks sit on exact notes (C4 261 Hz, G3 196, D3 147,
  C5 523), so decoding and pitch are right.
- With effects on, 1-1's sound differs by about 4% RMS from effects off;
  the title and map send nothing to the aux buses.
- Paced at 240 fps with sound and effects, the world map runs at 100.1%.
  Dropouts happen only at boot and scene loads, where the game itself runs
  below 100%.

| Run to 1-1's flagpole (unpaced) | Guest instructions | Host time |
|---|---|---|
| Effects off | 12.04 billion | 110 s |
| Effects interpreted | 16.19 billion | 134 s |
| Reverb native | 12.38 billion | 113 s |

**Still to do:**
1. P5's formal check: an A/B comparison against a Dolphin audio dump. Use
   `--wav` on our side; the recording has to come from Dolphin.
2. The delay effect (`AXFXDelayExpCallback`) is still interpreted: 2.5% of
   guest samples in the run to 1-1. Port it natively if a scene needs it.
3. Not modelled: initial time delay, the compressor, DPL2 output, Wii
   Remote speakers, and the polyphase coefficients (cubic interpolation
   instead).

## 14. P6 status (2026-11-18, first pass)

Ahead-of-time Rust, one function per guest function, as 2.2 planned (chosen
over a Cranelift JIT on 2026-11-18). The design is adapted to this port,
which runs the game's own OS: thread switches and interrupts happen at any
instruction through guest exceptions, and save states and online lockstep
need the whole machine in `Cpu` and `Mem` at every slice end.

**Pieces:**
- `crates/ppc-recomp` (the generator) reads three inputs:
  - a RAM image taken after the RELs are linked (`--dump-ram`);
  - the recomp project's `projects/nsmbw/MAP.txt` for function starts (the
    same build; the RELs load at its addresses here too);
  - a code profile (`--code-profile`, every address an interpreter block
    started at).

  It generates every function the profile touches into
  `crates/game-recomp/gen/`.
- `crates/game-recomp` holds the function table and the hook list. Its
  16 shard crates (`shards/s00`..`s15`) are contiguous address ranges that
  cargo builds in parallel. Build scripts write empty stubs when nothing is
  generated, so the port builds without them and interprets everything.
- `guest_cpu::recomp` is the runtime: `Rt` (entry table, code checks,
  budget), `call`, `call_index`, `call_indirect` and `tail`.
- `hle_os::System::run_fast` is the dispatcher.

**How generated code runs:**
- Every instruction calls the interpreter's own handler with a constant
  word:
  - `guest_cpu::fast` handlers are always inlined;
  - `interp::op_main` (the body of `execute`) is always inlined;
  - the other groups are `#[inline]`.

  The two engines therefore share one definition of each instruction.
  Branches, calls and returns are native code.
- A function can be entered at any of its block starts (a `match` on `pc`).
  Blocks are emitted as nested labeled blocks in groups of 128, so a jump
  forward is a plain `break`; loops go back through the `match`.
- A call is a Rust call, after which the caller continues only if `pc` is
  its return address. Anything else unwinds to the dispatcher, with nothing
  lost: guest state is all in `Cpu`/`Mem`. This covers thread switches,
  hooks, unknown jumps, an interrupt and the end of a field. Calls deeper
  than 400 unwind too.
- After every branch, generated code sets `pc` to the destination (and
  `lr` first, for linking forms) and checks the slice budget (`slice`). A
  spent slice ends right there through `Rt`'s slice-end callback
  (`hle_os::Slices::end_slice`: advance the hardware, deliver interrupts).
  The code carries on natively unless an interrupt was taken or the field
  is over.
- `mftb` and `mfspr`/`mtspr` of DEC or TB see the exact cycle count.
- Generated code stops before `sc` and `rfi`, which the interpreter runs
  (`mtmsr` too until the second pass, which runs it in generated code and
  ends its block there). With the FPU off, a block with FP instructions is
  left to the interpreter.
- Generated code never runs through a hook address (`hle_os::SPECIAL`). The
  generated list must match it, or the code is not used. The game menus'
  Settings buttons (`hle_os::menu_settings`) added 17 hooks, so code
  generated before them must be generated again.
- **Code checks:** guest memory counts writes to code pages (`code_epoch`).
  A function checks one number on entry; when it changed, it compares its
  pages' write generations, and if those changed, its words. A function
  whose code changed is interpreted until the code matches again (REL
  loading, patches).

**The slice rule (both engines):** a slice ends at the first instruction
after a branch (`guest_cpu::is_branch`: `b`, `bc`, `bclr`, `bcctr`, taken or
not) once `SLICE` (500) cycles have passed, or when the scheduler goes idle.
- The interpreter's blocks end at branches, so `System::run_field` checks
  after each block that ended on one (`run_block` reports it).
- Generated code checks after each of its branches, so it never has to stop
  mid-block, and a slice end does not unwind it.
- `System::run_field(limit)` replaces `run_fast`: it runs until the field
  ends (a VI retrace) or `limit`. The stop is decided at a slice end in
  `Slices`, which the dispatcher and generated code share.
- `--profile-guest` samples the PC at each slice end there.
- `run_slice` (`--boot`'s per-instruction path) still runs exactly `n`
  instructions.

This replaced a first version in which slices were exactly `SLICE`
instructions: generated code then stopped before any block that did not
fit, and unwound to the dispatcher at every slice end. Timing changed with
the rule. 1-1 still reaches the flagpole at the same positions (x 6704.0 at
frame 8880, course clear at 9150), with the script unchanged.

**Lockstep check:** `--hash-every 100` over the whole 1-1 script (9700
frames). Recompiled (99.3% of instructions) and `--interpreter` runs give
identical RAM hashes at all 98 points and the same instruction count
(13,194,609,027). This is stronger than per-function lockstep: any
difference in any executed function would show up in memory. (With the
first slice rule, both also matched: 13,194,504,867 instructions.)

**Speed** (1-1 script, unpaced, no V-Sync; host time in `run_field` net of
waiting for the GX thread):

| Step | Recompiled | Interpreter |
|---|---|---|
| First build (one crate, `pc` dispatch per block) | 115.5 s total | 168 s total |
| Group handlers inlinable, 16 shards | 89.8 s total | |
| Thin LTO, step at slice edges | 87.6 s net | 138.7 s net |
| Nested labeled blocks | 77.9 s net | |
| Leaner RAM fast path, inlined FP conversions | 74.1 s net | |
| Slices end after branches, in place (no unwinding) | **65.7 s net** (83.0 s total) | 137.7 s net (139.2 s total) |

Recompiled code is now about 2.1× faster than the interpreter on the game
thread. Waiting for the GX thread grew to 17.3 s of the 83.0 s, so the GX
threads are becoming the limit in heavy scenes. Profile of the game thread
at 87.6 s, before slices ended in place:
- generated code 41.7 s;
- the dispatcher 8.4 s (table lookups that miss the cache);
- generic handlers still out of line 7.7 s (since inlined);
- AX mixing and reverb 2.6 s;
- the GX scanner 1.5 s.

**Build time:**

| Setup | Full build |
|---|---|
| One crate, fat LTO | 50 min |
| One crate, thin LTO | 46 min |
| 16 shards, fat LTO | 25 min (21 of them in the fat-LTO link) |
| 16 shards, thin LTO | 4 m 16 s |

The release profile now uses thin LTO.

**Regenerating:**

```
nsmbw-port --unpaced --press-file scripts/1-1.press --frames 9700 --code-profile profile.txt --dump-ram 9690:ram.bin
cargo run --release -p ppc-recomp -- --ram ram.bin --map MAP.txt --profile profile.txt
cargo build --release -p frontend
```

From Git Bash, set `MSYS_NO_PATHCONV=1` for `--dump-ram` with a drive
path. `--interpreter` turns generated code off. The exit report prints the
share of instructions run by generated code and the time spent waiting for
the GX thread. The generated code comes from the user's disc, so it is not
part of the source tree. It names no calling convention (each function is
written inside `guest_cpu::guest_fn!`, which adds the target's), so one
`gen/` builds for Windows and for Android (16).

**Still to do:**
1. **Cheaper memory accesses:** a store is still about 20 host instructions
   (page table, code-page flags, reloads of `Mem`'s fields after each
   store).
2. **Coverage:** profile more of the game (other worlds, menus, bosses) so
   the 0.7% interpreted stays small, P7 included.
3. **P6's check in 4-player 1-1** (60 fps with headroom) needs a
   4-player script; single-player 1-1 was already full speed.
4. **Translator optimisations** from 11.7 (register residency, leaf
   inlining, GQR hoisting).
5. **The GX threads** (vertex loading, transform) now hold up the game
   thread for about a fifth of its time in the 1-1 script: the vertex
   transform on the GPU (11.6) is the next step there.

### Checked blocks for direct Rust calls (2026-12-30)

The direct path can compile the instructions still reached after the Rust
hooks run. It keeps the normal hook, thread and interrupt checks between
blocks. It works with nested calls and the optional native memcpy path.
The earlier whole-function dispatcher stays off during these runs, including
when the launcher passes `--interpreter`. Without the switches below, the
launcher and the whole-function dispatcher keep their previous behavior.

Use a private directory for profiles. They contain instruction words from
your own game. Keep profiles, generated code and builds containing that code
local. Use the same game revision, initial saves, launch options and inputs
for recording and replay. These examples use the E1 revision and a shell
with `GAME` pointing at the extracted disc. Start in the repository root.

```sh
export NSMBW_RUST_BODIES=direct NSMBW_RUST_BODIES_NEST=1
recording=$(mktemp -d)
cargo build --release -p frontend -p ppc-recomp
NSMBW_DIRECT_PROFILE="$recording/run.ppc-direct" target/release/nsmbw-port \
  --game "$GAME" --no-audio --headless --unpaced --press-file scripts/1-1.press \
  --frames 9700 --hash-every 100 --hash-gx > "$recording/run.log" 2>&1
python3 -B tools/direct_profile.py --log "$recording/run.log" --pcs "$recording/run.ppc-direct"
target/release/ppc-recomp --version E1 --direct-profile "$recording/run.ppc-direct"
cargo build --release -p frontend
# Restore the same starting saves before replaying.
NSMBW_DIRECT_SDK=1 NSMBW_NO_INTERPRETER=1 target/release/nsmbw-port \
  --game "$GAME" --no-audio --headless --unpaced --press-file scripts/1-1.press \
  --frames 9700 --hash-every 100 --hash-gx
```

- `NSMBW_DIRECT_PROFILE` creates a new file and records only interpreted
  instructions. Each row contains the starting PC, execution count and
  sequential instruction words. Single steps and changed words at the same
  PC have their own rows. A fault counts only the completed prefix.
- `tools/direct_profile.py` ranks E1 functions and, with `--pcs`, individual
  addresses. Visits count starts of blocks and single steps. Retired counts
  include every instruction in those visits. The report uses the runtime
  REL text bases from `--log` or assumes the name table's bases if omitted.
  Combine only recordings with the same layout. Inferred ranges and unknown
  addresses are labeled. Use `--format json --limit 0` for all entries.
- Repeat `--direct-profile` to merge several runs of the same version.
  `--max` selects the blocks covering the most executed instructions.
  Regeneration replaces the direct set in `crates/game-recomp/gen/direct/`.
  Include previous profiles when adding new coverage.
- `NSMBW_DIRECT_AOT=1` uses compiled blocks where the PC, words and block
  length match. A write to a code page or a new hook forces a fresh check.
  With `NSMBW_DIRECT_PROFILE` set as well, this records the remaining gaps.
- `NSMBW_DIRECT_SDK=1` selects native E1 handlers even on builds with
  no generated direct tables. On a build without tables, set this switch
  during recording to collect just the remaining instructions. Keep a
  full recording for the SDK differential tests. If a table contains the
  same PC and length, only the exact recorded words can run. Otherwise
  the SDK selector checks the live decoded block. Code and hook changes
  invalidate the binding. Single steps retain their exception checks.
  The standard and four-player 1-1 profiles match 11,656 and 11,828
  blocks across physical exception vectors, BAT setup, audio, member
  dispatch, copies and integer division,
  streaming LZ headers and tokens, matrix and vector math, ESP requests,
  heap registration, lookup, splitting and recycling,
  expandable and frame heap allocation, allocator descriptors, lists,
  mutexes, CPU and FPU contexts, GKI critical sections,
  buffer pools, message queues, timer lists, alarms, interrupt dispatch, controller
  management, reset, initialization, link events, connection setup,
  command transmission, speaker commands, calibration, user reports,
  controller rings, status decoding, report comparisons, recalibration,
  channel selection, HID input, button filtering, KPAD reads,
  initialization, sampling, events, wireless setup, device registration,
  list promotion, stack callbacks and HID queue reports,
  callee-saved register transfers,
  wait queue wakeups, ready list selection, AX voice parameter
  synchronization and service, AX auxiliary banks, frame callbacks,
  command list construction, output initialization, remote cursors,
  studio channels, voice pools and priority lists, DSP task setup,
  mailbox transfers and interrupt handling,
  USB trace frames, host transport, Bluetooth task and event dispatch,
  device management, HID host slots, requests and reports,
  ACL link setup, policy and remote feature callbacks, device setup,
  Bluetooth controller reset, device records, HCI buffer and version replies,
  feature masks, vendor commands, events, discovery and scan settings,
  remote names, power mode requests, synchronous links and service records,
  connection requests, service access and device procedure callbacks,
  HCI event dispatch, command queues, controller replies, command
  construction, HID device and channel setup, configuration and reports,
  L2CAP registration, channel state transitions, link events, packet
  scheduling, ACL receive and signaling commands, peer configuration,
  RFCOMM registration, service discovery, service class lists, GAP setup,
  transfers and completion, IPC initialization, replies, interrupts,
  submission, vectors, IOS file/ioctl/ioctlv requests, IOS heap
  management, IPC profiling, ISFS, sound manager/playback/scene helpers,
  AI/AX/PPC/OS initialization, OS cache/context/alarm/font, OS interrupt
  dispatch/masking, REL relocation, OS module linking, message queues,
  memory protection, mutexes, reset/SRAM, OS ROM/RTC/STM, thread
  scheduling, play-record/CRC32, EXI, SI, DBPrintf, EGG
  screen/StateGX/archive/audio/effect helpers, MSL/C++ runtime, I/O,
  formatting and trig, and NW4R utility/font/stream/G3D/sound manager/AX
  voice and mix helpers, sequence and stream players, layout, EGG heap,
  controller, display and drawing helpers, system clocks,
  DVD files, queues, drive state and low-level commands, GX initialization,
  vertex descriptors, formats, command buffers, texture coordinates,
  pixel engine, dirty state, display copy, lighting, texture dimensions,
  texture objects, texture cache regions, indirect matrices, texture
  blending, stage routing, fog, pixel settings, display lists, sphere
  strips, projections, matrix uploads, viewport, metrics, VI retrace,
  initialization, framebuffer setup, display configuration, flush,
  TV status, video encoder transfers, NAND and configuration.
  Input parsing writes the active half of the double buffer. Readers
  sample the other half. Each queued command copies all 48 bytes,
  including unwritten padding, and reloads its slot after the clear
  call. Accelerometer reports check the calibration pointer after
  accounting for any overlap with the preceding flag store.
  Wireless setup links ten main records in ascending order and six
  extra records in descending order. The handle clear can resume at
  the last halfword of a slot. Validate only the stores still due
  at that entry. Read the request channel between the first two
  halfword stores because the channel can alias the output via a mirror.
  Wireless commands use little-endian headers inside big-endian RAM.
  A device promotion reloads the list head after updating the forward
  link. Resolve overlapping stores before committing any link changes
  so a bad final pointer leaves the operation safe to retry.
  GKI queues store payload addresses at both ends but link the
  eight-byte headers internally. A dequeue clears the link before
  returning ownership. Timer tails record a delay relative to the
  previous tail while the list keeps the total delay.
  Host USB payloads start on the first 32-byte boundary after the
  eight-byte header. Keep the full transfer length when storing its
  low half in the header. Bluetooth task configuration must account
  for the task byte overlapping the pointer to the trace setting.
  The HID host stores sixteen device slots and a reverse handle map.
  A slot reset can resume after the first byte of the third slot.
  On input, resolve the event pointer as it will appear after saving
  the stack pointer and return address. Validate the derived reads
  before writing the frame, then read report fields after the stores.
  A HID state change can overwrite the action byte before dispatch.
  Read that byte after publishing the new state. ACL completion reports
  use little-endian handles while the slot stores a big-endian handle.
  Copy the eight feature bytes in forward order, reading each byte
  after earlier writes in case the buffers overlap.
  For a new Bluetooth device, store the handle before reading the next
  device ID, then publish both IDs before restoring the stack frame.
  For HCI buffer replies, publish the size before reading the count
  and store the limit afterwards. Version replies preserve the two
  padding bytes between the one-byte and two-byte fields.
  On a local feature reply, publish the state before copying the
  eight feature bytes. Read the callback owner after saving the vendor
  completion frame. Event payload reversal leaves one byte in r0 at
  each 32-instruction boundary. Preserve both the scratch bytes and
  that register across returns to the dispatcher.
  Remote name transfers return to the dispatcher after each group of
  eight bytes. For power ranges, load both halfwords before writing
  either, then read the next pair after the stores. Callback registration
  uses the same order with pairs of words. This matters when two
  guest addresses refer to overlapping physical memory.
  Read the service flags after publishing the device's service pointer.
  The device handle comparison updates CR1 while CR0 remains live.
  Return to the dispatcher after invoking a completion callback and
  clear the callback pointer only in the subsequent block.
  HCI dispatch reads the packet offset after storing the stack frame.
  Predict each offset byte using physical RAM identity before committing
  the frame so an invalid derived address leaves it untouched. On a
  command reply, publish credits before reading the little-endian
  opcode, including when the two fields overlap through a RAM mirror.
  HCI commands use a big-endian buffer length and little-endian
  opcode. Read reversed device addresses one byte at a time after
  writing the header, as the two can overlap. When accepting a HID
  connection, clear the MTU before reading the channel and update
  the state afterwards. Publish a new slot number last.
  HID configuration callbacks reload the function address after
  publishing both state bytes. On transmit, use the decremented
  16-bit offset for the header address even when it wraps to 65535.
  The length store precedes the channel busy flag read.
  L2CAP builds the outgoing handle one byte at a time. The low byte
  can overwrite part of the link pointer and redirect the high byte
  read. Resolve both reads against the pending length, offset and low
  byte stores before committing anything. Check physical overlap across
  RAM mirrors. A bad second address must leave the original frame intact.
  Reload the global credit count after clearing the link load, including
  when those fields alias. On receive, read the ACL length before advancing
  the buffer offset and the channel header afterwards. The channel free
  list spans two dispatch steps. Keep the live links between them.
  For outbound configuration, resolve the link owner as it will appear
  after the stack saves, then validate its identifier before writing
  the frame. Service discovery copies each UUID as two pairs of words
  and a final word. Reload the used capacity after publishing an
  attribute pointer because the fields can overlap.
  IPC register helpers validate the index before touching the hardware
  bus, and interrupt acknowledgement validates the credit slot before
  clearing the IRQ register. IOS file, ioctl and ioctlv initialization
  reloads the request pointer after storing callback fields and validates
  all destination addresses before committing so late faults remain
  retryable. IOS heap creation, splitting, allocation and coalescing
  pre-simulate overlapping tag/head/list stores across mirrors before
  mutating guest RAM. IPC profiling and ISFS preserve interleaved store
  ordering and CR1/XER[SO] flags.
  Matrix operations keep the CPU's paired load and store checks. They
  read later rows after any earlier stores that can overlap those rows.
  Rotation restores the low lane from the saved double and the high
  lane from the truncated single. ESP output handlers predict the saved
  stack pointer after overlapping writes and validate its return slots
  before publishing either word. CX headers retain the partially decoded
  size and input count across calls.
  Each serial wait keeps its separate time samples. The encoder
  rereads the output port after switching direction. Gamma and format
  transfers retain the order of reads and writes when a source overlaps
  the outgoing packet. A flush merges the two pending
  words into the shadow mask and clears each source bit only after
  copying its halfword. Framebuffer pointers are shifted in order
  because different slots may alias. VI acknowledges an asserted
  field before sampling the next status register. Each upload reads the
  current shadow halfword and calls the shift helper before clearing
  the selected bit. The pre-retrace callback swap preserves both
  interrupt calls and reloads the slot after saving the frame.
  Paired matrix stores send the second lane four bytes
  after the first. Normal matrices skip the translation column and send
  the last component of each row as a scalar. Integer quantization
  defers before the first command. Viewport submission keeps the
  boundary between the first and last three coefficients.
  The color combiner reloads its alpha input after the color store in
  case the two addresses alias. Fog comparisons preserve FPSCR when an
  integer test replaces CR0. The frame restores the high lane of f31
  from a single and the low lane from a double.
  A preloaded texture upload starts with the command byte
  in one block and emits the payload in the next. Matrix uploads round
  products to single precision before conversion to integer fields.
  Display copy submission preserves the boundary
  between the command byte and its separately loaded control word.
  The Y scale frame stores four integer registers at offsets 32 through
  44, followed by four double and paired-single slots starting at 48.
  Integer quantization stays on the compiled path. Dirty state submission
  checks both coordinate words before the first command and reloads
  each value after writing its header when the port can alias RAM.
  Pixel engine operations allow only the expected device window or a
  checked RAM mirror. Interrupt callbacks keep their own dispatch boundaries.
  GX setup snapshots buffer bounds and texture regions, keeps the matrix
  and color slots visible to subsequent calls and preserves both lanes
  of each floating-point register across display mode conversions.
  FIFO setup validates RAM and device windows before the first write.
  A possible redirect of a later register pointer through a RAM alias
  sends the block back to compiled code before any side effect.
  CPU and GPU cursors synchronize only when linked. The getter reloads
  each pair of words after the preceding stores. Format getters reread the packed
  word after each output store because the output can alias the input.
  Texture coordinate four keeps its count and type in VAT B and its
  fractional bits in VAT C. File lookup reads the directory subtree limit and
  name table for the current component. Reads track the destination
  in bytes and the disc position in words. Four native FIFOs track
  waiting DVD commands by priority. Before use, check both sentinel
  links and recheck the successor on removal. If guest code replaces
  a link, the ordered RAM path can continue without walking the chain.
  DVD commands use a
  separate cursor from their completion contexts. Read requests check
  the tag, length and offset destinations before writing, including
  changes to the command pointer or index through mirrored RAM. IOS
  receives the final command address. Completion releases the slot
  after the callback returns.
  NAND paths stay in guest RAM. File callbacks
  check how each pending store affects the next file pointer, including
  through RAM mirrors, before changing memory. Error conversion copies
  one pair at a time and preserves loop and reporting boundaries.
  Configuration reloads read the current slot at
  each callback. Parsing validates the offset table before publishing
  the reverse directory. Item headers and copy arguments are local to
  a block. The guest stack holds the descriptor across calls.
  AX service reads and writes one field at a time
  through live CPU and DSP pointers. A write can change the next
  source through a RAM mirror. At `0x801A26DC`, AX stages seven halfwords
  in order and reads the clear pointer with those changes applied.
  It commits the fields and clears 16 words only if the full 64-byte
  destination is in RAM. Failure leaves the block safe to retry. Each copy call
  still returns to dispatch. AX snapshots the auxiliary bank indices
  and four ring routes for the current block. It reloads the callback
  after cache invalidation and the buffer pointer after the callback.
  The dirty-bank exit stops at the block limit before the return.
  AX checks each command destination before the first store. An output
  overlapping the cursor through either RAM alias stays on the generated
  path. The route command pauses after the third address's high half.
  The next block publishes the pending cursor and reads the low half
  from live RAM. Output clearing retires one loop iteration at a time.
  AX processes each studio channel separately. The eight remote channels
  use alternating slots in two groups of four. Pool initialization samples
  the three adjusted addresses before writing a voice and rereads the
  count afterwards because the record can alias that field. Priority
  changes snapshot the list ends and node links in their respective
  blocks. Interrupt calls and free-list updates remain separate.
  USB samples its logging flag before
  saving arguments, even with logging disabled. The floating-point
  save and reporting paths remain separate. USB request records own
  the vector addresses and lengths for one block. Control setup uses
  little-endian halfwords while the vector table keeps full big-endian
  lengths. Completion reloads buffer addresses and counts after calls.
  It rereads the callback after tracing and samples the argument at
  the indirect call. The clock
  helpers read the offset after disabling interrupts and return to
  the dispatcher before restoring them. Time-base samples account
  for the tick phase of each read. A rollover returns to the poll
  boundary before retrying. Recording or replaying timer values
  leaves those reads to the original CPU handlers. The ring size is read
  after the output store. WPAD captures a signed pair for each comparison
  and reads the last sample time and bus clock together when computing
  elapsed time. It reloads the period after storing the counter because
  the two fields can share RAM. The controller manager takes a fresh
  signed cursor and payload address for each fetch or clear. It owns
  the 48-byte message during a transfer and reloads the controller
  slot between the first two destination stores. Copies and callbacks
  run separately. Speaker control captures all twelve command words
  after filling the live fields, including the untouched stack bytes.
  It reads the sampling mode when preparing the register write and
  rechecks the signed queue head and base after clearing the slot.
  Connection setup shares those queue operations and captures each
  48-byte command after reloading the register and length from the stack.
  Sending captures the command word and unsigned length before the
  interrupt lock. It reads the callback after marking the payload because
  the two addresses can alias. Deadline stores write the low word first
  and retain the carry from the high word.
  Controller reset preserves the connection callback, stops at both
  clock reads and reloads each ring's address and capacity after locking.
  Initialization sets bit 8 of the fixed emulated device word at
  0xCD0000C0 using one guest bus read and one write. Controller records
  and queue destinations must still be in RAM. The recorded link path
  attaches a device and stages the register request after both payload
  copies. These recordings do not verify the disconnect path.
  WPAD register replies and sensor corners are owned within a block.
  The next block reloads the register address after a read callback.
  Calibration retains the individual checksum loops and math calls.
  Floating-point operations require an available FPU. Integer-quantized
  frame transfers and stack writes that could redirect the controller
  table lookup stay on the compiled path, including mirrored addresses.
  WPAD status decoding rereads packet bytes between stores because the
  packet can overlap the control record. KPAD keeps 16 inline slots
  per channel. Extra slots come from the current channel's external
  bank. Publication reads capacity again after the report and format
  calls, once the report ID and head have been written. A saved ring
  snapshot only describes the block that captured it.
  Heap lookup checks the inclusive lower bound before loading the
  exclusive upper bound. Each child lookup, list advance and mutex
  call returns to the dispatcher. Splitting requires a 16-byte header
  and four payload bytes. Recycling can retain a header alone. The
  Rust helpers validate RAM before stores and reload links in guest
  order when a stack or list write could overlap the next field.
  Resizing rereads the old size after locking. Frame state writes
  capture the back cursor and previous state after earlier stores.
  List append reads the count after writing the links. If a new link
  could overwrite the tail pointer or link offset before the next
  store, the compiled block handles the entire append step.
  DSP mailbox checks read only the high half. A receive consumes the
  message on the low read, and a send delivers it on the low write.
  Each half uses the guest bus in order. Initialization reads the
  control register again after its first write. Task fields are
  reloaded across polls. The interrupt handler checks the stack before
  acknowledging the device and returns to dispatch at each callback.
  IPC submission and interrupt delivery share a Rust request ring.
  Each access checks all four header words and the current head slot
  for external changes. Slot and header stores still reach RAM in
  order. Interrupt, wait, profiling and device calls remain separate.
  Vector preparation reloads
  the table after cache service and reads the count after storing
  each pointer. Reply handling reloads the vector table after adjusting
  each entry, even when that write overlaps the pointer. The thread
  scheduler returns to the dispatcher at each idle poll, interrupt
  transition, switch callback and context transfer. AX rereads the
  voice count and table addresses at each cache call. Member
  arguments are staged in guest order, including when frames overlap.
  Each callback runs separately and may suspend. Register transfers
  check every instruction field through the return. The profiles use 26 of
  the 28 supported save and restore entries. Watched frames still
  receive one notification per store in guest order. Each 16-byte
  or 32-byte copy reads the entire group before writing any of it,
  even when the source and destination overlap through RAM mirrors.
  The 32-byte path requires an available FPU and transfers raw bits.
  Paired context transfers with integer quantization still use the
  compiled path. Restoring scalar doubles preserves each second lane.
  The accounted cooperative context loader owns its checked register
  values and only needs the final return instruction from shadow RAM.
  In direct mode, each block reads its inputs again. The helpers
  read live big-endian fields at each call. Mutex, context, mailbox,
  GKI buffer, ACL queue, alarm and controller records only live for
  one block. A scheduler call or interrupt can change their contents
  before the next read. Nineteen alarm variants still use generated code.
  A failed RAM check uses the exact compiled implementation if present.
  With no such entry, strict mode stops and normal mode interprets.
  The CPU still polls at the same boundaries.
  Include physical PCs in coverage reports. The low-memory exception
  vectors and real-mode mapping code run below the virtual SDK range.
  The exception frame owns its saved arguments and control registers.
  Reload the current-context pointer after the ordered saves. Each
  dispatch or translation barrier reads the live registers again.
  E1 OS message transfers share the Rust `MessageQueue` FIFO across
  blocks in a native session. The key is the physical address of the
  queue, so cached and uncached pointers refer to the same FIFO.
  Compare the descriptor and next readable word before transferring.
  Reimport after an external edit or a state load, including raw writes
  that bypass page watches. Reinitializing a queue discards its record.
  The scheduler still handles wakeups in the next block. Publish the
  original slot and cursor writes for other readers and save states.
  Overlapping ranges, changed send registers and queues beyond the
  host limits (256 queues, 4,096 words each) use the scalar RAM path.
  A failed memory check must leave both RAM and the FIFO untouched.
  The NW4R and EGG handlers in `0x80263768..0x802D0000` cover the union
  of both profiles, including 15 blocks unique to standard and 59 unique
  to four-player. Keep dispatch records, mix levels, saved floats and
  vertices local to each block. Resolve pending field writes by physical
  RAM offset so a read through a mirror sees earlier edits. Delay FIFO
  writes until all input fields are readable. Only multi-instruction
  blocks are eligible for this selector.
  The `native_sdk`, `compiled` and `interpreted` counters are
  disjoint and measure instructions, including those in nested calls.
  Set `NSMBW_TEST_DIRECT_PROFILE` to the full recording when running
  `cargo test -p hle-os --lib direct_sdk` to compare these blocks with
  single steps on synthetic inputs.
- `NSMBW_NO_INTERPRETER=1` enables compiled dispatch and stops before
  interpreting the first missing block or single step. The run reports its
  PC even if a nested caller catches the error. A clean replay establishes
  coverage of that input only. The compiled code still models CPU registers,
  guest memory and device timing.
- The standalone `--boot` diagnostic also honors the switches. It observes
  each instruction separately, so record it separately if you want to run it
  in strict mode. A longer compiled block cannot replace a single step.

### Second pass: engine speed and the build-test loop (2026-11-19)

Work in its own worktree (branch `claude/engine-speed-aa0f93`), under the
user's rule of at most 4 of the 16 hardware threads. Every change below
passed the 1-1 hash script (98 points, recompiled and `--interpreter`,
13,194,609,027 instructions) before it was committed.

**The last first-pass commit's untested changes** (flat guest memory,
`fast::Raw` accesses for r1/r2/r13-relative D-form loads and stores, the
always-inlined FP conversions, `recomp::at` without the CPU): verified.
Recompiled and interpreter runs match at all 98 points with the same
instruction count. (An interpreter run made in the shared checkout just
before diverged from field 100 on, with 14.0 billion instructions; it did
not reproduce here and was most likely another session's settings or
saves at the time.)

**Measuring on a shared machine.** Other sessions build and run the port
at the same time, and wall time moved by up to 25% between identical
runs. Three tools came out of that:
- the exit report also prints the game thread's own CPU time
  (`GetThreadTimes`) and the wait for the GX thread's output at the end
  of each field, which `run_field`'s timer leaves out (about 0.5-1 s);
- `--headless` (with `--frames`) runs the game thread without a window or
  renderer and stops after the same fields a windowed run gets through
  (9701 for `--frames 9700`), so its hashes and instruction count compare
  directly; it needs no Vulkan (the console session lost its Vulkan
  driver for a while during this work) and takes no host input;
- a benchmark from a save state at field 6000 (just before 1-1) over 2000
  fields, run alternately with the two builds being compared, best of
  three. Saving a state resets the light-texture keys, so runs from a
  state are deterministic but leave the continuous run's hashes after the
  state's field; they compare builds with each other, not with the
  reference.

**Build times** (4 jobs, this PC, other sessions building too):

| Build | Time |
|---|---|
| Full release build, dependencies included | 12 m 51 s |
| of which the 16 shards | 70-113 s each, about 5.7 min in all |
| of which the final thin-LTO link (`frontend`) | 6 m 21 s |
| Release after a frontend-only change | 5 m 59 s |
| Without cross-crate LTO, after a frontend change | 16 s |
| Without cross-crate LTO, after an hle-os change | 20 s |

Thin LTO re-optimises every module of the generated code at the final link,
so any change at all costs about 6 minutes; the shards themselves never
rebuild for changes outside guest-cpu and guest-mem. Without cross-crate
LTO the port runs about a third slower (game thread 108.7 s of CPU time
against 80.7 s), so the release profile keeps it, and a new `quick`
profile (release without cross-crate LTO, `target/quick`) serves checks,
whose results do not depend on optimisation.

**Profile of the game thread** (release build, xperf at 1 kHz, 79 s of
CPU time): generated code 58%; the dispatcher (`run_field`) 8.9%, mostly
cache misses in the entry table (the page of `Rt::table`, then `fns`);
gather-pipe writes through `Mmio::write` 2.3%; the reverb HLE 2.0%; AX
mixing 1.7%; `Rt::enter_slow` 1.6%; ntdll 6% and the C runtime 4% (callers
to be found). In generated code, prologue pushes alone took 7% of its
samples: each call saved 8 general registers and xmm6..xmm15 (LLVM keeps
float constants there) under the Windows calling convention, and every
call went through a binary search of the function's `match` on `pc`. The
code is large: 80 MB of `.text` for 534K guest instructions, about 150
bytes each. `psq_l`/`psq_st` called `powi` for the GQR scale even for float
data. The GX decode thread (54 s of CPU) spends 33% in `Layout::read`,
11% in `Gpu::run`, 7% each in `Layout::new` (twice per draw) and texture
lookups (hashing every texture used, once per field), 5% reading arrays
through a virtual call per attribute, and 13% in the kernel; the transform
thread (35 s) is 74% `Xf::transform`.

**Changes:**

1. **Generated functions use the `sysv64` calling convention** (`GuestFn`;
   written by the `guest_fn!` macro since 16): no callee-saved vector
   registers, two fewer saved general ones, and the 16-byte result in
   registers. A call entered at
   the function's start skips its `match`. Stack and small-data accesses
   cannot fail (`Mem::raw_read_u32` and co. return values; without the
   flat mapping the checked fallback is out of line and panics on no
   RAM), so they carry no error path. The binary shrank from 86 to 65 MB.
   Benchmark (game-thread CPU, best of three): 22.86 s against 23.75 s.
2. **Exact GQR scales, an entry cache, code tracking by line.** `psq_l`/
   `psq_st` build 2^n from its bits instead of calling `powi`. `Rt::lookup`
   goes through a direct-mapped cache of 8192 entries. Memory marks code
   per 32-byte line as well as per page, and a write to a code page that
   touches no code line (the OS globals beside the exception vectors)
   leaves its generation alone. Dispatcher 8.9% -> 6.9% of the game
   thread (plus 0.8% of cache misses), `Rt::enter_slow` 1.6% -> gone;
   benchmark 13.17 s against 13.53 s (a quieter machine by then).
3. **Allocation churn in the GX FIFO path** (about 7% of the game thread,
   found with stack sampling): the scanner allocated twice per 32-byte
   gather-pipe burst, display lists were copied before scanning, and
   `Hw::flush_gather` took a new burst vector every slice. On the decode
   thread, each VAT's vertex layout is now kept until the next CP load,
   and indexed arrays are looked up once per draw instead of through a
   virtual call per attribute. RAM hashes and GX output digests
   (`--hash-gx`, new) identical; benchmark 19.5 s against 21.0-21.4 s in
   like-for-like pairs.
4. **`mtmsr` runs in generated code** (it was an island: generated code
   unwound before it, the dispatcher stepped it and climbed back up the
   guest stack). It ends its block, so the next block re-checks MSR[FP]
   as before. Recompiled share 99.34% -> 99.57%; single-stepped
   instructions 67 -> 36 million; dispatcher iterations 635 -> 529
   million.
5. **Tail calls instead of unwinding** (the biggest step). Temporary
   counters showed the dispatcher entering recompiled code 487 million
   times in the 1-1 script, once per 27 guest instructions, nearly all
   at 0x802dcd48..0x802dcdd0: CodeWarrior's `_savegpr_N`/`_restgpr_N`
   (and `_save_fpr`/`_rest_fpr`), which most prologues and epilogues
   call. The map lists each entry point as a one-instruction function
   that falls through into the next; falling off a function's end
   returned with `pc` there, so every native frame unwound, and the
   dispatcher ran the rest one instruction per entry and climbed back up
   the guest stack. Code continuing in another function's entry is now a
   tail call, and a `bctr` out of the function an indirect tail call
   (`tail_indirect`). Hook addresses are no longer table entries, so an
   indirect call or jump to one always reaches the dispatcher. The exit
   report now counts the dispatcher's entries: 487 million -> 16.7
   million. Whole script: `run_field` 65.7 s, 51.3 s net of GX waits
   (it was 83-105 s, 61-82 s net). Benchmark: 11.73 s against 14.70 s.
6. **GX batches recycled.** The transform thread dropped each applied
   batch, so the decode thread grew every new one's vectors from nothing
   (150 bytes per vertex): page faults and heap calls were about a third
   of the decode thread on the world map, where it is what the game
   waits for. Applied batches now go back emptied (`Sink::spare`).
   World map (fields 6000-6240): GX waits 1.92 -> 0.87 s, `run_field`
   16.5 -> 10.7 ms per field.

**Tried and not kept** (verified identical, but no gain worth the code):
- `Cpu::spr` as a fixed array (one load per GQR read instead of a vector
  access with a bounds check) and `psq_l`/`psq_st` with the integer GQR
  types out of line: 4% less machine code, no measurable change.
- The reverb HLE working on one slice over all its buffers (a new
  `Mem::data_mut`): about 0.6 points of the game thread, because its
  loop is float maths and strided delay-line accesses, not the checks.
- Without cross-crate LTO (see the build times above): a third slower.
7. **Paced: the field's GX output is collected after the sleep.** The
   game thread used to wait at each field's end for the transform thread
   to finish the output (with interpolation records above 60 fps), then
   sleep until the field's slot ended. It now asks for the output
   (`GpuPort::request_output`), sleeps, and collects it
   (`finish_output`); the frame's display time was already the slot's
   end. The channel to the window holds four fields instead of two.
   Paced from field 6000 (world map, then 1-1), two other builds running:
   end-of-field waits 0.27/0.76/0.87 s at 60/240/360 fps became
   0.02/0.18/0.08 s, and the world map holds 100% at 240 and 360 fps (it
   was 92-98%; at 60 fps it was already 98-100%).
8. **30 fps.** `--fps 30` (F5/F6; the battery saver shares the path) shows
   every other field with the game at 59.94. The battery saver skipped a
   field only if it made no EFB-to-texture copy, which in courses and on
   the world map is never, so it showed 60 fps. A skipped field now runs
   its draws up to its last texture copy, and its clears and copies after
   that, but not the draws after it, and uploads only the vertices those
   draws use. Paced: 30.0 fps shown, game 100% throughout. Screenshots of
   fields 6201, 6461 and 6501 are byte-identical at 30 and 60 fps.

9. **Priorities.** The process stays at normal priority (it raised itself
   to above normal); inside it the game thread and both GX threads run
   above normal (`win::raise_this_thread`, run first by each GX thread),
   so a window drawing hundreds of frames a second does not slow
   emulation, and the rest of the PC stays responsive.
10. **Hooks called from recompiled code.** The hooks that replace a whole
   function (return at once, the reverb, `strcmp`, `sqrt`) became one
   function, `hle_os::replace`, that `System::before` uses and that
   recompiled code calls through `Rt::set_hook` at a call, jump or
   fall-through to a hook address, instead of unwinding. A hook that
   declines changes nothing, so the dispatcher then decides the same way;
   the light-texture, idle and `OSLink` hooks stay in the dispatcher. The
   hook list is unchanged. Dispatcher entries 16.7 -> 5.3 million; scene
   loads (`strcmp` runs about 5 million times in the script) 30-45 ms ->
   17-32 ms per field.
11. **Vertex loader, part 1.** `Layout::read` called `comp` (not inlined)
   for every component; `comps` picks the format once per attribute. GX
   waits on the world map down 25-40%, whole script 12.0 -> 8.6 s.
12. **`strcmp` reads each string's RAM once** (`ram_from`) instead of a
   byte at a time through `Mem::ram`, which was 10% of the game thread
   during the opening cutscene's load.
13. **Vertex loader, part 2.** Vertices are read straight into the batch
   (`Layout::read_into` over a template): built on the stack and copied
   out, every vertex stalled on reading back its own fresh stores. World
   map GX waits another 20% lower.

After 13, headless: `run_field` for the whole script 48.1 s, of which
6.7 s waiting for the GX thread. Paced at 360 fps over the whole script,
with two other builds running: game speed median 100%, minimum 97%; only
the opening cutscene's load (field 3121, 29 ms of guest string and
resource searches) and the course clear (fields 9406-9413) leave a second
below 99%. Shown fps (the renderer, branch `render-400`) dipped to 252.

14. **Catch-up of at most two fields** (11.6). A paced field up to 33 ms
   late keeps the schedule; the next fields skip their sleep until it is
   met. Later than that, the schedule restarts from now as before. Paced
   at 360 fps over the whole script on a quiet machine: game speed 100% in
   every second (minimum and median); after step 13 the opening
   cutscene's load and the course clear left seconds at 97-98%. Shown fps: median 360,
   minimum 286 (this branch's renderer; `render-400` has its own). With a
   build starting during the run, seconds dropped to 80-94% at fields
   that are never slow headless, with 80-150 ms render stalls: other
   load, which the catch-up does not cover and should not.
15. **Exit report: slow fields.** Every run, headless too, ends with how
   many fields took longer than 16.7 ms to emulate and the eight slowest.
   1-1 headless: 10 fields, all boot (0-36), the opening cutscene's load
   (3121, 3122, 3128, 18-25 ms) and 9407 (19 ms).
16. **Four players** (`scripts/1-1-4p.press`, `--frames 11000`). Remotes
   2-4 switch on at field 2000; Select Players picks 4 and the three
   press OK. With four players the World 1 map comes at ~3600, without
   the opening cutscene. All four run 1-1 on 1-1.press's inputs (with hops
   every 40 frames after), die and come back in bubbles, and Luigi takes
   the flagpole at ~10250; by 11000 all four are back on the map.
   - Lockstep: recompiled and interpreter identical at all 111 hash points
     and 19,912,994,930 instructions, headless and windowed. (A windowed
     run with `--shot` and `--watch-player` ran 11.8 million more
     instructions, 4 more light-texture redraws, with the same RAM at all
     111 points: renderer timing reaching the game, not the engine.)
   - P6's check, 60 fps with headroom in 4-player 1-1: paced at 60 fps,
     game 100% (the lowest second 98%, a 59-field second), emulation
     8.2 ms per field on average in 1-1 and 12.9 ms in its worst second;
     headless, only boot and the map load after Start Game (3524-3525,
     26-30 ms) take over 16.7 ms.
   - Paced at 360 fps from field 6290 on a quiet machine: game 100% in
     every second; 5 fields over 16.7 ms (the level's start and the map
     load after the course clear), none waiting on GX. The same run with
     three builds going took 48-51 s of game-thread CPU instead of 29.6 s
     and dipped to 81-95%: other processes sharing the cores, not the
     emulator. Timing runs need a quiet machine (`bench.lock`, and no
     builds).
17. **Fields that wait for GX** are shown in the slow-field report (each
   field's GX wait), which is how the above was told apart.
18. **Vertex transform in place.** `Xf::transform` built each 144-byte
   vertex on the stack and returned it: its texture coordinates, stored a
   float at a time, were copied out with 32-byte loads that cannot take
   their data from those stores, and every vertex paid a call's prologue,
   bounds checks on XF memory, and one or two calls to `light_channel`.
   `Xf::transform_into` writes a draw's vertices into the output in place,
   with the vertex body and `light_channel` inlined. The course clear has
   80,000 vertices a field (4-player 1-1 25,000-30,000): 80-85 -> 62-69 ns
   a vertex before inlining `light_channel`; with it, the game thread's
   end-of-field wait for GX output at the course clear fell from 1.8 to
   0.45 ms a field (headless, from field 9380). GX digests identical.
19. **Recompiled code for every course.** `ppc-recomp` generates the
   functions a code profile touches, and the profile came from the 1-1
   script alone, so later worlds ran their enemies and objects in the
   interpreter: in 8-1, 22% of the game thread was the interpreter and 5%
   the dispatcher, against 48% generated code. A code profile of every
   course on the disc (P7's `--course`, from a World 1 map state, holding
   right and hopping for 1,110 fields, as P7's smoke test does) and of the
   4-player script, merged with the 1-1 one, is
   `D:\nsmbw-p6\profile-all.txt` (182,815 block starts):
   - 12,804 functions instead of 9,549; 80 MB of generated source instead
     of 58; the binary 89 MB instead of 65; a full build 17 minutes at 2
     jobs.
   - Game-thread CPU per field (headless, 800 fields from a state in the
     course, old and new builds alternating, three rounds): 8-1
     8.24 -> 6.54 ms (-21%), 4-2 6.84 -> 5.35 ms (-22%), 8-24
     7.33 -> 6.40 ms (-13%). Dispatcher entries in later courses fell 3-4x
     (8-1: 3.28 -> 0.85 million in 800 fields).
   - Lockstep: the 1-1 script (98 hashes, 13,194,609,027 instructions,
     GX digests unchanged) and the 4-player script (111 hashes) in both
     engines, and 35 courses across all nine worlds from a state at their
     start, 850 fields each, RAM hashes every 50 fields: identical in both
     engines, with identical instruction counts.
   - Regenerate with it (after `--dump-ram` as above):
     `cargo run --release -p ppc-recomp -- --ram ram.bin --map MAP.txt --profile profile-all.txt`.
     A new profile is collected with `--code-profile` on any run; with
     recompiled code it lists only the blocks the interpreter ran, so
     merge it with the previous one (`sort -u`).
   - Every course averages 4-7 ms a field headless (1-1 5.0, 3-24 4.1,
     6-33 4.5, 7-6 5.2, 4-2 5.4-6.1, 8-24 6.4, 8-1 6.5); single fields of
     17-26 ms come at deaths and course reloads, which the catch-up (14)
     makes up.
   - The save file: World 9 courses (9-1, 9-2, 9-4, 9-6, 9-7, 9-8, 9-28)
     write `saves/nand/.../wiimj2d.sav` within such a run, and the 1-1
     scripts start from that save, so their hashes then change in both
     engines. Keep a copy of the save and put it back after course runs.

With the frame rate unlocked (`--fps unlocked`, this branch's renderer),
the whole 1-1 script shows a median of 645 fps (minimum 303) with the
game at 100% (median; the lowest second, 98%, is a 59-field second at
boot).

**Result** (1-1 hash script, windowed, the first build of this pass
against the last, alternating, best of two, same machine state):

| | Before | After |
|---|---|---|
| `run_field` (host time) | 89.6 s | 58.5 s |
| of which waiting for the GX thread | 20.6 s | 12.9 s |
| net (the game thread's own work) | 69.0 s | 45.6 s (-34%) |
| game thread CPU time | 70.3 s | 47.3 s |
| dispatcher entries into recompiled code | (~560 million) | 16.7 million |
| interpreter, net | 156.8 s | 149.0 s (-5%) |

The binary went from 86 to 65 MB. Every step kept all 98 hashes and the
instruction count (13,194,609,027) in both engines, headless and
windowed.

**The build-test loop now:**
- `cargo build --profile quick -p frontend` for checks: release without
  cross-crate LTO; a change outside guest-cpu, guest-mem and the
  generated code relinks in 16-20 s (release: about 6 minutes).
- `--headless --frames N` for hash checks: no window or renderer, no
  Vulkan needed, the same fields and instruction count as a windowed run.
- `--hash-gx` with `--hash-every`: digests of the GX output, to check
  that a GX change leaves what the renderer gets alone.
- A state at field 6000 (`--save-state 6000:st6000.bin`, then
  `--load-state st6000.bin --frames 2000`) makes a 15-30 s benchmark;
  compare builds alternately, by game-thread CPU (the exit report).
- Since 2026-11-20 builds run through `D:\nsmbw-p6\cargo-limited.ps1`
  (2 jobs, below-normal priority, one build on the PC at a time), so a
  full rebuild takes 15-30 minutes including waits for other sessions;
  the timings above were taken at 4 jobs.

**Still to do (engine):**
1. **Scene loads** still have single fields of 18-29 ms (the opening
   cutscene's load: guest `strncmp`, `breftSearchName`, `getResInfo`,
   `ARCConvertPathToEntrynum`), which step 14 makes up. Native versions
   of those searches would remove them; they would be new hooks, left
   for later.
2. **The GX threads** in heavy scenes: the transform is still about
   60 ns a vertex (normalising and dividing for lighting and texture
   coordinates; doing several vertices at once with SIMD, or the transform
   on the GPU, 11.6, would be the next step); the decode thread's
   `Layout::read_into`, and the 150-byte `RawVertex` per vertex.
3. **Generated code** is still about 120 bytes per guest instruction:
   checked loads and stores inline their slow paths, every branch checks
   the slice budget, and loops go back through the `match` on `pc`.
4. **Interrupts and thread switches** still unwind and climb (16.7
   million dispatcher entries); a native return stack would be needed.

## 15. 400 fps with the game at 100% (frames shown, 2026-11-20)

Goal (WitherBlitz, 2026-11-20): 400 frames shown a second with the game
capped at 100%. The engine's side (game speed) is section 14's second
pass; this is the window thread's side: frames shown between fields
(11.6) at 400 a second, and nothing on that thread holding up the game.

**Check:** the whole 1-1 script (and `scripts/1-1-4p.press`) paced at
`--fps 400 --no-vsync --log-fps`, recompiled code, on a quiet machine
(no build or other emulator running: the build and bench locks in
`D:\nsmbw-p6`). `--log-fps` prints, every second, frames shown, game
speed, and the window thread's time taking fields in, preparing them, and
showing frames.

**What changed:**
1. **Frame interpolation on the GPU.** Frames shown between two fields
   rebuilt every vertex on the CPU (11 MB a frame on the world map: 2.7 ms
   of window thread per frame, 310-350 fps at most). Now, once per pair of
   fields, the newer field goes to the GPU in one buffer (vertices,
   indices, and `gx::interp::Moves`: model positions, each matrix pair
   split into quaternions, scales and translations, and each draw's two
   projections and viewports). The vertex shader blends them at the
   fraction `t`, a push constant, as `interp::interpolate_into` does (a
   test runs the shader's maths against it). Draw states and descriptors
   are written again per frame slot only when the field or the textures
   change. `Renderer::prepare`, `render_prepared`.
2. **Less to prepare per field.** The world map has about 80,700 vertices
   in 11,600 draws a field. Draws that did not move are left out of the
   moves (their vertices are already right); each distinct camera pair
   and matrix pair is built once; pairing walks records sorted by
   identity; records keep their matrices in one list per field (the
   transform thread allocated one `Vec` per record). Prepared-field
   buffers are reused. The pairing and moves are built by an `interp`
   thread as soon as a field arrives, so the window thread only uploads.
3. **Per frame shown:** draws set only the dynamic state that changed;
   the wait for the next frame sleeps on a high-resolution waitable timer
   and spins only the last 250 us (it spun 1.5 ms).
4. **Frames driven every turn of the event loop** (`about_to_wait`), not
   by redraw requests: Windows delivers those as paint messages and held
   them back to ~9 ms (or far longer while the window was covered),
   which capped one run at ~110 fps.
5. **Nothing on the window thread waits on the outside world:**
   - The title no longer shows live numbers: setting it blocked the
     window thread 15-40 ms every few seconds (overlays and accessibility
     tools hook it). They are in the performance monitor (F3) and
     `--log-fps`.
   - Lines printed while the game runs go through an output thread
     (`crate::say`). A kernel trace (xperf: context switches with
     stacks, and file I/O) of a run that stalled for 0.3-1 s at scene
     loads showed the window thread blocked on writes to its redirected
     log on this PC's laptop hard drive, each flushing the NTFS journal
     and the disk cache (38-350 ms apiece, 18 s over the run); a console
     in selection mode blocks writes the same way. The game thread then
     waited on the full frame channel.
6. `--fps 400` (and in the F5/F6 cycle, with engine-speed's 30).

**Measured** (World 1 map, unlocked frame rate, no V-Sync): 310-350 fps
shown at 2.7 ms of window thread per frame before; ~600 after 1-2. At
`--fps 400`, recompiled: frames shown ~400 at 98-101% game; window thread
about 25-40% busy on the map (it was 80%), 15-20% in 1-1.

**Result** (render-400 on engine-speed's a2dbf3f, recompiled code
regenerated, quiet machine, `--fps 400 --no-vsync`, per-second readings):

| Run | Seconds | Frames shown min / median | Game min / median |
|---|---|---|---|
| Whole 1-1 script (9,700 fields) | 159 | 385 / 400 | 97% / 100% |
| Four players, `scripts/1-1-4p.press` (11,000 fields) | 181 | 389 / 400 | 97% / 100% |

A one-second window holds 59 or 60 fields, so 97-98% is the reading's
grain, not a slowdown. The only second under 388 fps was the opening
cutscene's load (field ~3161, 384.7 fps). Instruction counts are the
lockstep references' (13,194,609,027 and 19,912,994,930).

**Lessons for measuring:** other sessions' builds and game runs on this
PC (CPU and GPU) and output redirected to the hard drive both produced
dips that looked like engine problems. Take timings with the build and
bench locks held, and log through a pipe or to the SSD.

## 16. Android (first milestone, 2026-11-20)

Goal (WitherBlitz, 2026-11-20): an Android version (arm64, Android 9 and
up, Vulkan) with the app shell, touch controls and Android features of
WitherBlitz's NSMB-Wii-Recompilation, whose Java app is adapted here.
Branch `claude/android-7bd682`.

**Pieces:**
- `crates/android` builds `libnsmbw.so` (package `nsmbw-android`; empty on
  other targets). It runs the desktop game thread unchanged: `emu.rs`
  and `say.rs` are included from `crates/frontend/src` with `#[path]`;
  `net` is the `netplay` crate's, as on the desktop. Its own `audio` (AAudio through the `ndk` crate, the same
  queue and resampling as the `cpal` one) and `win` (thread priority nice
  -8, thread CPU time) stand in for the frontend modules of those names.
  stdout and stderr go to logcat (`adb logcat -s nsmbw`).
- A render thread takes each field and presents it at the game's own 60
  fps, as the desktop window does at 60 (`play.rs`'s native path; no frame
  interpolation yet). The renderer is kept for the whole run: Android
  destroys the surface whenever the app leaves the screen, so
  `vk_render::Renderer` gained `detach_window` and `attach_window` (only the
  surface and swapchain go; textures stay). A display turned from its
  natural orientation (a landscape game on a portrait phone) gets an
  upright swapchain with the turned extent, and the compositor turns it.
- `android/` is a Gradle project (Android Gradle Plugin 8.13.2, Gradle
  8.13, JDK 17, no AndroidX), app id `com.wither.nsmbwport` so it installs
  beside the recomp's `com.wither.nsmbw`. From the recomp's app (its own
  code; the SDL Java files are not used):
  - the start menu (Play, Language, Help, Settings, Edit Touch Controls,
    Skip Start Menu, and importing the extracted disc as a folder through
    the system picker or as a zip, with the recomp's SMNE01 rev 1 and
    file-list checks) and the Settings screen, cut to the settings this
    port has (Video: resolution, V-Sync, aspect; Controls: touch, opacity,
    tilt, shake, Reverse Tilt, vibration; Language);
  - the on-screen sideways Wii Remote (`TouchControlsView`: D-pad, 1, 2, A,
    Shake, + and -, opacity, vibration) and its layout editor with profiles;
    it hides while a controller is used and a tap brings it back;
  - tilt and shake from the phone's gravity and accelerometer sensors
    (`MotionInput`), with Reverse Tilt on by default;
  - controllers as Wii Remotes 1-4 with the desktop's Xbox-layout defaults
    (`ControllerInput`, as `crates/input`);
  - the game's rumble on the phone's vibrator;
  - the Back gesture's menu (Start Menu, Edit Touch Controls, Quit Game);
  - leaving the app pauses the game (no fields are taken, so the game
    thread stops at its next one; sound plays silence).
- The game's language is the Wii's (`SYSCONF` `IPL.LNG`, set at each start
  with the aspect ratio): English, French or Spanish from the USA disc;
  Italian menus keep the game in English.

**Build** (this PC: through `D:\nsmbw-p6\cargo-limited.ps1` and
`android\gradle-limited.ps1`, which take the build lock):

```
rustup target add aarch64-linux-android        # once
powershell -NoProfile -File android\build.ps1 [-Profile quick] [-Install]
```

`build.ps1` finds the NDK (`ANDROID_NDK_HOME`, else the newest under
`%LOCALAPPDATA%\Android\Sdk\ndk`), builds `libnsmbw.so` for API 28 with
the NDK's clang as linker, stages it in `android\native\jniLibs`
(ignored), and runs Gradle offline: `android\app\build\outputs\apk\debug\app-debug.apk`.
Set `CARGO_TARGET_DIR` to keep the arm64 build off a full drive.
`.cargo/config.toml` now gives `target-cpu=x86-64-v3` to the Windows
target only, and `generic` to arm64 (a worktree under the main checkout
also reads the main checkout's config).

**Run:** install the APK, open NSMBW Port, import the folder Dolphin's
Extract Entire Disc made (or a zip of it), and tap Play. For testing over
adb, a debug build's storage can be filled directly:

```
adb push <disc>\sys <disc>\files <disc>\tmd.bin /data/local/tmp/nsmbw-game/
adb shell run-as com.wither.nsmbwport sh -c "mkdir -p files/game && cp -r /data/local/tmp/nsmbw-game/* files/game/"
adb shell rm -r /data/local/tmp/nsmbw-game
```

(From Git Bash, set `MSYS_NO_PATHCONV=1` first.) The game needs `sys/`,
`files/` and `tmd.bin`, which the import checks for.

For silent test runs, a file named `no-audio` in the app's files starts
the game without sound (as `--no-audio` does on the PC); remove it to
hear the game again:

```
adb shell run-as com.wither.nsmbwport touch files/no-audio
adb shell run-as com.wither.nsmbwport rm files/no-audio
```

**Checked** (2026-11-20) on WitherBlitz's Galaxy SM-S948U (Android 16,
Snapdragon 8 Elite Gen 5, Adreno 840, 3120x1440 at 120 Hz), debug APK,
release `libnsmbw.so`, interpreter only, EFB 1x, V-Sync on:
- the start menu finds the imported game and passes its checks; Play
  boots it: strap screen, title screen, Select a File and Select
  Players, all through the on-screen remote's A, 2 and 1 (logcat shows
  each button reaching Wii Remote 1);
- the picture is upright, 16:9 between bars, the remote drawn over it;
- the game runs at full speed: 98-100%, 7-9 ms of emulation and about
  2 ms of rendering a field on the strap and title screens; 11-16 ms and
  2-4 ms in the title's attract demo (courses), at 96-100% (before the
  swapchain fix below: 10-21 ms of rendering and 78-90% there). After an
  hour of runs the phone throttles and emulation rises to 23-28 ms
  (60-65%);
- leaving the app (Home) stops the game (no fields run while away) and
  coming back carries on, drawing to the new surface; the Back gesture
  opens the menu; an error from the game or the GPU shows in a dialog with
  Start Menu and Quit Game.

Every 10 s the render thread logs the game's speed, the emulation and
render times, the textures held and the GPU memory in use.

**Fixed with the validation layer** (Khronos's Android build, release
1.4.363.1, packed into the APK by `build.ps1 -ValidationLayer <.so>` and
switched on by a file named `validation` in the app's files; a release
build enables the layer when `NSMBW_VALIDATION` is set; a repeated message
is printed 20 times, then at powers of two):
- **The swapchain was rebuilt at every present.** An upright swapchain on
  a turned display is reported suboptimal each time; that is now ignored
  for a swapchain the renderer chose to keep upright. Rendering fell from
  5-21 ms to 2-4 ms a field, and the attract demo holds 96-100%.
- **Draws used cull and depth state that a copy had invalidated.** After
  an EFB copy (its own pipeline) a clear restarted the EFB pass without
  forgetting the cached dynamic state, so the next draws did not set it
  again. Desktop drivers keep the old state; the specification and Adreno
  do not.
- **Image views were made for images that are only copied** (XFBs, the
  palette), which is not allowed; they get none now.
- Still reported, not fixed: `naga`'s SPIR-V gives function-local
  variables of buffer-layout struct types `Offset` decorations
  (VUID-StandaloneSpirv-None-10684); drivers accept it.

**Fixed: the device was lost in the attract demo's snow course**, about
250 fields in (field ~7,130 of a run), with Adreno GPU-fault snapshots in
logcat and then `VK_ERROR_DEVICE_LOST`. The validation layer reported
nothing there.

The cause: the ubershader took its texture coordinates' screen
derivatives (`dpdx`, `dpdy`) after the clear path's early `return`, so in
control flow that is not uniform, where derivatives are undefined. Desktop
drivers gave the expected values; Adreno's compiled code faulted. They are
now taken first, before anything can return; no pixels change on the
desktop.

How it was found (45 runs on the phone, with switches in the app's files
and shader patches loaded at start, all since removed):
- The faulting fields draw the course's 24 light-texture quads (the 32x32
  cells at the bottom of the EFB, with indirect texturing) and then its
  lit models. Skipping the quads removes the fault; no single quad does
  (it takes several of them together), and the copies, the models and
  the background effect are not needed for it.
- Nothing in the data was wrong: no infinite or NaN vertex values, no bad
  index, texture or sampler slot. Bounds-checked access, clamped indices,
  coordinates and gradients made finite, mip levels limited, and no
  `discard` all left it.
- It needed the derivatives in use, with any values (clamped to 0.001
  they faulted; constants taken from a buffer did not), and it went when
  they were computed before the early return: two runs to field ~12,000
  clean, while a control run without that change faulted at field 7,069
  the same evening. (The first workaround, sampling at the base level on
  Android, is gone: mipmaps are back.)
- The committed build then ran the attract demo for 7 minutes (25,044
  fields, through the snow course and round the loop) without a fault,
  at 96-100% with 1-3 ms of rendering a field.

**Recompiled code and flat guest memory** (2026-11-20, branch
`claude/compassionate-liskov-182e46`):
- `ppc-recomp` used to write the host's calling convention
  (`extern "sysv64"`) into every function, which arm64 cannot compile. Each
  function is now written inside `guest_cpu::guest_fn!`, which expands to
  `extern "sysv64"` on x86-64 and to a plain `fn` elsewhere (`GuestFn`
  follows it). One `gen/` builds for both: regenerate once (14,
  "Regenerating") and run `android\build.ps1`. With the 12,804 functions
  of `profile-all.txt`, `libnsmbw.so` is 95 MB instead of 4 MB, and the
  arm64 release build takes 25 minutes at 2 jobs.
- `guest-mem/flat.rs` maps guest RAM at its guest addresses on Linux and
  Android as on Windows: a memory file (`memfd_create`, called as a system
  call because Android's C library has the function only from Android 11),
  one 4 GiB `PROT_NONE` reservation, and `MAP_FIXED|MAP_SHARED` views of
  the file at the same addresses. Every address, offset and size is a
  multiple of 64 KiB, so phones with 16 KiB pages map it too. Where it
  fails, RAM is a plain allocation as before.
- Windows did not change: the regenerated `gen/` is byte for byte the
  previous one with the wrapper undone, and the 1-1 hash script gives the
  same 98 hashes and 13,194,609,027 instructions recompiled, with
  `--interpreter`, and with the build made before the change. Game-thread
  CPU over the script, this build against that one, alternating, other
  sessions compiling throughout: 51.4-59.6 s against 50.0-55.8 s (five
  runs each, medians 55.3 and 53.9 s): no difference outside that noise.
- On the Galaxy: `guest-mem`'s tests pass with the flat mapping asserted
  (`cargo test -p guest-mem --target aarch64-linux-android --no-run`, the
  test binary pushed to `/data/local/tmp` and run from `adb shell`).
- **In the app on the Galaxy** (this branch with `62d66a6` merged, debug
  APK without the validation layer, release `libnsmbw.so`, EFB 1x, V-Sync
  on, silent, from Play with no input: strap, title, attract demo):
  logcat shows "recompiled code: 12804 functions", and the game process's
  `/proc/<pid>/maps` shows the `memfd:guest-ram` views at their guest
  addresses. The game held 100% from field 1,193 to field 25,791 (seven
  minutes, 99% in the first ten seconds), with no fault. Emulation (the
  game thread's time for a field) was 3.1-4.4 ms on the strap and title
  screens and 10.0-13.7 ms in the demo's courses, with the game thread on
  the six 3.63 GHz cores at 1.4-3.0 GHz (20 samples, mostly 2.5) and
  never on the two 4.74 GHz cores. The battery went from 30.6 to 32.0 °C.
- The interpreter, for comparison (`62d66a6`'s own APK, the same way, 20
  minutes earlier, five minutes): 9.5-9.8 ms on the strap and title
  screens; 11.6-15.0 ms at 96-100% in the courses up to field 7,700, then
  19-31 ms at 54-86% over fields 8,200-10,400 and 11,500-14,100, 14-17 ms
  between and after. The phone was warm then (battery 37.1 to 39.4 °C,
  after an hour of runs), so those stretches are probably throttling: the
  recompiled run shows nothing at the same fields. Its clock speed was
  not sampled, and the phone slows its cores under light load, so the
  course times do not give the ratio of work between the two; the title
  screens (3 against 10 ms) and the cores the recompiled build leaves
  unused are the measure of the room it gives.
- Seen in the recompiled run, not looked into: on the strap and title
  screens "render" read 16.4-16.7 ms a field (0.5-1.2 ms with the
  interpreter build), then 2 ms in the courses; the speed stayed 100%. It
  looks like the present waiting a whole display period while fields
  arrive exactly on schedule.

**Not yet:** frame interpolation above 60 fps, Fill Screen
(the recomp's Hor+ widening; Fill shows 16:9 here), tapping the game's
menus, the Power-Up button, the quick-save backup when leaving the app, and
the in-game settings window (built on another branch; options will meet
through a shared settings file).

### 16.1 Android extras (2026-11-23)

Six of NSMB-Wii-Recompilation's Android features, re-implemented for this
port (its app was read for behaviour; its renderer fixes were for aurora
and Dawn, not `vk-render`). Strings are in `Lang.java` (en/es/fr/it).

- **Backup when the player leaves the app.** `onPause` (screen on, not
  quitting) calls `Native.backup`: the render thread sends the game thread
  `ToEmu::Pause(true)` and `ToEmu::SaveState` and keeps taking fields until
  the game thread stops; the state (`System::save_state`, the
  `--save-state` file format) is written to `files/backup-<versionCode>.state`
  through a `.part` file, so it is whole or absent. `onPause` waits up to
  2 s. Coming back (`setPaused(false)`) removes it. The next start finds it
  only when Android ended the app meanwhile: it is renamed `restore.state`,
  the game starts from it (`EmuOptions::load_state`, as `--load-state`) with
  a "Continuing where you left off." note, and it is deleted once a field
  is shown. Another version's backup is never loaded. As in the recomp,
  turning the screen off only pauses, and a net game (which doesn't
  pause) writes none.
- **Xiaomi Mode** (start menu, Options). MIUI / HyperOS ends an app's extra
  processes even on screen; the game's `:game` process then dies and the
  screen stays black. With it on (default only when the maker or brand is
  Xiaomi, Redmi or POCO) Play opens `MainProcessGameActivity`, the same game
  in the main process; since `libnsmbw.so` starts once per process, leaving
  it goes through `RestartActivity` (process `:restart`), which ends the old
  main process and opens the start menu in a new one.
- **GPU Driver** (start menu, Options; Snapdragon only). A driver zip
  (meta.json + library, as Turnip's) is unpacked under
  `files/gpu_drivers/installed`; libadrenotools (BSD-2,
  `android/third_party/libadrenotools`, built by `build.ps1` with the SDK's
  CMake and packed as assets) and its hooks are unpacked next to it only
  when a driver is picked. `Native.setGraphics` opens Vulkan through
  `adrenotools_open_libvulkan` and hands its `vkGetInstanceProcAddr` to
  `vk_render::set_vulkan_loader`. A new pick is on trial for 20 s of
  running without an error; a start that dies first, or a driver
  libadrenotools can't open, puts it back to Default and the start menu
  says so once.
- **Graphics Compatibility** (Settings, Video: Auto/On/Off,
  `vk_render::Compat`). What `vk-render` needs that phones may lack is
  dual-source blending (GX's source alpha and destination alpha) and logic
  ops; the device used to be refused without them, and Arm's Mali GPUs
  don't have dual-source blending. Auto uses stand-ins only for what the
  GPU lacks, On always, Off never (such a GPU can't start). The stand-ins:
  single-output fragment stages (`fs_one*`), the ones for pipelines that
  blend with the source alpha writing the blending alpha (a constant
  destination alpha is lost there), and clear/no-op logic ops as blending
  (the rest as copy). The derivative fix Adreno needed (above) applies on
  every GPU and needs no option. The renderer logs which stand-ins it uses,
  and when the GPU allows fewer sampled images or samplers per stage than
  it binds (4096, 256).
- **Check for Updates and Auto Update** (start menu, Updates; Auto Update
  off by default). `Updater.java` reads `port_update::DEFAULT_SOURCE`
  (GitHub's latest release), takes its `*-android-arm64.apk`, streams it
  into a `PackageInstaller` session while hashing it, checks its size and
  GitHub's `digest` SHA-256, and commits; `UpdateReceiver` shows the
  system's confirmation. The first time, the player allows installs from
  the app (`REQUEST_INSTALL_PACKAGES`). Auto Update installs without
  asking, also when the player comes back after 5 minutes; with Skip Start
  Menu it checks first and then opens the game. For tests, files named
  `update-source` (another address) and `update-test-version` (the version
  to compare) in the app's files stand in.
- **Download Logs (For Github Reports).** `libnsmbw.so` now also writes
  its stdout and stderr to `files/logs/run-<seconds>.log` (the newest 5
  runs are kept). The zip (saved where the player picks) holds those, what
  logcat still has of the app, `settings.xml` and a device summary (model,
  Android, chip, ABIs, GPU driver). No saves or game files.

**Checked:** `androiduild.ps1` builds the APK (libnsmbw.so, the three
libadrenotools libraries as assets, no warnings in the changed crates);
the 12 JNI exports match `Native.java`; `vk-render`'s shader test compiles
every fragment stage and checks that the single-output ones carry no
dual-source `Index` decoration; `cargo check -p frontend` passes.

**Not checked on a device** (no phone was connected): every feature above.
The GPU Driver needs a Snapdragon phone and a driver zip, and the
compatibility stand-ins need a Mali GPU (or On on an Adreno) to be seen.

## 17. Older PC processors: the compat build (2026-11-23)

The Windows build is x86-64-v3 (`.cargo/config.toml`: AVX2, FMA, BMI2;
Intel Haswell, AMD Excavator or newer). As NSMB-Wii-Recompilation does,
a release now also carries `compat\nsmbw-port.exe`, the same game built for
x86-64-v2 (SSE4.2, POPCNT; Intel Nehalem, AMD Bulldozer or newer), and the
launcher is built for any x86-64. `scripts\build-windows.ps1` builds the
three, each with its own `RUSTFLAGS` and target folder; the setup program,
the zip and the in-game updater carry `compat\` (details:
`crates/launcher/README.md`, "Older processors").

- **Same results.** The only floating-point difference is fused
  multiply-add: without the FMA instruction, `guest_cpu::fp::fma` uses
  `fp::fma_soft`: `libm::fma` (musl's algorithm, MIT; in the game's build
  other crates turn on libm's "arch" feature, so it uses FMA4 on AMD
  Bulldozer, and its software path elsewhere), with NaNs handled as the
  instruction does (given a NaN, it returns it quieted, even for
  0 * inf + NaN, where libm gives the default NaN: the test found that).
  `crates/guest-cpu/tests/soft_fma.rs` checks it bit for bit against the
  instruction on edge cases and 3 million random ones. Of several NaN
  inputs, the instruction's pick depends on the form the compiler chose
  (vfmadd132/213/231), so the normal build itself has no one answer there;
  the test only asks that one of them comes out. The C runtime's `fma`, which
  `f64::mul_add` calls in a build without FMA, was not used: here it ran
  at the instruction's speed (it seems to use the instruction where there
  is one), so its software path could not be tested on this PC. Where the processor has FMA but not AVX2 (AMD
  Piledriver, Steamroller), the compat build still uses the instruction.
- **Choosing it.** The launcher checks the processor and starts the compat
  build. `nsmbw-port.exe` started directly checks too, before anything
  built for v3 can run: an assembly routine in the C runtime's initialiser
  table (`crates/frontend/src/cpu_guard.rs`) hands over to the compat
  build with the same command line, or says why it cannot.
  `NSMBW_FORCE_COMPAT` (any value) forces the compat build for testing.
- **Checked on the development PC** (which has AVX2, so the compat build
  was forced with `NSMBW_FORCE_COMPAT`; it is untested on a processor
  without AVX2):
  - 1-1 headless (`--headless --unpaced --no-audio --press-file
    scripts/1-1.press --frames 9700 --hash-every 100`), started through
    `nsmbw-port.exe` with the variable set: it handed over to the compat
    build, and all 98 RAM hashes equal main's reference log. So did the
    compat build started directly (twice) and the normal build (twice).
  - Speed, unpaced, two runs each, alternating, with other builds running
    on the PC: normal 238 and 246 M guest instructions/s (55.4 and 53.6 s
    of host time), compat 223 and 237 M/s (59.3 and 55.7 s), about 5%
    slower. This PC has FMA, so the compat build used the instruction: on
    a processor without it, the software FMA will cost more (not measured).
  - The launcher, built for any x86-64, started `compat\nsmbw-port.exe`
    with the variable set (Skip Launcher, 120 frames, no validation errors).
  - `scripts\build-windows.ps1 -Local` assembled the folder, and
    `scripts\make-installer.ps1` built a setup program from it (not
    installed).

## 18. Direct3D 12 and Direct3D 11 renderers (2026-11-23)

The Settings window's **Renderer** (Graphics tab), `renderer =` in
`settings.toml` and `--renderer <auto|vulkan|d3d12|d3d11>` pick the
graphics API, from the next start. **Automatic** makes the Vulkan renderer
first (on a Vulkan 1.3 or 1.1 device with dual-source blending and logic
ops; Automatic turns its approximations without them off), then Direct3D 12, then Direct3D 11 (`frontend/src/gfx.rs`).
Direct3D is Windows-only: the Android app has no Direct3D and stays on
Vulkan (incomplete there by choice; not planned for now). `--replay` takes `--renderer` too.

**Layout.** `crates/render` holds what every renderer shares: the
`Backend` trait the frontend draws through (what `play.rs` used of
`vk_render::Renderer`; a player's window is `new_sharing` on the main
renderer), the types, the WGSL, and the GX state decoding. `vk-render`
implements it unchanged. `crates/d3d-render` has `d3d12.rs` and `d3d11.rs`
with `vk-render`'s design: one ubershader, the EFB as render targets, XFB
images, the copy pass with readbacks, pipelines keyed by blend state, egui
menus, one device shared by the player windows (Direct3D 11: one immediate
context, held for a whole frame by one renderer at a time).

**Shaders.** The same WGSL, turned into HLSL by naga and compiled by the
system's `d3dcompiler_47` (shader model 5.1 for Direct3D 12, 5.0 for 11;
about 2 s each, kept in `cache/d3d-shaders/`). Adapted as text first
(`d3d-render/src/shaders.rs`): y negated in the vertex stage (Direct3D's
clip space points up); the draw index from a per-instance vertex attribute
(`SV_InstanceID` ignores the first instance); for Direct3D 11, each draw's
eight textures and samplers at slots of their own (shader model 5.0 cannot
index a texture array with a computed value). **fxc's optimiser is off**:
it broke the TEV stage loop (a stage read the previous stage's colour
combiner word, so every draw with more than one TEV stage came out wrong);
the driver optimises the bytecode anyway.

**Logic ops.** Direct3D has them on integer formats only: on this RTX 5070
Ti both APIs report none for RGBA8 UNORM, and a Direct3D 12 pipeline asking
for one fails. Logic-op draws write the colour as integers (`fs_logic`)
through a UINT view of the EFB, where the device has logic ops on RGBA8 UINT
(Direct3D 11 needs 11.1); otherwise clear and no-op are blended and the
rest drawn as copy (`render::logic_as_blend`). New Super Mario Bros. Wii
draws none.

**Checks (2026-11-23, RTX 5070 Ti, quick build):**
- `vk-render/tests/gx_features.rs` passes on all three
  (`NSMBW_TEST_RENDERER=d3d12` or `d3d11`), logic-op XOR included.
- `scripts/1-1.press`, unpaced, `--no-feedback`, shots at fields 700, 1600,
  3000, 5500, 6400, 7000, 7600, 8200, 8800, 9150: 9 of 10 byte-identical to
  Vulkan on both. 5500 (the World 1 map) differs in 3% of pixels by at most
  24 (PSNR 57.8 dB), Direct3D 12 and 11 alike: at 2x a mipmapped map texture
  comes out 1 different here and there (float rounding in the trilinear
  lookup; fine or coarse derivatives change nothing), and EFB copies carry it
  into later draws. At 1x the field is identical.
- `scripts/1-1-4p.press`: all 13 shots, the three player windows' included,
  byte-identical to Vulkan on both.
- Debug layers (Windows' Graphics Tools; on with `NSMBW_VALIDATION`): no
  errors through 1-1 and the 4-player run. Warnings for what is by design
  (the second, dual-source output written when a blend state does not use
  it; clears without a clear value; no vertex input in the full-screen
  passes) are filtered by ID.
- Paced (`--log-fps`, 1-1): 60 fps, game at 100%, on all three. Render
  time per field in the course: Vulkan about 1 ms, Direct3D 11 about 0.6 ms,
  Direct3D 12 about 1.6 ms. Direct3D 12 took 7 to 9 ms until retired
  textures were reused: committed resources are slow to make (zeroed
  memory), and fields make new EFB-copy targets.

`NSMBW_PROBE_FIELD=<n>` (`frontend/src/probe.rs`) renders field n on
Vulkan and on `NSMBW_PROBE_RENDERER` headless and finds the first command
after which their EFBs or EFB copies differ; it found the fxc bug.
