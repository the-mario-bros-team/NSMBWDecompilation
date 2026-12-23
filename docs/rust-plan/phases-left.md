# What is left of Phases 2, 3 and 4

Written 2026-12-22 from `docs/RUST_PLAN.md`, `CONTEXT.md`, `audit-leftovers.md`, `scripts/` and `crates/`.
Numbers are from the newest runs on record; "not measured" means nobody has run it.

## Phase 2: prove all of it

The plan's list: every course, bosses, world maps, menus, 4 players, then all game logic switched at once
and played through.

| Item | What is on record | What is left |
|---|---|---|
| 1-1 | Seeded gate 98/98, 23,042 switched, 28,248 validated at budget 8, 0 failed (2026-12-18) | Nothing |
| All courses (147 on the disc) | Last full lockstep sweep 2026-12-01: 1,291 player and collision bodies, 0 failed outside `dBaseActor_c::construct` | **Rerun with today's full set.** Most switched bodies were never checked outside 1-1 (the four REL modules and the untabled bodies came after) |
| Bosses and other areas | Scenes A+B (27 scenes), zero failing bodies at `d8af6a4` (2026-12-03), with about 15,000 bodies switched | Rerun with today's set; add rooms the lists don't reach |
| Power-ups | 4 of the 8 `NSMBW_POWER_UP` values, on 1-1 and 3-1 | Fire, propeller and the rest |
| World maps | World 1 map (every sweep); World 2 and 8 maps reached once | Scenes C `wm-2..wm-9`: **Ryan's AI holds it** |
| Menus | Title, file select, player select (`boot` scene) | Pause, map menu, save prompt, game over, settings, staff roll: no scene reaches them |
| 4 players | `scripts/1-1-4p.press` exists (an unhashed smoke script) | Never run under lockstep |
| Two-player modes | Scenes C `mp-free`, `mp-coin`: **Ryan's AI holds it** | Leave |
| Switched playthrough | Not done. `direct` mode runs about 50 times slow (bodies cost no guest cycles, so time-base waits starve); `accounted` mode was a soak test (601 frames in 2,615 s: one full-RAM compare per call). Since `06421dc` only written pages are copied and compared; `accounted` has not been timed again | A mode that runs the bodies live at playable speed, then a run of 1-1 and then of courses, compared by RAM hash with the unswitched replay |

### Course sweep, 2026-12-23 (in progress: 55 of 147 courses)

- Fixed and confirmed gone on a re-run of eight courses: `0x8029F7E0`, `0x8029C820`, `0x802DC7E0`,
  `0x802972F0`, `0x802E861C`, `0x802E55A4`, `0x802D1E20`, `0x802D2270`, `0x801C59D0`.
- Fixed, not yet confirmed by a run: `0x80198FC0` (signed priority, volume argument), `0x800EDE10`
  (calls both members), `0x802D2310` (pending slot address, fill argument), `0x80103310` (stack slot and
  frame), `0x80299840` (swapped cloud arms).
- `0x802C3D80`: one bit of the GX stream still differs; no instruction difference found. It shares a
  call stack with `0x802D2310`, so check it after that fix.
- Known checker artifacts, not bugs: `0x801EEC10`, `0x801AC4D0`.
- Switched mode used to write 0 into `r3` after every `Void` body, which lockstep cannot see. The
  dispatcher now keeps `r3`, and the bodies whose callers read a value return it.

## Phase 3: replace the Wii engine layers (about 90%)

All five layers have native code and synthetic fixtures ("Phase 3 integration checkpoints" in
`RUST_PLAN.md`). What is left is the right-hand column of that table: **turning routes on for real callers
and proving parity against the Phase 2 baseline**.

| Layer | Left |
|---|---|
| Math and memory | Select guest call sites where replay evidence shows RAM eligibility, order, return values and timing |
| OS | Main and isolated profiles on real callers: thread contexts, wake and interrupt order, heap metadata, checkpoint compatibility |
| Graphics | GX digests for unchanged draw streams, EFB/XFB output for changed ones; models and layouts in live views |
| Sound | Full sample stream and timing: voice loops, output buffers, effects, hardware SRC |
| Storage | Save, reread and load in the seeded replay |

Also open, needing data only a disc trace gives: the E1 `EXPH` group-load and `RLVC` setter instructions
(stream audio and layout colour routes; Handoff log 2026-12-06).

## Phase 4: native data, no emulated Wii (about 15%)

| Done | Left |
|---|---|
| Native readers for U8 (raw, LZ10, LZ11), BRRES rigid models and static textures, BRLYT pane groups and text records, BRSTM (PCM8, PCM16, ADPCM) | Skinned and animated BRRES, the remaining resource types, and the game's own files (course data, tilesets, message data) |
| | Move objects off big-endian guest memory, one subsystem at a time, **once all code touching them is Rust and runs live** (needs the switched playthrough) |
| | Remove the emulator |

## Order

1. Sweep every course with today's set; fix what it proves.
2. Scenes: A+B again, power-ups, 4 players, menus.
3. Make the switched playthrough run, then compare it with the baseline.
4. Phase 3 routing against that baseline.
5. Phase 4.

## Course sweep on 35648187 (first 24 of 147 courses)

Fixed from it (commits `48f16c52`..`7825770f`): register-save helpers called as
object getters (five draw bodies); about 80 addresses that lost the borrow of
`lis` plus a negative `addi` (found statically, main.dol and RELs); inverted
tests at `0x80125CC0`/`0x80126310`; colour-byte stride at `0x80008A70`; swapped
arguments at `0x80068850`; swapped lane arms at `0x80074AF0`; the empty-slot
skip at `0x80198FC0`; the cubic keyframe blend order (`0x8028A6F0`).

A 12-course re-run of the failures on `f8930d18` shows none of those addresses
again. `0x800D9420` is fixed since (`bb144eff`): GQR3 is u16, and seven bodies
read the halfword as signed. Not yet checked in the game.

Open, cause not found: `0x80144280`, `0x802626F0`, `0x80292C90`, `0x802C3D80`
(map bit of the stage 0 TEV order; the body's direct calls match the listing),
`0x807BC720` (no body located), `0x80198FC0` (a counter off by one).

Known checker artifacts: `0x801EEC10`, `0x801AC4D0`.
