# Static-audit leftovers (2026-12-01)

What the 2026-12-01 static audit (see `CONTEXT.md`, Handoff log) found but did not fix, for whoever
picks it up next. Addresses are analysis addresses (REL bodies: the `fn_<addr>` name). Nothing here is
claimed. Every item was seen in the listing (`node tools/disasm-ppc.js <elf> 0x<addr>`) unless it says
otherwise.

## Status 2026-12-26 (open items from the later sections; not compiled or gated yet)

- Fixed: `0x806809C0`, `0x802DD47C` (merge footer), `0x80117A10`, `0x8011F630`, `0x80112DB0`,
  `0x80195300`, `0x8019F370`, `0x800F8230`, `0x801DE9D0`.
- Left, listing differs: `0x8022C9C0` collapses a four-way kind table to `kind < 2` (needs a full
  translation of the arms); `0x801DB2B0` does not save `r5..r10` (needs the adapter).
- Left, no effect with shipped data or callers: `0x800DF890` (limit -32768), `0x800DAA10` (link read
  before the filter calls), `0x80A01040`, `0x80A7BD30`, `0x801B3670`, `0x801E1630`.
- `0x800E69C0` (and its tail callers) and `0x800E2DE0` are on the wrong-return list in
  `docs/NESTED_BODIES.md` (branch `rust-nested-bodies`) and belong to its holder.

## In held files (for their holder)

- Course-sweep failures: `dAcPy_c::initializeState_WallJump` (`0x80128B00`), `daPlBase_c::initializeState_Fall`
  (`0x80047C40`), `daPlBase_c::setLandJumpEffect` (`0x8004CE00`), `daPlBase_c::calcJumpDaiReductionScale`
  (`0x80054070`), `dAcPy_c::initializeState_Jump`/`initializeState_Swim`/`finalizeState_Swim`
  (`0x80127170`, `0x801300E0`, `0x80132230`, in `src/game/worldmap.rs`), `dActor_c::ActorScrOutCheck`
  (`0x80064F50`), `dActor_c::carryFukidashiCheck` (`0x800651C0`, panics: address wider than 32 bits),
  `dBaseActor_c::construct` (`0x8006CA80`, `0x8006CBA0`), `dBase_c::createBase` (`0x8006C6B0`),
  `dEn_c::PlayerFumiJump` (`0x800967A0`), `dStageActor_c::outOfZone` (`0x80064DA0`).
- Stack slots `0x8006CA70` keeps in `0x80429D98`: `0x80066630` (actor_manager.rs, r1+8),
  `0x8013BB90` `dAcPy_c::createFireBall` (r1+0x2C, twice), `0x807A4190`/`0x807A4000` (yoshi_egg.rs, r1+8),
  `0x8005EF50` (py_mng.rs, r1+0x5C/0x44/0x38).
- Missing argument registers: `0x8005B5D0` (py_demo_mng.rs, r4), `0x800967A0` (enemy_base.rs, r4),
  `0x800BCB80`, `0x800CA060` (r4), `0x80144D60` `dAcPy_c::create` (its `0x800D6DF0` call needs r4..r6),
  `w18_height_query` (called only from `src/player/`: `0x80075270` checkWater needs f2 = y).
- `0x80144280` (`dAcPy_c` classInit) returns nothing; every other classInit returns the new actor.
- `0x801432F0` (`dAcPy_c` range, worldmap.rs): its `0x6C` getter is a virtual call with no `this`.
- `dEnBoss_c::postExecute` -> `0x80095480` may need `platform::in_frame`.

Resolved 2026-12-08 by the holder (Jett's AI); gate 98/98, 0 failed:
- Stack slots: all five callers now place the local with `GuestLocal::at_frame` at the original's
  `r1+offset` (`0x80066630` r1+8, `0x8013BB90` r1+0x2C, `0x807A4000`/`0x807A4190` r1+8, `0x8005EF50`
  r1+0x38 main / r1+0x50 and r1+0x44 grid / r1+0x5C fallback).
- Argument registers: `0x800967A0` takes the incoming `r3` (overwritten at once, `mr r3,r4`), `r4`
  and `f1`; `0x800BCB80`/`0x800CA060` pass `r4` to `0x800D2DD0` (`0x800D5330 mr r30,r4`); `0x80144D60`
  passes `r4`..`r6` to `0x800D6DF0` (`0x800D5580` stores r4 at `+0x150`, r6 at `+0x180`, r5 to the
  `+0x30` virtual); `w18_height_query` passes `f2` = probe y (`fmr f29,f2`). `0x8005B5D0` needs no
  change: `0x80051EF0` does `li r4,114` before any read of `r4`.
- `0x80144280` returns the new actor (`0x80144680` returns `this`); adapter is `Kind::Word`.
- `0x801432F0`: the `+0x6C` getter is called with the partner as `this`.
- The 2026-12-03 `src/player/` findings below (`fn_8011ae90`, the three ice-ball bodies,
  `fn_80758880`) are applied. `fn_8079b160` now lives in `src/world_map/player.rs` (not held by Jett).
- Still open: the course-sweep failures in the first bullet are being re-run on these fixes, and
  `dEnBoss_c::postExecute` -> `0x80095480`.

Found 2026-12-08 by Jett's AI in the held-scene sweep, in a folder held by Beam's Claude
(`src/stage/`), so recorded here rather than edited:
- `stage/da_mask.rs` `fn_80125cc0` (`daMask_c::isCalcDarkMaskSize`): `0x80125CD4 bl 0x800CD250` still
  has `r3 = this` (`0x80125CD0 mr r31,r3`), but the body uses `call0_u32`; and `0x80125CEC cntlzw` /
  `rlwinm. 27,5,31` / `bc 4,2,0x80125D00` (`li r3,0`) returns 1 when `0x80057CD0` is **nonzero**, the
  body returns 1 when it is zero. Sweep: `e17-02-03-a2-e0` (body 0, original 1).
- `stage/da_mask.rs` `fn_80125b80` (`daMask_c::isCalcCaveMaskSize`): body 0, original 1 in
  `e33-03-22-a0-e2`; cause not pinned. Its locals are at `r1+8` (point) and `r1+0x14` (probe) and are
  not placed with `GuestLocal::at_frame`.
- `engine/display.rs` lines 2439 and 2607 (`pause_menu_end` is `PauseManager_c::ProcMainPauseOffInit`,
  `0x800D0E90`): `globals::fn_80101960()` returns `i32`, and `as usize` sign-extends any pointer
  `>= 0x80000000` to 64 bits, so `write_word(display, 0x440, 1)` panics "guest address is wider than
  32 bits" (sweep `pause-1-1`). Patch: `as u32 as usize` at both sites (the body otherwise matches the
  listing at `0x800D0E90..0x800D0F1C`).

Found 2026-12-09 by Jett's AI while switching the adapter-ready main bodies into the gate, in folders
other AIs hold, so recorded here, and the bodies are left out of `GATED`:
- `framework/s_lib.rs` `step_short_clamped_wrap` (`sLib::chaseAngle`, `0x8015F4F0`, DeepSeek's folder):
  the first line reads `*value`, a native dereference of a guest address, which crashes the host
  (`0xC0000005`) once the body is switched in. `0x8015F4F0 lha r0,0(r3)` / `cmp r0,r4`: patch to
  `platform::read_u16(value as usize) as i16 as i32 == target`.
- `engine/main_loop.rs` `fn_802e1ab4` (`strcmp`): the body matches the listing and the checker
  validates every call it checks, but with it switched in the run's instruction count changes
  (13,347,995,010 vs 13,216,297,630) and RAM differs from frame 100. This looks like the HLE runtime's
  accounting for a native body whose original cost depends on its input (the word-at-a-time loop at
  `0x802E1B38`), not like a body bug. For Codex (Phase 3 runtime).
- `resource/bres.rs` bodies that take a `gqr` argument (DeepSeek's folder; the cause is in the
  adapter generator): `0x80237BD0` `SinFIdx`, `0x80237C40` `CosFIdx`, `0x80237CA0` `SinCosFIdx`,
  `0x80237ED0`, `0x802380A0`, `0x80238110`, `0x80238130`, `0x802384B0`, `0x802384F0`, `0x802385D0`,
  `0x8023F140`. Each original uses the live GQR register (`0x80237BF0 psq_st f3,0(r3),1,3`, GQR3),
  but `crates/native-hooks/src/generated.rs` fills the body's `gqr` argument from a GPR the original
  never reads for it (`SinFIdx`: `gprs[3]`, a leftover table pointer `0x802F74A0`). The body then
  quantises with a garbage format: a run with only `0x80056E40` and its callees switched in gave 492
  `SinFIdx`/`CosFIdx` mismatches (`f1` -411.11 vs 0.3827), and in the full gate the bad values reach
  `daPlBase_c::calcPlayerSpeedXY` as a one-ulp `pos.y` difference. Fix: let adapters read the guest
  GQRs (the interpreter has them, `guest_cpu::Cpu::gqr`, but `GuestRuntime` does not expose them)
  and pass `gqr(3)`/`gqr(0)` instead of a GPR. Left out of `GATED` until then.

## Not held, not fixed

- `bosses/wendy_tower.rs` `fn_80c4b230`: the call at `0x80C4B250` is a REL-to-REL import; the
  `d_en_bossNP` stub `0x80C00150` is `b 0x80160A10` and `0x80160A10` in `main.elf` is a lone
  `blr` (unresolved placeholder, GOT16 relocation to module 2 / `d_basesNP` at `0x80C4B250`).
  `0x806B7690` (used by `kokoopa_ring.rs` for the same shape) is therefore inferred, not proven;
  needs the linked image or a lockstep run to settle.
- `bosses/wendy_tower.rs` `fn_80c4b870`: the original takes two arguments
  (`0x80C4B884 mr r30,r3`, recursion `0x80C4B8B4 mr r3,r30` / `mr r4,r31`) while the body models
  one reassigned cursor; equivalent only while the first argument stays unread, and it has no
  Rust caller yet.
- runtime/dvd.rs `fn_801d6f60`: the word loop always runs `__ashrdi3` and then a signed 64-bit
  test whose negative arm leaves through the function tail (`0x801D7004..0x801D7024` ->
  `0x801D771C`, which stores `acc`/`bits` and returns `[state+4]`); the body skips the test when
  drained and breaks on `>= 0`, landing in the Huffman half. The exact drained-case shift width
  still needs a full read before changing it.
- runtime/dvd.rs `fn_801d3e30`: the header size fields are `end - (ptr + 0x10)`
  (`0x801D3EE0`, `0x801D3F64`), and the free space limit is `right_edge` when a right record was
  inserted and `right_end` otherwise (`0x801D3F28..0x801D3F48`, `0x801D3FAC`, `0x801D3FD4`); the
  body uses `+8` and a single `right_end`.

- stage/light_water.rs `fn_8073b1b0` (`0x8073B1B0`): virtual slot `+0xC` on `this+0x4A4`
  receives a 12-byte position **by value** (`0x8073B1F0..0x8073B1FC` store `(x, y, z)` to
  `r1+8/+0xC/+0x10`, the outgoing parameter area). The Rust `vmethod0` passes the receiver only.
  Modelling it needs a guest-visible outgoing-argument slot (`GuestLocal::at_frame(8, ...)` plus
  a call path that runs the callee on the caller's frame); not done because `frame_base()` is 0
  outside the checker and the callee of slot `+0xC` was not resolved here.

- runtime/cpp.rs `0x802DF248`: `>> (32 - shift)` breaks when the source is aligned (unreachable in
  practice). `0x802DFCB4`: an unsupported printf conversion divides by the caller's r29:r28 (unreachable).
- audio/ax.rs `0x801ACC00`, `0x801ACDB0`, `0x801ACF20`, `0x801ACF50`, `0x801AD3B0`: assembly context
  switches; they can't be lockstepped.
- `0x801ACD30`, `0x80234720`: save or fill the FPU context (stores leftover float registers).

- `runtime/dvd.rs` `fn_801d68c0` / `fn_801d6b60`: the post-refill exit test. At
  `0x801D69DC bc 4,2` the CR0 belongs to whichever compare last ran - `addic. r10,r10,-1`
  (`0x801D6998`, EQ = input drained), `cmpi r11,0` (`0x801D69BC`, EQ = `limit == 0`) or
  `cmp r11,r0` (`0x801D69C8`, EQ = `limit == current`) - so the "return `+4` / `-1`" tail is
  reached when the input is drained with bits pending (then `-1`), or when `bits == 0` and
  `limit == 0 || limit == current`. The bodies' plain `remaining == 0` test is not that
  condition; it needs its own read plus a lockstep check on a truncated stream before
  changing.

## Reviewed only in part (scripts flagged them; most samples were fine)

- Bodies whose comments say "partial", "not modelled", "simplified", "Confidence: low", ...: 623 found,
  14 completed, 162 checked correct, 60 deliberate, 384 not checked (111 of them gated).
- Virtual calls compared only by count: 183 bodies (samples were loop unrolling or branch copies).
- Guest calls where the original leaves an integer argument register as it was on entry: 164 sites
  (correct under the shadow only if the body's own entry value is what the callee needs).
- Guest-call arguments declared `f64` where the original builds the value in single precision: 521
  (wrong only if the Rust computes the value in f64).
- About 400 sites take a local's address inside an `in_frame` closure: harmless for ordinary locals,
  wrong for a local pinned with `GuestLocal::at_frame` (its address must be taken before the closure).
- Remaining argument-register rows judged leftovers that the shadow already restores: about 100.

## Scene-sweep failures

The scene sweep (`scripts/rust-sweep.ps1 -Scenes`, lists in this folder's 2026-12-01 handoff:
boot to the map, power-ups, boss rooms and other areas through `--course w-l:area:entrance` with
0-based areas) called 1,227 bodies the 147-course sweep never reached (4,805 in all). It ran on the
build of `38acf57`, before the last audit fixes, and these bodies failed (scene names: `e<rank>-<w>-<l>-a<area>-e<entrance>`,
`pu-<power-up>-<course>`). Many were edited by the later fixes (lemmy_tower, castle_kokoopa_demo1st,
roy_castle, remocon_cannon, mini_game_wire_mesh_mgr_obj, spike_top, iggy_wan_kusari_piece, dsys,
waki_fire, kopone): rerun the scene sweep to see which are left.

**Rerun 2026-12-02 (Claude on TRI-BEAST, build of the fixes below):** the 27 scene lines of
`scripts/scenes/a.txt`/`b.txt` that carried a not-held failure were rerun with the old list's 31
bodies in `-Set` at `-Budget 32`. Every one of those bodies that the scenes call now validates
(`validated>0, failed=0`) except the three below. Two fixes are in gated callees rather than in the
listed body (`0x80abdf80` behind `0x80abeeb0`, `0x806b9800` behind `0x806b9930`), so they had to be
re-checked through their caller.

- Fixed and re-checked (scene: body, cause):
  - `0x80196190` audio/ax.rs (the six power-up scenes): its `record[1]` guard tested the word as an
    `f32` (`< 0.0`); the original loads it as a signed word (`lwz 0xC(r1)` / `cmpi` / `bge`), so a
    negative status word skipped the `0x80275780`/`0x80267390` pair.
  - `0x80064030` objects/pipes/zoom_pipe_base.rs (e07): the two `fcmpo`+`cror` blocks each have their
    own overshoot test — `target <= current` adds the step and flips at `value >= current`, `target >
    current` subtracts and flips at `value <= current`. One shared `>=` test was wrong.
  - `0x807479e0`/`0x80747c30` enemies/waki_fire.rs (e09): the player mask at `0x80429CA8` is an `lbz`,
    not a word (see the class note below); `0x80747c30` then follows.
  - `0x807103d0` bosses/obj_kameck.rs (e13): the three `record` words and `0x808063A8` are converted
    with `xoris 0x8000` against the `0x43300000_80000000` bias at `0x807CCA90`, i.e. **signed**
    int→float; `read_u32(..) as f32` made `0xFFFFFFFF` 4.29e9.
  - `0x80b110f0` enemies/spike_top.rs (e17): the arguments are `(out, this)` — `mr r26,r3` is stored
    through at the end and every field is read from `r27` (`mr r27,r4`); the caller `0x80B11CF0` passes
    `addi r3,r1,16` / `mr r4,r30` at `0x80B11DFC`/`0x80B11E00`.
  - `0x800925f0` stage/eff_actor_mng.rs (e40): `0x80092370` is called `(owner, set, key, id, mode)` in
    `r3..r7` with `mode` sign-extended (`extsb r7,r30`), not `(key, set, owner, ...)`.
  - `0x800e7de0` engine/dsys.rs (e38): it reads `r13 - 0x58B0` (`0x80429DD0`, the scene), not the
    widget slot `r13 - 0x5880` (`0x80429E00`) the rest of the file uses.
  - `0x80abdf80` enemies/monty_mole_manhole.rs (e02): the same `0x80429CA8` byte mask, plus `extsb` on
    the virtual call's byte result (`read_u8(..) as i8 as i32`).
  - `0x80676f30` objects/pipes/dokan_cannon.rs (e26): the tables at `0x807C92F8`, `0x807C9308` and
    `0x807C9318` are `lfsx`/`lwzx` at `index * 4`, not `* 8`.
  - `0x8074e460` enemies/waki_togetekkyu.rs (e30): `r4` is the spawned actor (`mr r4,r3` after the
    callee), so `fn_8074e4b0`/`fn_8074e520` must return their `r3` and `fn_8074e460` must forward it.
  - `0x806b9800` bosses/kokoopa_search_fire.rs (e20): `0x801611C0`'s `r3` (the angle) is stored by
    both callers, so the body returns it instead of dropping it.
  - `0x800709c0` stage/bc.rs (e15): the probe `0x80070BA0` receives the entry `r3` (`param_3`), not
    `param_4`; passing the `+0x1035` byte as the layer word faulted at `0x30303031`.
- Resolved: the 27-scene sweep has been at **zero failing bodies** since `d8af6a4` (2026-12-03,
  "scene sweep to zero failures"), and `sweep-left34` re-verified 27/27 on 2026-12-04. The three
  entries below are kept as history.
- Still failing at the time (all three later fixed):
  - `0x80a04a90` enemies/buku.rs (e06, 18/32 calls). Measured on one call: `pos=(3401.25,
    -1408.5625)`, `vel=(0, 6, 0)`, `delta=(-111.25, 41.89, 1132)`, `scale=1.25`,
    `norm=(-0.0977, 0.0368, 0.9945)` (so `0x80170A00` does normalise to length 1), speed
    `(-0.122, 0.046)`. The difference is at `this+0xAC` and is about `(+2.05, -1.97)` — more than one
    frame's normalised speed — so something besides the final `0x8006CD40` moves the actor. Next step:
    log `pos` on the *failing* call (the first call of the scene is not the one that fails).
  - `0x80aaeb30` enemies/banzai_bill.rs (e40, 15/32 calls). First difference at `0x8120694C`:
    `0x3f800000` (1.0f) where the original leaves `0`. The body is register-faithful (all 20 calls
    compared) and `node` is already pinned to its own frame slot `r1+0x158`
    (`at_frame_unwritten`). Running the body alone with **every nested gated callee skipped**
    (`0x8016A170/150/1A0`, `0x80168180`, `0x8016EDD0/ECB0/EEF0`, `0x80064AF0`) still fails 15/32, so
    no nested Rust body is involved: the difference is produced by the body's own calls. The only
    remaining difference from the original is that the temporaries (`position` `r1+0x28`, `rotation`
    `r1+0x14`, `yaw/pitch/roll` `r1+0x10`/`0x0C`/`0x08`, the five `PSMTXTrans` destinations
    `r1+0x38`/`0x68`/`0x98`/`0xC8`/`0xF8`, `saved` `r1+0x128`) live in the guest-local arena instead
    of those frame slots, so a callee that caches or re-reads one of those addresses sees a different
    pointer. Next step: pin all of them with `GuestLocal::at_frame`, one buffer per slot.
  - `0x8004aac0` game/player.rs (8 scenes, 1 call each, panics). `fn_802dcbfc_target` now wraps its
    object adjustment in 32 bits (it used a 64-bit `usize`, so a negative `this` delta became a host
    address and the `usize` `GuestArg` impl panicked with "guest call argument is wider than 32
    bits"). With that fixed the PMF resolves to `0x800128B0` and the dispatched method faults at
    `pc=8`: `0x800128B0` is `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `bctr`, so the receiver — or
    the `+0x6F0` index that picks the `0x802FEA78` descriptor — is still wrong.


## Held files (for their holder)

These are the scene-sweep failures that were in a held file when the 2026-12-01 audit was written, so
nobody on the non-held side touched them:
  - `0x80047c40` player/player_base.rs: e33-03-22-a0-e2
  - `0x800651c0` actors/base/actor.rs: e07-04-38-a0-e6,e31-05-01-a1-e0
  - `0x8006ca80` actors/base/base_actor.rs: e27-06-04-a0-e1,pu-penguin-4-1
  - `0x8006cba0` actors/base/base_actor.rs: e03-03-03-a2-e0,e12-07-24-a0-e1,e14-04-24-a2-e4,e17-02-03-a2-e0,e18-06
  - `0x800a16a0` actors/base/enemy_base.rs: e15-03-24-a0-e5,pu-star-1-1
  - `0x800d0e90` (dAcPy_c, worldmap.rs): pause-1-1
  - `0x80128b00` (dAcPy_c, worldmap.rs): e02-06-38-a0-e1,e03-03-03-a2-e0,e05-06-22-a1-e1,e07-04-38-a0-e6,e08-05
  - `0x80130f40` player/player.rs: pu-penguin-4-1

Held-folder findings from the 2026-12-03 medium-body wave (recorded here, not applied by the
non-held auditor):

`src/player/` (holder: Jett's AI)
- `player/fire_ball_player.rs` `fn_8011ae90`: `0x8011AEB8 lbzx` + `0x8011AEC8 extsb` + `xoris
  0x8000` against `43300000_80000000` is the signed idiom; the table at `0x8042C1A0` is
  `01 ff 00 00 20 00 e0 00 04 00 fc 00 ...`, so index 1 is `-1`, not 255. Patch: read the byte
  as `as i8 as i32` and use `signed_to_double` (already imported).
- `player/ice_ball.rs` `fn_80123e60` / `fn_80123f30` / `fn_80123ff0`: the source vector is three
  floats - `0x80123E68 lfs f0,-0x59E8(r2)` (6500.0) ends up at `0x24(r1)`, after the 8-byte pair,
  and `0x80092370` copies all three. The bodies keep `[0u32; 2]`; patch to `[0u32; 3]` plus
  `source[2] = read_u32(SDA2_BASE - 0x59E8)`. The doc note at `ice_ball.rs:449` mis-identifies the
  LR save at `0x80123E6C` as that word and should be dropped.
- `player/n2_d_player.rs` `fn_80758880`: `0x80758904 extsh r28,r3` is the clamped aim and
  `0x80758994 sth r28,0xa(r1)` feeds the `psq_l`/sine, while the body uses the swept `angle` for
  `radians`; patch that line to `aim as u16 as f32 * ...`.
- `player/player.rs` `fn_8079b160` doc: the `cntlzw` test yields 1 when the byte is **zero**
  (the code already does `(flags == 0) as u32`); only the `# Returns` line is inverted.

`src/world_map/` (holder: DeepSeek V4.1)
- `world_map/player.rs` `fn_8079a7d0`: `0x8079A7EC mr r30,r4` saves the key and
  `0x8079A7FC bl 0x80775150` still has r4 = key; the body calls `abi_call1(scene)`. Patch to
  `abi_call2(rel(0x8077_5150), scene, id)`. Latent today (r4 happens to still hold `id`).
- Candidate: `world_map/sub_player.rs` `fn_8077ce20` reloads the `+0x60` vtable and its
  `+0x64`/`+0x6C` slots after `fn_8077cf60` (`0x8077CE54/5C/7C/84`); the body reuses the
  prologue copy. Identical unless a callee re-points `+0x60` (not resolved).

`src/framework/` (holder: DeepSeek V4.1)
- `framework/effect_manager.rs` `stage_effect_pool_init` (0x800931F0):
  `0x800932BC stw r4,0xc(r1)` / `0x800932CC lfs r0,0xc(r1)` reinterpret the word as a float, and
  `0x800E28A0` returns float bit patterns (`stfs`/`lwz` at `0x800E2A28..34`); the body converts the
  integer numerically with `low as f32`. Patch: `(f32::from_bits(low) as i32 as u32) & 0xFFFF`.

## Byte-width globals read as words (found 2026-12-02)

`0x80429CA8` is the active-player mask, and every reader in the image takes it with `lbz`; a
`read_u32` there tests the wrong byte and the wrong bit. Fourteen sites in ten files became
`read_u8(0x8042_9CA8) as u32`: `bomb_jr_c.rs`, `boss_koopa_jr_demo.rs`, `bowser.rs` (x3),
`junior_clown_car_b.rs`, `kokoopa_search_fire.rs`, `obj_kameck.rs`, `polter.rs` (x2), `flag_obj.rs`,
`strong_box.rs`, `cannon_pipe.rs` (x2), plus the `W120_DAT_80429CA8` constant in
`monty_mole_manhole.rs`. Each was confirmed `lbz` in its own listing before the edit. Every other
`read_u32` of a single-byte global deserves the same check.

Follow-up (2026-12-02, via the byte-width reconnaissance agent): three more sites, all confirmed `lbz`:
  - `src/objects/coins/coin_red.rs` `fn_80af15b0`: `DAT_80429CA8` (mask test).
  - `src/player/player.rs` `fn_80147700`: `SDA_BASE - 0x59D8` (= `0x80429CA8`).
  - `src/stage/battle_game.rs` `fn_8064bd80`: `0x80429CF8` — this one was worse than a read:
    `write_u32(… & 0xF6)` overwrote four bytes; corrected to `write_u8(… & 0xF6)` (`lbz` / `andi.` /
    `stb` in the listing).
The total is **18 read sites in 14 files** (the 14 above including `monty_mole_manhole.rs`, plus
`coin_red.rs`, `player/player.rs` and `battle_game.rs`; `waki_fire.rs` also keeps its already-correct
`read_u8`).


## 2026-12-03 batch (low/medium-confidence bodies, listing-only fixes)

### Second commit (same day): post-commit batch
### Third batch (same day): DVD inflate/allocator and ice
### Batches 4-9 (same day): stage/worldmap/ui/audio/enemies/objects
### Batches 10-14 (same day): 38 child-chain walkers and follow-ups

- **38 `+0x30` walkers** passed `read_u32(current + 0x30)` to their tail recursion. For the
  five-step probe-then-advance shape the listing reloads `lwz r3,0x30(r31)` where `r31` is the
  node probed last, i.e. the Rust `current` itself (same defect as `block_light::fn_806535e0`).
  The 31 probe-current bodies (`while probes < 4` + separate fifth probe) and the five `for 0..4`
  bodies were left alone - their child reload is correct.
- `game/stage.rs` `fn_800a5bb0` and `game/worldmap.rs` `fn_801300e0`: signed `2^52+2^31`
  conversions (`xoris 0x8000` at `0x800A5D30` / `0x8013021C`), not `u32 as f32`.
- `objects/blocks/prop_block.rs` four `+0x38D` sites: `extsb` before `0x8005F900`
  (`0x807272F0`), so the owner byte is signed.
- `enemies/blooper.rs` `fn_80a61e10`: fade addend and scale are `this+0x710` / `this+0x714`
  (`0x80A61E2C/44`). `enemies/cooligan.rs` `fn_80b00880`: `r3`/`r4` roles restored (arg1 owns
  `+0x10BC`, `+0x510`, the `+0x414` block; arg2 the `0x8009F630` query and its vtable).
- `ui/menu.rs` `fn_8017d520`: Hermite basis association (`A = inv*(t*t)`, `A2 = A*inv`).
  `ui/hud.rs` `fn_80021470`: `extsb` on the player index before `+0x675` (`0x800214C8`).
- `stage/gear_gyration.rs` `fn_8068e0b0`: the table nibble is bits 8..11 (`rlwinm 26,26,29`) and
  the `0xE4`-stride loop is one record back (`base + stride*(step-1)`, flags at `this+0x4A0+0xE4*step`).
- `objects/lifts/lift_ride_off.rs` `fn_806d5420`: `rlwinm 1,31,31` returns 1 for the negative
  case (`0x806D543C`), not `0xFFFFFFFF`.

- `stage/bg.rs` `fn_80077eb0`: the tile id is zero-extended to 16 bits (`0x800781F8 rlwinm 6,0,16,31`).
- `ui/menu.rs` `fn_8017a120`: mode 1's first search is `(4, 0x13)` (`0x8017A62C/0x8017A638`).
- `ui/lyt.rs` `fn_80185870`: glyph advance is a signed int->float (`0x80185B60 xoris 0x8000` + the
  `4330000080000000` bias).
- `audio/seq.rs` `fn_80273560`: `FUN_80265F60` receives the `+0x97` byte/127, not the previous
  iteration's result (`0x80273908..0x80273940`).
- `audio/ax.rs` `fn_801a3880`/`fn_801a48f0`: 26 gains/delays/envelopes are `lfs`/`stfs` fields
  (`0x108/0x134/0xF8/0x12C/0x140/0x144/0x20..0x28/0x8C..0x94/0xFC+4c`), not word conversions.
- `enemies/cheep_cheep_spawner.rs` `fn_8074c540`: a set `draw` flag sets mode 0 and jumps to the
  shared tail (`0x8074C7A4/0x8074C7A8`); it does not return.
- `enemies/bullet_bill.rs` `fn_80aa67a0`: the `variant == 1` size pair is (128,300) at
  `+0x318/+0x31C` and (0,0) at `+0x320/+0x324` (`0x80AA6AF4..0x80AA6B00`).
- `enemies/monty_mole.rs` `fn_80a36c10`: the burst arm runs only when `hit == 0` (`0x80A36D78`).
- `game/stage.rs` `fn_800909a0` (variant 2 Y is `0.8 + geo[0x1C]`), `fn_800a37f0` (divisor
  `0x802F081C` = 30.0); `game/worldmap.rs` `fn_801108d0` (sentinel is 0.0) and `fn_80127600`
  (the `0x79` pose vector); `game/bases.rs` `fn_807bec10` (`+0x6A0 == 3`).
- `objects/lifts/lift_normal_model_draw.rs` `fn_800c07b0`: `scale.x()+speed_target.y()` and
  `scale.y()+speed_target.z()` (`0x800C07E0/07E8/07EC`).
- `objects/coins/coin_red.rs` `fn_80af1200`: the drop table is `0x80B31300` (`0x80AF1310`); the
  sound path keeps `0x80B779C0`.
- `objects/mini_game_wire_mesh_mgr_obj.rs` `fn_806fd820`: the draw block carries a three-word
  colour triple (`0x806FDA38/58`), so it is six words.
### Batches 15-22 (same day): post-walker follow-ups

- `resource/archive.rs` `fn_802654f0`: the `descriptor+0x10` word **is** loaded
  (`0x80265638 lwz r0,0x10(r30)`) and feeds the signed `xoris 0x8000` + 2^52 bias idiom
  (`0x8026564C`), so it is `as i32 as f32`, not `u32`.
- `objects/blocks/slide_block.rs` `fn_80739300`: `0x80739360..0x8073937C` is `fcmpo` +
  `bc 4,0`/`bc 4,1`, i.e. `pitch != yaw`; the old `pitch < yaw && yaw < pitch` was always
  false (the value is dead after the store either way).
- `objects/lifts/nut.rs` `fn_80705c60`: `0x80705DB8 lis r0,0x3` builds
  `0x4330_0000_8003_0000`, so the addend is `0x30000`, not `0x38000`.
- `enemies/pokey_el.rs` `fn_80afcdd0`: `total`/`elapsed`/`ramp` are the signed `xoris 0x8000`
  idiom (`0x80AFCDE8`, `0x80AFCE20`) and `ramp` is a single-precision product truncated by
  `fctiwz` (`0x80AFCE10/14`), so the else-arm divisor is `(total - ramp)`.
- `enemies/wiggler_big.rs` `fn_80a0f8b0`: the five scale seeds live at `r1+8` and `r31` walks
  that slot by 4 bytes per holder (`0x80A0F8F0..0x80A0F938`), so a chain longer than five reads
  the guest stack; the body's Rust slice would panic. Now `GuestLocal::at_frame(8, scales)`.
- `bosses/boss_koopa_demo.rs` `fn_8065cb20`: the effect id is the low two bits of `i + j` -
  `0x8065D854 add` / `rlwinm 30,0,1` / `rlwinm 1,31,31` / `subf` / `rlwinm 2,0,31` (**rotate**,
  full mask) / `add` / `rlwinm 0,30,31`; modelling the rotate as `* 4` collapsed the id to
  `sign ? 1 : 0`, so three quarters of the grid spawned the wrong variant.
- `stage/battle_item.rs` `fn_8064cd60`: the slot-`+0x18` call is `(model, clip, &anim)` -
  `0x8064CEE4 addi r3,r30,0x3F0`, `0x8064CEE8 addi r4,r30,0x468`, `r5` the leftover
  `addi r5,r1,0x1C`; the body passed the model as its own clip.
- `bosses/junior_clown_car_b.rs` line 1715: `0x8069A060 xoris 0x8000` is the signed conversion
  (the shipped word is `100`, so inert; fixed for consistency).
- `enemies/crowber.rs` `fn_80a4ba20`: `0x80A4BB04 lha` + `0x80A4BB0C lhax` + signed `cmp`, so the
  current yaw must not be widened through `u16`; the table's entry 1 is `0xD000`, which made the
  `0x10`-rate blend re-issue every frame.
- `enemies/mechakoopa.rs` `fn_80ac1e10`: `0x80AC1E34 addi r0,r29,-1` and `0x80AC1EA4` return the
  full 32-bit value, so the countdown is `u32` (it returned `0x0000FFFF` instead of `0xFFFFFFFF`
  for `+0x5F8 == 0`).
- `enemies/common/ice_mng.rs` `fn_800b89b0`: the return is
  `(limit>>31) + bit31(value) + (limit >= value)` - `0x800B89E8 rlwinm 1,31,31`,
  `0x800B8A00 srawi 31`, `0x800B8A04 subfc` + `0x800B8A08 adde` - which is exactly the
  *signed* `value <= limit` as 0/1. The body subtracted `bit31(value)`, so it returned `-1`
  whenever `+4` was negative (the `-1 when the limit is negative` doc line was Ghidra's
  inference; there is no 3-valued result).
- `runtime/bt.rs` `fn_80229dd0` (high): `0x80229E04 stw r5,0x4(r3)` stores the **raw**
  `cursor + delta`, `0x80229E14 stw r5,0x0` stores the clamped one, and `0x80229E18
  lwz r3,0x4(r3)` returns the raw word; the body returned the clamped local.
- `resource/archive.rs` `fn_8026f2d0` (width-4 arm): `0x8026F3F4 extsh r30,r7` and
  `0x8026F40C extsh r0,r31` sign-extend both endpoints, and `0x8026F420 srawi r4,r4,16` is an
  arithmetic shift; the body used unsigned 16-bit endpoints and `wrapping_shr`.
- `resource/archive.rs` `fn_8026add0`: the fifth clamp's mirror is `+0xC8` (`0x8026AF04
  stfs f2,0x17C` / `0x8026AF08 stfs f2,0xC8`), and `0x8026AF0C/0x8026AF10 stw r4,0xC0` /
  `stw r4,0xC4` zero that pair (`r4 = 0` at `0x8026AEF8`); the body stored the clamp into
  `+0xC0` and never wrote `+0xC4`/`+0xC8`.
- `enemies/iga_puku.rs` `fn_80a825f0`: the state guard runs only when `+0x390 == 0`, then the
  **DIVE** query is `0x80A82644 bc 4,2` (skips RISE when DIVE matched) and **RISE == 0** returns 0
  (`0x80A82680 bc 12,2` -> `0x80A826D4 li r3,0`). The body required both to match, so it returned
  2/1 from states it should have rejected and never ran the band test in Dive/Rise.
- Resolved (was UNSURE): `bosses/iggy_castle.rs` `fn_80c02dc0` - the `lis r4,0x0` /
  `addi r4,r4,0` pair at `0x80C02E28` carries R_PPC_ADDR16_HA/LO relocations at cursors
  `0x2D3A`/`0x2D3E` for **module 2** (d_basesNP), section **6** (BSS, vaddr `0x80822900`),
  addend `0xCDF0` -> exactly `0x8082F6F0`. `work/reloc-at.js <rel> <base> <addrs>` reproduces
  this from the raw REL, so `rel(0x8082_F6F0)` in the body is right.
- Four `GuestLocal::new([0f32; 2])` slots that receive a **12-byte** triple: `0x8006CED0`
  stores `+0/+4/+8` (`lfs 0xB4/0xD8/0xB0/0xD4/0xAC/0xD0` then `stfs 0x8/0x4/0x0(r3)`) and every
  call site puts the target triple 12 bytes later (`0x80A1E8B8` with `0x10..0x24`,
  `0x80AD8858`, `0x80A428E8`, `0x80AF02F0/0x80AF02FC`). The third float wrote into the next
  arena local: `objects/blocks/block_angle.rs`, `objects/blocks/obj_rotation_block.rs`,
  `objects/coins/coin_angle.rs`, `objects/coins/red_ring.rs` (two slots) now use `[0f32; 3]`.
- `work/scan-guestlocal-out2.js` found **ten more** `[0f32; 2]` slots handed to
  `0x8006CED0` as `r3` (it stores `+0x8/+0x4/+0x0`): `bosses/bowser.rs` (four, both
  `p0`/`p1` pairs), `enemies/cheep_cheep.rs` (three `world`), `enemies/spike_ball.rs`
  (`point`, `pair`) and `engine/display.rs` (`position`). Each read of those variables is
  `[0]`/`[1]` (the z word is never read), so the slot is now 12 bytes and the rescan
  reports `sites 0`.
- `work/scan-guestlocal-any.js` (same idea for every element type and also for
  `platform::callN`) found three more: `objects/blocks/block_taru.rs` `fn_80654580`,
  `enemies/common/ice_mng.rs` `fn_800b8620` and `objects/blocks/da_en_rot_block.rs`
  (all `[0u32; 2]` receiving the 12-byte triple). The rescan reports `sites 0`.
- `objects/pipes/rot_dokan.rs` `fn_8072fd20`/`fn_8072fd90`: the step tables at `0x807CD670` /
  `0x807CD678` are read with `lwzx` and multiplied with `mullw` (`0x8072FD58/60`,
  `0x8072FDD4/E4`), so the words are read as `i32`; the old `as u8 as i8` happened to agree
  because the table is `{-1, 1}`.
- Rejected (dead `fmr` clamps, both arms write the value back): `enemies/shell.rs`
  `fn_8003a240` (`0x8003A2F0 fcmpo` / `bc 4,0` / `bc 4,1` / `fmr f0,f31` / `fmr f31,f0`) and
  `stage/ice.rs` `fn_80121990` (`0x801219E4` same shape). The Rust keeps the never-true test
  the exports print; behaviour is identical because the original swaps the registers twice.
- Rejected: `stage/rot_cannon.rs` `fn_8072e520` - the proposed swap of the quarter arms inverted
  `0x8072E600 cmpi r27,0` + `0x8072E614 bc 4,2` (branch when EQ **false**, i.e. `quarter != 0`).
  The shipped arms are `quarter && mode==0 -> skip 2..3`, `quarter && !mode -> skip 0..1`,
  `!quarter && mode==0 -> skip 3`, `!quarter && !mode -> skip 1`, which is what the body has.

### Batches 30-37 (same day): dvd, player, world map, bosses, audio, registry, os, engine

- `runtime/dvd.rs` `fn_801c6ff0`: the bias product is `lfs f4` + `fmuls f3,f4,f3`
  (`0x801C701C/0x801C702C`) then `fctiwz` (`0x801C7040`), i.e. a **single**-precision
  product; the body multiplied in `f64`.
- `runtime/dvd.rs` `fn_801d5740`: `0x801D57A4 li r3,-169` (0xFF57) + `and` + `ori 0x800`
  then `0x801D57C8..0x801D57D0` re-reads the half-word and writes `& 0xFF53`
  (`li r5,-173`). The body did one write with `& 0xFF53 | 0x800` and missed the second.
- `runtime/dvd.rs` `fn_801d62e0`: the ioctlv array's entry 0 is a pointer to the 8-byte
  `{dst,src}` header built at `r1+0x20` (`0x801D6324/0x801D6334`, stored by
  `0x801D6348 stw r9,0xF0` with `addi r9,r1,0x20`), so the array is
  `{&header, 8, len, 0xD8}`; the body passed `{dst, src, len, 8, 0xD8}`.
- `runtime/dvd.rs` `fn_801d68c0` and `fn_801d6b60`: the refill merge recomputes the cursor
  and countdown from the entry values (`0x801D69D4 subf r5,r12,r5` /
  `0x801D69D8 add r4,r4,r12`, and `0x801D6C84/0x801D6C88`); the bodies applied the
  per-byte increments *and* the merge total, subtracting `taken` twice.
- `player/player.rs` `fn_80137320`: `0x801373E8 extsh r30,r0` (XO 922) narrows the negated
  resampled angle to 16 bits, not 8 (`0x801373EC sth r30,0x100`); the `as i8` fed the wrong
  phase into `0x80237C40` whenever bits 8..15 of `-v` were non-zero.
- `player/player.rs` `fn_80137320` (the `unk_1dec >= 2` arm): `0x8013746C neg r0,r3` /
  `0x80137470 sth r0,0x104` stores the negated `0x800D2270` result, not the `+0x1DEC`
  counter.
- `player/player.rs` `fn_80130da0`: `0x80130DD8 lwzu r12,0x1464(r3)` makes `actor+0x1464`
  the receiver and its first word the vtable (`lwz r12,0x2c(r12)`); the body passed the
  vtable word as `this`.
- `player/py_demo_mng.rs` `fn_8005c410`: `0x8005C53C neg r3,r5` / `0x8005C540 or r3,r3,r5` /
  `0x8005C548 rlwinm r0,r3,1,31,31` is the MWCC `!= 0` idiom, not the sign bit; for
  `+0x14 == 1` the listing stores 1 (the body stored 0), which flips the second-player branch
  that gates on `== 1`.
- `engine/main_loop.rs` `fn_802e9d3c`: `0x802E9DA8 addic. r4,r3,-64` then
  `0x802E9DB4 bl 0x802E98B4` passes `header[0] - 0x40` as the payload read length; the body
  passed `header[0]`. The following `0x802EACDC(*buffer, payload, header[0])` does use the
  full length (that line was already right).
# Deferred (Not held, not fixed)
- RESOLVED 2026-12-06: `engine/main_loop.rs` `fn_802e9d3c` / `fn_802e9820` (and
  `fn_802e9874`, `fn_802e98a0`, `fn_802e992c`, `fn_802e9940`) now pass `r3 = 0x804256D0` to the
  handler slot with `call1`; the listing sets that base before every `bcctr`. See the
  2026-12-06 section.
- `engine/dsys.rs` `fn_800e69c0`: `0x800E6A78 addi r3,r30,2` returns `length+2` and the
  wrappers (`0x800E6DAC`, ...) tail-forward it, while the Rust returns `()`.
- `world_map/dokan_route.rs` `fn_807630c0`: the case-3 ramp is
  `(1.0 - (fade-next)/fade) * amplitude` in **single** precision - `0x807631F4
  lfs f1,-0x119C(r4)` with `r4 = 0x807D0000` is `0x807CEE64 = 3F800000`, and
  `0x80763228 fdivs` is single. The body used `0.0` (`0x807CEE5C`) and an `f64` division.
- `world_map/course.rs` `fn_807616e0`: the "huge" span is `fsubs` of the `2^52+2^31`
  double built at `0x807617A4..0x807617C8` and `lfd 0x807CEDD8` =
  `43300000_80000000`, i.e. exactly **0.0**, not `2^31`.
- `world_map/bubble.rs` `fn_8075dc40`: `0x8075DCC8 lfs f1,0x4(r3)` with `r3 = 0x80814798`
  is the 2.5 constant (`scale`), not `record+4`; `0x8075DCE0/0x8075DCE8` multiply
  `[r8+0x54]` into f2 and `[r8+0x58]` into f3 (both arms cross the pair relative to the
  body), and `0x8075DD44 lha r0,0x26(r3)` reloads the countdown from the halfword at
  `0x808147BE` (`3`), not the word.
- `world_map/bubble.rs` `fn_8075dd60`: `0x8075DDD4 lha r4,0x22(r4)` is `0x808147BA`
  (`1200`), a sign-extended halfword; the rise step is not the word at `0x808147B8`.
- `world_map/bubble.rs` `fn_8075e430`: `0x8075E4CC lha r4,0x28(r5)` is the halfword at
  `0x808147C0` (`20`), not the word `0x00140000` (1310720.0).
- `bosses/castle_boss_key.rs` `fn_8066cb40`: `0x8066CBF0 extsb r6,r0` sign-extends the
  descriptor byte before `0x800E20A0`; the body passed the zero-extended byte (differs for
  values >= 0x80 only).
- `bosses/castle_lemmy_ball.rs` `fn_80670fa0` / `fn_80671060`: `0x80671008
  lfs f0,-0x6EFC(r5)` with `r5 = 0x807D0000` is `0x807C9104` = 5500.0; `0x807D9104` is
  inside the string blob ("loop"). Both bodies read the string address as a float.
- `audio/ax.rs` `fn_801a1940` / `fn_801a1ba0` / `fn_801a1dd0`: the JAS mix-buffer block
  stride is `0x180`, not `0x60` - `0x801A1A9C mulli r0,r0,384`,
  `0x801A1AFC mulli r0,r0,384`, `0x801A1C04 mulli r0,r0,384`, `0x801A1F74/0x801A1F9C
  mulli ...,384`, and `fn_801a1dd0` programmes blocks 1/2 at `+0x180`/`+0x300` and
  zero-fills `0x480` bytes. A `0x60` stride aliases blocks 1/2 onto block 0.
- `audio/seq.rs` `fn_80274ce0`: the `mask & 8` slot is a raw word - `0x80274D1C
  lwz r0,0x1c(r4)` / `0x80274D20 neg` / `0x80274D24 stw r0,0x20(r8)` (no `stfs`) - and
  `0x80274DB8..0x80274DCC` is a signed-integer max over the loaded words, so the body's
  `f32` conversions changed the bits. Same body: the fields and the first argument of all
  four callees come from **r4** (`context`), while `r6` of `FUN_80274320` is `r3+4`
  (`0x80274DE4 addi r6,r28,4`), i.e. the two object parameters were used the other way
  round (latent; no caller yet).
- `resource/registry.rs` `fn_80163d40`: `0x80163D70 bc 12,2` jumps straight to the leaf
  when `filter == 0`, and `0x80163D88 bc 4,2` descends **without** the leaf only when
  `filter(node) != 1`; a filter result of 1 falls through into the leaf call
  (`0x80163D8C`), which then descends only if it returns 0 (`0x80163DA8`). The body had the
  leaf in the `else`, so every node the filter accepted was skipped entirely.
- `runtime/os.rs` `fn_80258ce0`: `0x80258E44 addi r4,r1,48` is the `0x80254110` output word and
  `0x80258EA4 addi r6,r1,48` passes that same slot as the 4th argument of `0x8025F390`
  (`0x8025F390` forwards `r6` as the third argument of `0x801C8B50`); the body passed a null.
- `runtime/os.rs` `fn_80253ed0`: `0x80253FD0 lis 0x4330` + `xoris 0x8000` against
  `0x8042E718 = 43300000_80000000` (2^52 + 2^31) is the **signed** word conversion, so the
  value is `(word as i32) as f32`, not `wave101_fixed_to_f32(word ^ 0x80000000)` (whose bias is
  2^52 only, leaving a constant +2^31 and always failing the `== 1.0` arm).
- `runtime/dvd.rs` `dvd_begin_transfer_801cf580`: `0x801CF674 addi r0,r3,1` /
  `0x801CF67C cmpli 0xD` / `0x801CF680 bc 12,1` return `1` untouched for step codes above
  `0xC`; the body's catch-all arm cleared `+0x0C` and ran `callback(0)` for those too.
- `runtime/dvd.rs` `fn_801d39c0`: `0x801D3A2C addi r3,r27,32` initialises the block mutex at
  `+0x20` (`fn_801d4460` locks `heap + 0x20`); the body used `block + 8`.
- `runtime/dvd.rs` `dvd_low_claim_context`: `0x801D2F74 lbz r7,8(r8)` / `neg` / `or` /
  `rlwinm 1,31,31` / `cmpli 1` / `bc 4,2` is the MWCC `!= 0` test on the whole busy byte, not
  `& 0x80`. Every builder writes `1` there and the completions clear it with
  `stb 0`/`stw 0`, so the `& 0x80` form made the "context busy" fatal arm dead code.
- `engine/dsys.rs` `fn_800e7ba0`: the four metric loads are `r2-0x6350`, `r2-0x634C`,
  `r2-0x6348`, `r2-0x6344` (`0x800E7BDC/0x800E7BE0/0x800E7C24/0x800E7C28`), i.e.
  `0x8042CD30..0x8042CD3C` = 224/384/168/448; the constants were `R2_BASE - 0x633x`, so
  the body read 0.0/-1.0/0.0/1.0 from `0x8042CD50..5C`.
- `enemies/gura_rock.rs` `fn_80a6cf40`: `0x80A6CFB4 cmpi roll,-0x2A00` + `0x80A6CFB8
  bc 12,1` leaves the clamp/Fall arm only when `roll > -0x2A00`, so the arm is
  `roll <= -0x2A00` (the body's `<` dropped the equality case and stayed in Wait).
### Batches 38-47 (same day): bob_omb, audio, ioctlv, bres, world map, stage, enemies, lifts, drive auth, ISFS

﻿# Batch 38-41 doc text (apply after the gate-w commit)
- `enemies/bob_omb.rs` `fn_80a28b60`: `0x80A28BC0 lwz r3,0x624(r31)` / `0x80A28BC8 bl
  0x8005F900` with r3 not reloaded - the player lookup takes the carrier index, so
  `+0x391` (and the `0x8042BB18` flag feeding `+0x1E7`/`+0x2D1`) came from player 0.
- `audio/ax.rs` `fn_801a55f0`/`fn_801a60c0`: the pitch field is `lfs` (`0x801A5610` /
  `0x801A60FC`), so `read_i32(...) as f32` made the byte length ~1e9 and the allocation
  always failed.
- `audio/ax.rs` `fn_801a5e90`/`fn_801a67a0`: every ladder field is an `lfs`
  (`0x801A5EA4/5EA8/5EBC/5EE4/5F00/5F1C`, `0x801A67C0/67C4/67D8/6800/681C/6838`), so the
  `read_i32(...) as f32` forms compared float bit patterns against the small sdata2 window
  and never started the note.
- `audio/ax.rs` `fn_801a8410`/`fn_801a8f30` (and their high twins `fn_801a8670`/`fn_801a91b0`):
  the phase field is `lfs 0x80` / `lfs 0x94` (`0x801A8530`, `0x801A906C`) before the
  `0x802DCC4C` conversion.
- `audio/ax.rs` `fn_801a88b0`/`fn_801a93f0`: the FIR history advances `0x10` per channel
  (`0x801A8B8C` / `0x801A96F0 addi r4,r4,16`), the taps are `lfs` (`0x801A8A58` /
  `0x801A95BC`), and the four cursor bumps per channel wrap back to the entry value, so the
  body must not store `third`.
- `runtime/dvd.rs` `fn_801d5180`: `0x801D5194 addi r8,r3,3` takes the descriptor from r3
  (`base`), not r4 (`heap`); the success tail returns `header` (`0x801D52C0 mr r3,r31`) and
  the three guards return 0 (`li r3,0` at `0x801D51AC/51E0/51F4`), which the caller
  `0x802B9B80` tests.
- `runtime/dvd.rs` `fn_801d6380` (both arms), `fn_801d6550`, `fn_801d6640`, `fn_801d6780`:
  the ioctlv descriptor array's input entries point at separate data buffers - `{a,b}` at
  `r1+0x20` and the count/iterator word at `r1+0x40` - with the array at `r1+0xF0`
  (`0x801D63E4/6404`, `0x801D6440/6468`, `0x801D6608/6614`, `0x801D6690/66B4`,
  `0x801D67E0/6804`). The bodies packed the data words into the array itself, so entry 0
  became `(a,b)` instead of `(&{a,b}, 8)`. `fn_801d6780` also has to write the post-call
  data word back (`0x801D6830/6834`).
- `resource/bres.rs` `fn_802336d0`: the NUL/`\n` exits return `src` directly
  (`0x80233714 mr r3,r28` / `0x80233718 b 0x80233794`); only the column-limit exit falls into
  the one-byte newline adjust at `0x80233768..0x80233774`. The body's `break` made a blank
  line return `src + 1`.
- `resource/bres.rs` `fn_802336d0`: the glyph blit's third argument is the table byte
  (`0x80233720 lbzx r5,r31,r0`, `r31 = 0x802F71E8`), not the character code; the table is a
  permutation (`'A' -> 0x12`, `' ' -> 0x25`).
- `resource/bres.rs` `fn_802308d0`: `0x8023090C xoris r3,r3,0x8000` + the 2^52+2^31 bias is a
  signed int->float conversion; the body used `count as f32` on a `u32`.
- `resource/bres.rs` `fn_8023d5f0`: `0x8023D794 cmpi r5,0` / `0x8023D798 bc 12,2` skips all
  twelve stores and returns 1 when `out == 0`; the body wrote through the null pointer.
- `world_map/map.rs` `fn_80775030`: `0x80775058 bl 0x800F32F0` runs with `r4` untouched since
  entry, and the callee uses it as the lookup key (`0x800F3304 cmp cr0,r4,r0` against each
  entry's `+0x50`); the body called it with `r3` only and the doc line claimed r4 was never
  read. Latent (no caller yet), but any caller gets the wrong record.
- `stage/bc.rs` `fn_80072440`: the two initial 1/16-cell trackers are seeded the other way
  round - `0x800725A0 mr r30,r28` (camera int, later `srawi r30,r4,4` and compared with
  `sample >> 4`) and `0x800725AC mr r29,r27` (scene word, compared with `slope_y >> 4`). The
  body seeded `coarse_x` from `last_x` and `fine_x` from `cell_x`.
- `enemies/common/fumi_check.rs` `fn_800a2870`: both tail guards were inverted - `0x800A2968
  bc 4,0` returns 0 when the speed is NOT below 0.0, and `0x800A2998 bc 4,0` returns 0 when
  `2 * -speed` is NOT below the table limit, so the function answers 1 only for
  `speed < 0 && 2*(-speed) < limit`. The body accepted the complement.
- `enemies/spiny_base.rs` `fn_8003e3e0`: the `0x8006CED0` out slot is 12 bytes (`stfs
  0x8/0x4/0x0`), not 8; the overflow was latent because `point` is allocated after the stray
  store.
- `objects/lifts/lift_seesaw.rs` `fn_806dc850`: the second clamp test is unsigned -
  `0x806DC90C cmpli r30,0xF` + `0x806DC910 bc 12,1` skips it for any unsigned step above
  0xF, so a step <= -0x11 (reachable from the `+0x4A0` arm's `-(step>>1)`, e.g. 127 -> -63) is
  kept; the body's signed `< 0x10` forced it to `+0x10`.
- `runtime/dvd.rs` `dvd_check_drive_authorization_801d0980`: `0x801D09DC lbz r0,0x319C(r3)` after
  `lis r3,0x8000` compares a **byte** with `0x81`; the body read a word and compared it with
  `0xFFFFFF81`, so the `0x7ED40000` offset was unreachable. The two low-level calls use
  `0x80395B40` (`0x801D09F0/0x801D0A00`, `0x801D0A9C/0x801D0AA8 addi r3,r3,0x5B40`), not
  `DVD_ERROR_LOG_BLOCK` (`0x80395A40`).
- `runtime/dvd.rs` `fn_801d8a60` / `fn_801d8b50` / `fn_801d8c70`: each ISFS wrapper dereferences
  the descriptor cell before the call (`0x801D8AAC`, `0x801D8B9C`, `0x801D8CB8 lwz r3,0x0(r27)`),
  so the op receives `*file`; the bodies passed the descriptor address. The open wrapper stores
  the caller's descriptor address at `context+8` (`0x801D979C stw r28,0x8(r31)`), and
  `fn_801db3b0` already used the fd-value convention.
### Batches 48-56 (same day): dvd settings, coins, mesh, walkers, nice_boat, world map

- `objects/blocks/block_staff_roll.rs` `fn_80a22b20`: `0x80A22B40 cror 2,1,2` (word `4c411382`)
- `objects/coins/capture_coin.rs` `stage_block_render_apply`: the third source vector is three
- `audio/ax.rs` `fn_8019d2d0`: the three `0x8019E2E0` calls and the `0x8019E940` call use the
- `audio/ax.rs` `fn_801a4180` / `fn_801a5280` / `fn_801a73e0` / `fn_801a8150`: the ramp ratio is
- `enemies/chain_chomp.rs` `fn_80b1e6c0`: the step table is **six** floats built on the stack
- `runtime/dvd.rs` `fn_801dbeb0`: the descriptor advance uses the record's total size
- `runtime/dvd.rs` `fn_801dc280`: the end-offset fix-up loop runs when `slot >= BASE+6`
- `runtime/dvd.rs` `fn_801dc420`: the directory entry is stored at `BASE + bias - 2*index`
- `runtime/dvd.rs` `settings_record`: the directory slot holds an end-offset table offset, and
- `world_map/killer_bullet.rs` `fn_80769f00` / `fn_80769ff0`: the table at `0x80816028` is
- `world_map/killer_bullet.rs` `fn_80769170` (high): same class - `0x807691B0 lha r4,0x4e(r4)`
- `world_map/island.rs` `fn_80766f20`: `0x80767070 fadds f1,f2,f1` then `0x80767074 fadds
- `enemies/buku.rs` `fn_80a05ac0`: the five-probe walk advances r31 four times
- `objects/coins/coin.rs` `fn_80a3fd70`: `0x80A3FDB0 rlwinm r5,r4,31,28,29` already yields the
- `objects/mini_game_wire_mesh_mgr_obj.rs` `fn_806fcff0`: `0x806FD008 rlwinm r30,r4,4,0,27` is
- `stage/nice_boat.rs` `fn_80701c10`: `0x80701C34 li r5,2` feeds the slot-`+0x08` call with a
### Batches 57-65 (same day): far_bg, dvd EXPH/fog, audio voices, objects, stage, world map

- `stage/nice_boat.rs` `fn_807020c0` (high): `0x807020C8 li r5,7` - same defect, now
  `vmethod2(..., 7)`.
- Twenty-four more five-probe chain walkers recursed one link too deep: the guest template probes
  five children but advances the cursor only four times (`lwz r31,0x30(r31)` x4 before the fifth
  probe), then reloads `[r31+0x30]` for the recursion - i.e. the fifth **probed** node - while the
  Rust `while depth < 5` loops advance five times, so `read_u32(VAR+0x30)` passed the sixth child.
  Bodies: `bosses/lemmy_foothold_main` `fn_806c7040`, `bosses/top_bg_for_castle_ludwig`
  `fn_807433a0`, `bosses/castle_lemmy_ball` `fn_80672e20`, `bosses/jr_clown_for_jr_c_demo`
  `fn_806a2090`, `bosses/jr_fire` `fn_806a8360`, `bosses/kokoopa_ball` `fn_806b6be0`,
  `bosses/koopa_fire` `fn_806bc410`, `bosses/koopa_jr_for_castle_demo` `fn_806be930`,
  `bosses/obj_larry` `fn_80714290`, `actors/base/actor_multi_state` `fn_80067c80`,
  `actors/base/actor_state` `fn_80067e40` (plus `fn_80067d60`'s tail call),
  `enemies/barnar` `fn_80a08260`, `enemies/mini_goomba` `fn_80a0f020`, `enemies/shell`
  `fn_8003c7f0`, `enemies/super_big_pile` `fn_8003d9d0`, `enemies/super_big_pile_left`
  `fn_80b093b0`, `enemies/super_big_pile_right` `fn_80b0a210`, `enemies/swoop` `fn_80a0d150`,
  `enemies/syncro_barnar` `fn_80b0b610`, `enemies/iga_kuribo` `fn_80a81b90`,
  `enemies/wiggler` `fn_80a73060`, `objects/blocks/block_base` `fn_80023a60`,
  `player/fire_ball_player` `fn_8011b300`, `stage/rot_objs_base` `fn_80062d00`.
  The earlier batch only matched a loop variable named `current`; `work/scan-walkers2.js` lists
  every remaining self-recursion by variable name.
- `audio/ax.rs` `fn_801a2b10`: `0x801A2C20 rlwinm r3,r0,16,16,31` keeps only the low 16 bits
  of the shifted sample rate, so the arm constants `+0x619`/`+0x5BA` cannot overflow into the
  rate; the body used the unmasked shift.
- `stage/nice_boat.rs` `fn_80702350`: `0x8070236C rlwinm r3,r0,1,31,31` extracts the sign bit
  as 0/1, not an arithmetic shift (`-1`); both callers only test zero, so no behaviour change,
  but the "otherwise `0xFFFFFFFF`" doc line was wrong.

- `runtime/dvd.rs` `fn_801d6550` (query arm) and `fn_801d66e0`: the ioctl vector is two words
  (`0x801D65B4/0x801D65C0` and `0x801D672C/0x801D673C` write only `r1+0xF0`/`0xF4`); the bodies
  allocated three and stored a phantom zero (arena-only, no behaviour change).

- `enemies/dokan_f_pakkun_up.rs` `fn_80a4f4b0`: `0x80152480` stores twelve floats
  (`0x801524A8..0x80152500 stfs 0x0..0x2C`), so the out slot is `0x30` bytes; the body sized it
  as eight floats, an out-of-bounds write into the arena (only words 3 and 7 are read). The
  sibling `dokan_pakkun_up` `fn_80a521f0` already used `[0u32; 12]`.
- `0x8006A4B0` stores only two floats (`0x8006A52C/534 stfs 0x4/0x0(r29)`), i.e. an 8-byte
  projection, not a 16-byte position copy. The comments in `jimen_big_fpakkun.rs`
  `fn_80a8f470`, `water_stream.rs` `fn_80b25020`, `kanitama.rs` `fn_80a9df40` and
  `water_paipo.rs` `fn_80b22540` say "16-byte"; their buffers are over-allocated and harmless
  (only `big_kanon.rs` uses the correct two words).
- `stage/ice.rs` `fn_801217c0` / `fn_80121b00`: the outgoing point is a 12-byte triple -
  `0x80121860/64/68 stfs` to `r1+0xC/0x10/0x14`, the third from `0x8012183C lfs -0x5AC4(r2)` =
  `0x8042D5BC` = 6500.0 - so the 8-byte slot made the callee read the next arena word.
- `stage/ice.rs` `fn_8011d930` / `fn_8011da30`: the final angle is `fmuls` then `fctiwz`
  (`0x8011DA08/0C`, `0x8011DA80/84`), so the product rounds to single before truncation; the
  bodies multiplied in `f64`.
- `world_map/sub_player.rs` `fn_8077c670` (states 9/11) and `world_map/player.rs` `fn_8079d3c0`
  (state 0x30): the screen halfword is `lhz 0x4` of the object at `[[0x8042A480]]` - the listing
  does two loads (`0x8077C8D0/0x8077C8E0`, `0x8077C974/0x8077C984`, `0x8079D71C/0x8079D724`) -
  while the bodies dereferenced once and read `+4` of the pointer cell.
- `enemies/hana_body.rs` `fn_800b7b10`: `0x800B7B34/38 addi r0,r4,1` + `xoris r0,r0,0x8000`
  against `0x8042C618 = 43300000_80000000` is the signed int->float idiom, so the count is
  `as i32 as f32`; the body widened the `u32` (differs from 0x8000_0000 up).
- `enemies/roulet_block.rs` `fn_80af7e80`: `0x80AF7ED8 rlwinm rc r0,r3,0,24,31` narrows the
  mode to a byte before the zero and `cmpli 0x1` tests; a return of e.g. `0x101` takes the
  `mode == 1` arm in the original.
- `enemies/snake_block.rs` `fn_80b05670`: `0x80B056E4 fadds f2,f3,f2` adds `0x38 + 0x40` first,
  then `0x80B056E8 fadds f0,f0,f2` adds the constant; the body grouped the constant with `0x38`
  (1-ulp class, same as `cloud.rs fn_80a3a000`).
- `runtime/dvd.rs` `fn_801c8370` / `fn_801c83d0`: the proposed `mode < 2` -> `mode >= 1` flip is
  wrong. `0x801C8378 cmpi r4,1` + `0x801C8388 bc 12,1` (branch when CR0.GT is set, i.e.
  `mode > 1`) jumps to `0x801C8398`, which is the `(mode & 6) << 19 | 0x30000` encoding; the
  `a`/`b` arm is the fall-through for `mode <= 1`. The bodies have exactly that split. (The
  auditor read `bc 12,1` as branch-on-LT.)
- `audio/ax.rs` `fn_801a3290`: the listing's position decode is `lfd f2,0x8(r1)` over
  `{0x43300000, r3}` (2^52 + position) and then **`0x801A32BC fsubs f2,f2,f3`** (primary
  opcode 59, the single-precision subtract) against `f3 = lfd` of `0x8042DF28` =
  `43300000_00000000` (2^52). Because `fsubs` rounds both operands to single, the position
  collapses to 0 for every argument below 2^29, while the body computes the exact f64
  difference. A patch to `f64`-accurate subtraction (proposed by the auditor) is therefore not
  provable from the listing, and the body's shape matches the rest of the chain (`fmuls`,
  `fdivs`). Needs a lockstep run through the caller `0x80263B90` before either form is chosen.
- `stage/far_bg.rs` `fn_80118dc0`: `0x80118E64 lwz r3,0x3C4(r27)` then `0x80118E68 lwz r0,0x0(r3)`
  / `0x80118E6C cmpi 0` / `0x80118E70 bc 12,2` skips the whole block (parent clips, the
  `+0x62C` anim block and the `vcall0(+0x1C)` at `0x80118F4C..5C`) when `record->first == 0`;
  the body tested `record != 0` and then ran `vcall0(0, 0x1C)` on a null clip.
- `runtime/dvd.rs` `fn_801d4380`: the EXPH free record is
  `{u16 tag@0, u16 0@2, u32 size@4, u32 prev@8, u32 next@0xC}` with
  `size = end - (record + 0x10)` (`0x801D43F0 addi r0,r6,16` / `0x801D43F8 subf` /
  `0x801D4400 stw r0,0x4` / `0x801D4404 stw 0,0x8` / `0x801D4408 stw 0,0xC`); the body put the
  size at `+8` with the wrong bias and zeroed `+0x10`/`+0x18` inside the free space.
- `runtime/dvd.rs` `fn_801d39c0`: `0x801D39D8 li r0,0` / `0x801D39DC rlwimi r0,r7,0,24,31` /
  `0x801D39F0 stw r0,0x38` writes the whole flag **word** (low byte only set); the body wrote a
  single byte and left `+0x39..0x3B` stale, though `fn_801d4460` tests `heap + 0x38 & 4`.

### Fourth batch (same day): stage/worldmap/block_taru

- `game/stage.rs` `fn_800bef00`: `lower_y` is `-pitch` - `0x800BF0A8 fadds f1,f5,f0`
  (pitch + pitch*cols) then `0x800BF0BC fsubs f1,f0,f1`; the body used `height - (...)`,
  writing -48 instead of -8 for four columns.
- `game/worldmap.rs` `fn_80143c30`: the `ride2 & 0x0800_0000` block requires `+0xEC < 0`
  (`0x80143D58 fcmpo` + `0x80143D5C bc 4,0`); the body had `>= 0.0`.
- `objects/blocks/block_taru.rs` `fn_80655360`: `r29 = 1` iff `x < 0` (`0x80655488 mfcr` /
  `rlwinm 3,31,31` extracts CR0.EQ = `x >= 0`, then `cntlzw`/`rlwinm 27,5,31` inverts), and
  `xori r5,r29,1` is the facing/table value; the body had `direction = (0.0 <= x)`.

- `runtime/dvd.rs` `fn_801d6f60`: a drained refill skips the `__ashrdi3` (`0x801D6FC8 b 0x801D700C`)
  and the `0x801D7024` test takes the finish tail (`0x801D771C`, which stores `+0x89C = acc`,
  `+0x8A0 = bits` and returns `[state+4]`, else `0`, else `-3`); the word loop no longer breaks on
  `value >= 0` into the Huffman half, and the negative test is literal.
- `runtime/dvd.rs` `fn_801d3e30`: the two header size fields are `end - (ptr + 0x10)`
  (`0x801D3EE0`, `0x801D3F64`); when the right split is skipped the free-space limit becomes
  `right_end` (`0x801D3F48 mr r30,r6`) for the memset (`0x801D3FAC`) and the `DU` size
  (`0x801D3FD4`); the function returns `base` (`0x801D4044 mr r3,r27`) while the free list keeps
  the header pointer `base - 0x10` (`0x801D4018/4024`).
- `stage/ice.rs` `fn_8011c310`: the `0x8006FA40` pair runs when the name test is **non-zero**
  (`0x8011C3E4`/`0x8011C41C bc 4,2 -> 0x8011C458`); the body had `if !named`.
- `stage/ice.rs` `fn_801214a0`: the probe stages three floats, the third being `player+0xCC`
  (`0x80121568 stfs f1,0x18(r1)`).

- `objects/blocks/question_balloon.rs` `fn_80111850`: the `0x80169F80` amount is `lfs f1,-0x5D0C(r2)`
  = 1.0 (`0x8011193C`), not the `-0x5D10` zero.
- `objects/blocks/question_balloon.rs` `fn_801102d0`: `+0x7A4/+0x7A8/+0x7AC` are `1.0`
  (`0x801103F8/0x80110400`), and the four `0x802F4B70` words start at `+0x320` (`0x80110470`),
  not `+0x800`.
- `game/stage.rs` `fn_800883e0` (`kind == 2` arm): stores the raw `record[0xC]` (`0x800887B0`), not
  the clamped depth.
- `game/stage.rs` `fn_800c9680`: width divides by the `+0x64..+0x6C` span and height by the
  `+0x68..+0x70` span (`0x800C97CC` / `0x800C97E4`); the two were crossed.
- `game/worldmap.rs` `fn_801177b0`: `middle` is `ceil(remaining/2)` (`0x8011786C/7C/84`).
- `runtime/dvd.rs` `fn_801cb4f0`: the ring slot for `idx == 0` is 5 (`0x801CB51C/528`).
- `resource/archive.rs` `fn_802b3b00`: record bases add the count group with stride 1, the textures
  base only has the two scaled groups, and the four 2-bit fields shift by 2/4/6
  (`0x802B3B6C/B74/B7C`, `0x802B3D54`, `0x802B3FE8..FF4`).
- `resource/archive.rs` `fn_8026d3b0`: every `+0x204..+0x21C` value also lands at its `-0x104`
  twin (`0x8026D490..0x8026D57C`).
- `audio/ax.rs` `fn_801a08f0`: A/B bank stride is `0x600` (`mulli ...,1536`), C bank `0x480`
  (`mulli ...,1152`); the body used `0x180`/`0x120`.

Crowd review of the `# Confidence: low` and `medium` bodies, one body at a time against its own
listing. Applied (and, where the body is called by a sweep, verified by the scene sweep):

- **The 48-byte `0x802DCBFC` forwarders dropped `r4`/`r5`.** The thunk is
  `mr r5,r3` / `mr r3,r4` / `addi r12,r5,K` / `bl 0x802DCBFC`, and the dispatcher ends in `bctr`, so
  the selected method receives `(r3, r4, r5) = (object, object, interface)`. `interface_call` can
  only set `r3`. A new helper `game::bases::interface_call_thunk(interface, object, offset)` forwards
  all three, and **783 call sites** were converted to it (`src/enemies/` 99, `src/objects/` 48,
  `src/bosses/`, `src/stage/`, `src/scenes/`, `src/hud/`, `src/engine/` …). Every converted site's
  thunk shape was checked programmatically against its own ELF (479 + 304 sites, 0 mismatches apart
  from 3 exceptions that were left as plain `interface_call`: `goomba_large_base.rs`
  `fn_80034060`, `lw.rs` `fn_806e3be0` use `addi r12,r3,K` with stale `r4`/`r5`; and
  `kaiten_houdai.rs` `fn_80a9b280`, which passes `(r3,r4,r5) = (actor, slot, interface)` and now
  uses `interface_call3` directly).
- `runtime/dvd.rs` `fn_801d4e80`: missing `r4` payload word, the `+0x3C` advance wrongly gated on
  `+0x38 & 1`, and the `0`/`1` return dropped.
- `runtime/dvd.rs` `SDA_DSP_STATE_PTR`: `r2-0x4DB8` (`0x8042E2C8`), not `r13-0x4DB8`.
- `resource/bres.rs` `fn_80238270`: sink is `(r3, r4, f1)`; both integer words are forwarded and the
  scale is single precision.
- `resource/archive.rs` `fn_8026dc40`: the table entry is a **signed** int→float conversion
  (`xoris 0x8000` + `43300000_80000000`); `entry as u32 as f32` turned negative entries into ~4e7.
- `runtime/os.rs`: `fn_80241c70`, `fn_80243000` (count holder vs table holder), `fn_802430c0`,
  `fn_80243b30`, `fn_80244190`, `fn_80248e00`, `fn_80250230`/`fn_80250710` — argument halves swapped;
  `fn_80250710` also ping-pongs `copy_base`/`prime_target` per chunk and starts `copy_base` at
  `0xE0000000`.
- `runtime/bt.rs` `fn_80226490`: both arena-error prints call `0x8015F730`, not the level-gated
  `LOG_1`. `fn_8022f350`: the `+0x2C` step store is missing, `rect[0]` must be written before the
  trial copy, and the main glyph context is five words with `first_pass` in word 4.
- `game/stage.rs` `fn_800cb740`/`760`/`780`: the wrappers force the two size selectors
  (`4,-1` / `8,-1` / `-1,0x89`) and forward their `r6` as the callee's texture word.
- `engine/main_loop.rs` `fn_802e8e90`: the dequeue copies **12** bytes, so the event is `[u32; 3]` and
  the "uninitialised" argument is event word 2. `fn_802e79c4`: the odd sine chain's base term is
  `0x802FE258 + fourth*0x802FE268` (its own innermost term), not `0x802FE218` (which the routine never
  loads).
- `audio/seq.rs` `fn_8027f890` and `fn_8027f7b0`: the lerps are evaluated in **double**
  (`fsub`/`fmul`/`fdiv`/`fadd`, Rc=0) and rounded once by the `stfs`; the transcription rounded at
  every step in `f32`. Both integer sides use the signed `2^52+2^31` bias.
- `enemies/bullet_bill.rs` `fn_80aab010`: the recursive frame gets `[current+0x30]`, not `current`.
- `enemies/buku.rs` `fn_80a03f40`: the player lookup takes the stored slot byte `+0x6CC`
  (`lbz`/`extsb`), not the loop index.
- `enemies/chikuwa.rs` `fn_80a32470`: the index is sign-extended (`extsb`) before the `+0x6BC` store.
- `enemies/mini_goomba.rs` `fn_80a0df00` and `enemies/piranha_plant_water.rs`
  `fn_80b23960`/`fn_80b23ab0`/`fn_80b23be0`/`fn_80b23d30`: **an address was reinterpreted as a
  value** — `rel(CONST) as i32` / `as f32 as f64` where the listing does `lfs` of the word at that
  address (60.0 and 4.0 respectively).
- `stage/bg.rs` `fn_80079e80`: five tile-stream halfwords are `lha`/`lhax` (**signed**); reading
  them as `u16` dropped the sign the `w101_bias` conversion needs.
- `objects/items/springboard.rs` `fn_80a969c0`: the cell arm stores `-1` (`li r0,-1`), not
  `cell-1`.
- `objects/coins/eat_coin.rs` `fn_8010ff70`: five unrolled probes, not six.
- `resource/bres.rs` `fn_80236880`/`fn_80237610`: the two coordinate words are converted with
  `lwz` + `xoris 0x8000` against the `0x43300000_80000000` bias (`0x8042E470`), i.e. **signed**
  int→float, and the bodies also copy `queue[0]` into `stream+0x48` before `0x8022D9A0`.
- `bosses/boss_koopa_demo.rs` `fn_8065c260`: the y ceiling uses `96.0` at `0x807E7368`
  (`42C00000`); the transcription read the next word (`2624.0`).
- `bosses/jr_clown_for_player.rs`: five `read_u8(actor_method0(rider,0x6C))` sites are sign-extended
  in the original (`extsb`).
- `stage/bg.rs` `fn_80079780`: the two halfwords are `lhz` + `xoris` (unsigned); `fn_8007e0e0` sums
  right-to-left.
- `game/bases.rs` `fn_807a6b20`: **both** `+0x378` terms start from `camera+0x38` - `0x807A6B9C`
  reloads `f4 = camera[0x38]` before `0x807A6BAC fadds f0,f4,f0`. The earlier "adds the
  `0x807D0580` base" reading was wrong and made the body fail its lockstep check (the first
  differing word was `object+0x378`).
- `game/stage.rs` `fn_800b7290`: the value argument is `(s16)record[0xA]`, not the record pointer.
  `fn_800ca5c0`: the six per-node calls are `0x80166F10(node, 0)` (f1 = the `r2-0x6748` constant) and
  `0x80166EF0(node, 0)` (f1 = the variant pitch), not `0x801680E0`/`0x80168FE0`; and the variant
  mapping is `1→1.0`, `2→2.0`, default `0.0`.
- `objects/coins/coin.rs` `fn_80a3f7a0`: `(0x6F8 + parent) + 0x61C`, not `(0x61C + 0x6F8) + parent`.
- `runtime/init.rs` `os_init`: the date check compares a byte with the full `required>>16` halfword.

### Late 2026-12-03 additions (second and third audit waves)

- `objects/group_id.rs` `fn_8068f220`: the `0x802DD1EC` u64 result is stored
  high-word-first (`0x9D20` gets `r3`, `0x9D24` gets `r4`, since `u64 = (r3<<32)|r4`); the body
  had the two halves swapped in both arms.
- `objects/block_light.rs` `fn_806535e0`, `objects/hand_light.rs` `fn_80691250`,
  `objects/toride_kokoopa_demo.rs` `fn_80744910`: the tail recursion gets the node probed last
  (`current`/`object` after the fifth step), not its `+0x30` child - the listing reloads
  `lwz r3,0x30(r31)` where `r31` is that node (e.g. `0x80653694`).
- `objects/mini_game_wire_mesh.rs` `fn_806fba90`/`fn_806fc020`: the `0x4000` test is on
  `abs(heading)` (`bl 0x802DE514`, the branchless `srawi/xor/subf` at `0x802DE514`); headings in
  `0x8000..0xBFFF` were mishandled.
- `objects/mini_game_wire_mesh_mgr_obj.rs` `fn_806fd510`: the `+0x5C` pair takes the first
  colour in `r4` (`addi r4,r1,12` = `0xFFFF44FF`-style word) and the second in `r5`; the body
  passed them reversed.
- `player/player.rs` `fn_8012ee20`: the first `0x801690E0` gate loads `r2-0x5848` = `0x8042D838` =
  **12.0f**; only the later gate (`0x8012EF44`) uses `-0x5844` = 20.0.
- `player/player.rs` `fn_80132df0`: `0x801396C0` is called with `r3` still `this`
  (`0x801396EC addi r3,r3,0xEA4`), so it takes the object as a third argument; the old call
  dropped `r3` entirely.
- `player/player.rs` `fn_8012ae60`: the model's `0x8C`/`0x84` slots take one `f1` operand - `1.5`
  at `0x8012AF68` (`r2-0x58A4`), `0.0` at `0x8012AFAC`, `0.5` at `0x8012B01C`; two `vcall0`s
  dropped it.
- `bosses/boss_koopa_demo.rs` `fn_80661070` state 4: `0x80661854 and r5,r21,r5` stores `90 & mask`,
  not all-ones, so state 12 is armed to `90` and only fires once `+0x3D0 >= 90`.
- `bosses/boss_koopa_jr_demo.rs` `fn_80663290`: `cntlzw` + `rlwinm 27,31,31` extracts bit 5 of
  `clz(v)`, which is 1 only for `v == 0` - the existing `== 0` test was correct.
- `bosses/bowser.rs` `fn_80c23680`/`fn_80c239c0`: the step argument is `lha` of
  `0x80C613FC`/`0x80C61D98` (halfword `0x0400` = 1024); reading the full word gave 0x04000000.
- `stage/b_gpolygon.rs` `fn_80649010`: `rlwinm 12,28,31` is `(flags >> 20) & 0xF` and
  `rlwinm 8,28,31` is `(flags >> 24) & 0xF` (pinned by `fn_80648300`'s `8,28,31` ->
  `>> 24`); the body read `>> 16`/`>> 20`.
- `stage/mask_mng.rs` `stage_point_section_code`: `0x800CD4EC rlwinm r4,r0,0,24,31` masks the
  section id to 8 bits before `0x8008E620`.
- `stage/bg_actor_manager.rs` `fn_8007e860`: the cell index reaches `0x8007E7F0` as a
  zero-extended 16-bit value (`rlwinm r4,r5,0,16,31`), not a sign-extended `i16`.
- `enemies/mist_man.rs` `fn_80ac95d0`: the `0x80AC978C` gate is the `mullw.` product of the yaw
  latched at `0x80AC96DC` and the new yaw (`bc 12,1` skips when it is positive), not the new
  sign alone.
- `enemies/manta.rs` `fn_806f0140`: `stfs f5` writes `0x807CC004` (1.0) to all of
  `+0xDC/+0xE0/+0xE4`; `0x807CC000` (-0.002) only reaches `+0x114`.
- `enemies/wiggler_big.rs` `fn_80a107b0`: the fifth seed is `lfs` of `0x80B2ADB0` (12.0), not the
  word reinterpreted as an integer-valued float.
- `game/worldmap.rs` `fn_80142f20`: `0x80142F44 bl 0x8012DBE0` runs with `r3` still the `player`
  argument (the callee starts `lwz r3,0x2a78(r3)`); `fn_80146d00` likewise calls `0x8004DD00` with
  `r3 = param_3` (`0x80146D20 mr r31,r3`). Both used `call0_u32`.
- `objects/items/stock_item.rs` `fn_80642a20`: `+0x890` is a four-word per-player array
  (`0x80642B34 addi r28,r28,4` and `0x80642BF4 stw r29,0x890(r27)`), so both arms store at
  `this + 0x890 + 4 * player`.
- `objects/lifts/remocon_balance.rs` `fn_806cfd00`: the cleared window is `slots[0..3]`
  (`addi r4,r1,8` then `addi r4,r4,8`); the body read `[2..5]`.
- `objects/pipes/dokan_cannon.rs` `fn_806765b0`: the `f1 == 1` / `f0 != 0` arm adds the **pitch**
  (`0x80676730 fadds f1,f5,f1`, f5 = 16.0); only the `count*2+1` arm adds `eight`
  (`0x8067681C`).
- `stage.rs` `fn_800bea00`/`fn_800bf7d0`: rejected - `rlwinm 1,31,31` extracts LSB bit 31 (the
  right-shift-by-31 form), so the existing `wrapping_shr(31)` is correct. Verified numerically:
  `rlwinm(x,sh,mb,me)` selects input bits `(31-sh)..(32-sh-me+mb-1)` for low masks.
- `hud/dfukidashi_info.rs` `fn_800b2070`: visible kinds are `3..8` and `0x11..0x12`
  (`0x800B20C0..0x800B20F0`: `cmpi 3`, `cmpi 9`, `cmpi 17`, `cmpi 19`, `cmpi 22`), not `0x13..0x15`.
- `scenes/sc_stage.rs` `fn_807b8c50`: the fifth selector is `1` (`0x807B8C68 li r7,1`).
- `scenes/sc_stage.rs` `fn_807b8cb0`: the three name groups are `.blight` (`0x807D_0828` ->
  `0x807AC270`), `.blmap` (`0x807D_0884` -> `0x807AC260`) and `.bfog` (`0x807D_08E0` ->
  `0x807AC280`); the first and third table reads were cross-wired.
- `scenes/sc_world9_de_mo.rs` `fn_807b08b0`: the second geometry call (`0x802BFFF0`) re-reads the
  **raw** height/width from the screen (`0x807B09B8 lhz 0x4/0x6`); only `0x802BF420` gets the
  scaled height.
- `game/bases.rs` `fn_807a6b20` (again): the `+0x378` write is `camera[0x38] + scale*camera[0x40]`.
- `engine/main_loop.rs` `fn_802e0bf0`: the four converters are handed `scratch_end` itself
  (`0x802E0FE0 addi r3,r1,640`), not `scratch_end + 1`; the length is `(r1+0x27F) - produced`
  (`0x802E1014`), so the `+1` produced a short field and a stray byte at `base+512`.
- `engine/display.rs` `fn_800d6460`: `0x80168080` returns in `f1` (`0x800D64C8 fmr f2,f1`), so the
  virtual call is `(f1,f2,f3,r3,r4)` = `w99_call_f64x3_u32x2`; the body passed the transform as a
  `u64` in `r3:r4`, pushing `this`/`row` out of place.
- `objects/fire_ball_base.rs` `fn_800410f0`: two stacked records - six `0.6` words at `r1+0x10`
  (`r7`) and `{x, (f32)value, 5500.0}` at `r1+0x28` (`r4`); the body sent a 7-word record and a
  one-word `r7`.
- `objects/blocks/wood_box.rs` `fn_80b29450`: the effect vector lifts `y` by `+0x720`
  (`0x80B29650 fadds f0,f2,f0`); the `16.0` drop belongs to the separate plain position handed to
  `0x80092830`.
- `enemies/wiggler.rs` `fn_80a70f40`: naming only - `0x80237C40` is the cosine and `0x80237BD0`
  the sine (interleaved table `0x802F74A0`, entry 0 = 0.0); the emitted code was already correct.
- `objects/lifts/lift_slide_kinoko.rs` `fn_806dd730`: the `+174` arm tests bit **4** of the
  `+4` word (`0x806DD760 rlwinm 28,31,31`), not bit 3.
- `objects/lifts/line_train.rs` `fn_806ed0f0`: `cror 2,1,2` + `bc 12,2` continues the walk while
  `distance >= span`, so the flagged cart is the first with `distance < span`; the test was
  inverted.
- `stage/bg.rs` `fn_8007bef0`: the second `0x8005ED90` out-buffer is `r1+0x14` and `+0x90060`
  receives its **second** word (`0x8007BFF0 lfs f3,0x18(r1)`, `0x8007C008 stfs f3,0x60(r4)`), so
  the field is filled from slot 1; the body stored slot 0.
- `stage/da_mask.rs` `fn_80125cc0`: `0x80057CD0` is called with the player returned by
  `0x80125F10` (`0x80125CE4`/`0x80125CE8`, no reload of `r3`), not the raw object.
- `stage/far_bg.rs` `fn_80116c00`: `rlwinm 1,31,31` + `add` + `srawi 1` is
  `(count + (count & 1)) >> 1`, i.e. ceil(count/2), at both the step (`0x80116C28`) and the
  `+0x5F8` cursor (`0x80116CE0`); the body used truncating `count / 2`.
- `enemies/podoboo.rs` `fn_80a2ec00`: the lower band arm's sound `16` sits at the actor's own
  height (`0x80A2ED88 lfs f2,0xb0(r30)`), not at the candidate value.
- `game/stage.rs` `fn_800bfaa0`: the body takes five arguments - `0x800BFAB0 mr r31,r6` keeps
  `a4` for the second callee while `0x800BFAB4 mr r6,r7` sends `a5` to `0x800BEF00`.
- `game/stage.rs` `fn_8008a090`: the destination is `r3` (`0x8008A0BC mr r31,r3` then
  `0x8008A1D8/F0` reuse it); the body wrote its second (i.e. `r4`) parameter.
- `game/player.rs` `fn_800439b0`: the player mask arrives in `r4` (`0x800439D0 mr r29,r4`), not
  `r3`.
- `game/player.rs` `fn_80068de0`: the low byte's mask is built first (`0x80068EDC lbz r3,1`) and the
  high byte's second (`0x80068EE8 lbz r26,0`), so the **high** byte wins; the body had the two
  arms swapped.
- `objects/blocks/pow_block.rs` `fn_80724c00`: `+0x170` (`cc().unk_28`) gets `1.0 + 0.5*[+0x478]`
  and `+0x16C` (`cc().unk_24`) gets `1.0 + 0.5*[+0x474]` (`0x80724C44`/`0x80724C48`); the two
  half-extents were crossed.
- `enemies/crasher.rs` `fn_80a48ba0`: the three state queries are `r31+0x10` = `WALK`
  (`0x80A48C6C`, `0x80A48D10`, `0x80A48D78`) and the first write is `r31+0xD0` = `ATTACK_JUMP`
  (`0x80A48C94`); the body used `ATTACK_WALK` / `TURN`.
- `enemies/mist_man.rs` `fn_80ac9ff0`: both conversions pass the `li r29,0` zero against the
  `0x43300000_80000000` bias at `0x80B30608`, so the rate is `0.0`, not the bias word reinterpreted
  (`0x80ACA03C..0x80ACA080`).
- `game/stage.rs` `bg_tile_run_fill`: the scan pointer is `data + position`, not `data +
  position - 1` - `0x800857AC add r6,r5,r30` re-derives it each iteration and the exit at
  `0x800857E8` tests `data[position]` for `0xFF`; the old form read the discarded separator
  (or `data-1` when `position == 0`).
- `stage/chukan_point.rs` `fn_806752a0` and `fn_80675090`: the `+0x14D4 + 1` conversion is the
  **signed** `2^52 + 2^31` idiom (`0x80675304 xoris 0x8000` + `lfd 0x807C9270`; `0x8067516C`
  likewise), so the body needs `as i32 as f32` rather than `as f32` (latent for 0xFFFFFFFF).
- `enemies/bullet_bill_spawner.rs` `fn_80748d50`: `0x80748DF0 lwz r4,-0x6200(r4)` loads the
  camera pointer from `0x80429E00` and `0x80748E00/E08` read its `+0x40`/`+0x38`; the body read
  the absolute words `0x80429E38/0x80429E40` and added them in the other order.
- `enemies/large_kuribo.rs` `fn_80ab7e50`: the corner sub-effect index is `oris r4,r31,0x100`
  (`0x80AB7ED8`) = `1 << 24`, not `1 << 20`.
- `enemies/big_kanon.rs` `fn_80a9f460`: the effect name is `0x80B52818`
  (`0x80A9F514 lis 0x80b5` + `addi 10264`), not `0x80B516E4` (same bytes, wrong address).
- `enemies/wrturn.rs` `fn_80b27ce0`: the tile id is `lhzx` (`0x80B27D58`), a zero-extended
  halfword; `read_u32` also swallowed the next table entry.
- `enemies/rotarion_ghost.rs` `fn_80af6cd0`: `0x80168180` fills a 12-word matrix and the body
  must read words 3/7/11 (`0x80AF6DBC lfs 0x64(r1)` from base `r1+0x38`), not 0/1/2; the
  three-word buffer was also a 36-byte overflow of the callee's destination.
- `scenes/sc_boot.rs` `dsc_boot_update_controller_info`: after clearing `+0x101` the original
  re-opens the interface (`0x8015C970 addi r3,r30,0x74` / slot `0x28`) and re-queries the
  `0x80377548` event (`0x8015C984..0x8015C9A8`); that fresh value gates `CONTROLLER_INFO_2` vs
  `NAND_COMMAND_END`. The body tested the earlier `event`, making the NAND arm dead.
- `stage/remo_door.rs` `fn_80728550`/`fn_80728630` and `stage/remo_slide_door.rs`
  `fn_8072a270`/`fn_8072a310`: `0x800B5C50` returns the pad halfword in the **high** half
  (`0x800B5C54 rlwinm r3,r0,16,0,15`) and callers extract it with `rlwinm 16,16,31`; `as i16`
  truncated the always-zero low half, so the `> 0x1FFF` / `< 0x1001` doors never fired correctly.
- `stage/rot_barnar.rs` `fn_8072ba10`: ends `0x8072BAB4 li r3,1`, so the body returns `1`.
- `objects/pipes/floor_dokan_eight.rs` `fn_8067fc80`: `texture_b` third pair is `(16.0, -2.0)`
  (`0x80680104 stfs f3,0x78`) and `uv_b` third pair is `(32.0, -80.0)` (`0x8068010C stfs f0,0x60`);
  the two words were exchanged. The body also ends `li r3,1`.
- `game/stage.rs` `fn_800b38d0`: `0x802DE514` is the branchless `abs` and gets `r3 = sign`
  (`0x800B38F4 mr r30,r3` / `0x800B38F8 bl`), and the `0x800B3934 fmuls` is single, so the
  product rounds to `f32` before `fctiwz`.
- `game/stage.rs` `fn_80081960`: the status arms store `8` (`0x80081A30/70/84 li r3,8`), and the
  body must return `new_status` (the caller at `0x800774D0` consumes `r3`).
- `game/worldmap.rs` `fn_80111660`: the proximity test is `dx*dx + dz*dz >= 1.44`
  (`0x801116E4 fmuls f2,f3,f3` / `0x801116E8 fmuls f1,f1,f1`), not a rescaled sum.
- `enemies/bill_blaster.rs` `fn_80aa0bb0`: `0x80162510` gets the value `0x80AA0340` returns
  (`0x80AA0BFC/0x80AA0C04`, no reload) - a linked child via `0x801625B0`, not the actor.
- `objects/coins/coin_volt.rs` `fn_80a45280`: the flag update is a byte RMW
  (`0x80A4530C lbz` / `0x80A45310 ori` / `0x80A45314 stb`), not a word store.
- `objects/lifts/rail_poly_child.rs` `fn_80aec610`: the slot byte is sign-extended before the
  add (`0x80AEC6A8 extsb`), so the `-1` sentinel writes `+0x721`.
- `stage/intermittent.rs` `fn_806952d0`: `rlwinm rc` + `bc 4,2` at `0x8069541C/20` skips the
  retire when bit 0 is **set**, so `fn_80695580` runs only when it is clear.
- `game/stage.rs` `bg_unit_contains_point`: eleven fields are `lfs` floats, not integers widened
  to `f32` (`0x800806AC lfs 0x58`, `0x800806B0 lfs 0x5C`, `0x800806F4 lfs 0x90`, `0x80080724/38/48/60`,
  `0x8008077C/84`, `0x80080814/18/3C/40`); the body used `read_i32(..) as f32`.
- `game/stage.rs` `collision_area_pair_ellipse_resolve`: the angle call is `(dx, |dy|)` -
  `0x8008CE84 lfs f1,0x14(r1)` (dx) and `0x8008CE7C/88 fabs` of `[0x10]` (dy); the body passed
  `(dy, |dx|)`.
- `game/worldmap.rs` `fn_801430e0`: `0x8014311C bl 0x8012DBE0` keeps `r3 = owner`, so the player
  query needs the owner argument (`call0_u32` left `r3` stale).
- `game/worldmap.rs` `fn_80143410`: `0x80143434 bl 0x8012DCC0` keeps `r3 = object` (same class).
- `game/bosses.rs` `fn_80c516e0`: descriptor word 4 is `fctiwz` of the float at `0x80C6C1A4`
  (`0x80C51738 lfs` / `0x80C51740 fctiwz` / `0x80C51774 stw`), i.e. 50; the body stored the
  float bit pattern.
- `objects/items/item_ivy.rs` `fn_80a8b0c0`: both guards are inverted - `bclr 4,0`
  (`0x80A8B0F0`) returns on `diff >= limit` and `bclr 4,1` (`0x80A8B118`) on `diff <= limit` -
  and the side-3 arm negates the difference (`0x80A8B0F4 fneg f1,f1`) before the tail call.
- `stage/torchi_light.rs` `fn_807436c0`: `+0x318/+0x31C` get `0x807CE2FC` (96.0), `+0x338`
  gets `0x807CE304` (128.0) + `0x8042BB0C` (256.0), `+0x340` gets `0x807CE300` (160.0) +
  `0x8042BB08` (80.0). The body swapped the two constants and read the unmapped `0x8043BB0x`
  words instead of `0x8042BB0x`.
- `stage/water_xinfinit_move.rs` `fn_807538e0`: the settled test is
  `(table[0] & +0x358) | (table[1] & +0x35C)` with `table = [0x8042A078]`
  (`0x807538F8..0x80753914 and r0,r5,r0 / and r4,r6,r4 / or.`); the mask words are live.
- `scenes/sc_crsin.rs` `fn_807b29a0`: the `0x8042_9F80` write (`0x807B2A68`) is inside the
  `[0x80315B98] == 0` arm - `0x807B2A24 bc 4,2` skips straight to `0x807B2A6C` otherwise; the
  body stored a stale word unconditionally.
- `stage/light.rs` `fn_800c0bf0` (the callee of the above): its second argument is also a
  pointer - `0x800C0C3C lwz r0,0x0(r29)` copies the word into a stack slot before `0x8025F440`;
  the body took the register as the colour word itself. Both ends now agree on `mColor&`.
- `enemies/cloud.rs` `fn_80a3a000`: the squared-length sum is `(x*x + y*y) + z*z`
  (`0x80A3A034 fadds f0,f1,f0`, `0x80A3A038 fadds f1,f2,f0`); the body grouped `z*z` first.
- `enemies/hammer_bro.rs` `fn_80a6efb0`: the middle band tail-calls `0x800B2EE0`
  (`0x80A6F000 b`), so it returns the callee value rather than the literal `2`.
- `stage/light.rs` `fn_800c0ae0`: the second `0x800C0BF0` argument is a pointer to a `-1` word
  (`0x800C0B94 li r0,-1`, `0x800C0BA4 stw r0,8(r1)`, `0x800C0BB8 addi r4,r1,8`), not the value
  `0xFFFF_FFFF` (which made the callee read guest address `0xFFFFFFFF`).

- `stage/cc.rs` `stage_area_overlap_x` / `stage_area_overlap_y`: the "a's span lies inside b's"
  test is a **success fast path**, not a rejection. Listing: `cror 2,0,2` then
  `bc 12,2,0x8008D74C` (`_x`) / `0x8008DB84` (`_y`), and those targets are the `li r3,1`
  write-back tails.
- `stage/ice.rs` `fn_8011dbb0`: the height compare loads `0x8042D5A4` = **-3.0f**, not
  `R2_5AD8_0_7` (0.7f); two sites (`0x8011E0xx` band).
- `enemies/banzai_bill.rs` `fn_80aaeb30`: full frame-slot reconstruction - `position r1+0x28`,
  `rotation r1+0x14`, yaw/pitch/roll as **2-byte** `at_frame(0x10/0x0C/0x08, u16)` (the old 8-byte
  pair overwrote `rotation`), the five `PSMTXTrans` destinations at `0xF8/0xC8/0x98/0x68/0x38`,
  `node` as `at_frame_unwritten(0x158)`, `saved` at `0x128` with the two `*node = *saved`
  restores, plus the dead `0x1C` translation triple. This was the last failing body in the
  27-scene sweep (15/32 calls differed at `0x8120694C`); now 0 failed.
- `game/worldmap.rs` `fn_8013ad30`: the drop scale is the `0x8042B840` pose-table entry
  (`0x8013AF68 lfsx`), not `this+0xB0`; the `10.0f` argument is `r2-0x5900` (`0x8042D780`), not
  `r2-0x7514`.
- `game/worldmap.rs` `fn_801438a0`: the `row[0] != 0` guard is not in the listing (`0x801439D8`
  `bc 12,2` skips only on a zero call result; the loaded word is stored unconditionally).
- `game/worldmap.rs` `fn_8004ffa0`: one scalar `0x8042B874` (1.0f) scales all three words
  (`0x800500D0`), the probe vector is `shift - raw` (`0x80050110..38`), the height offset is
  **-32.0** (`0x8042B984`, not `-0.28`), the third `0x801C0BD0` argument is `0.0`
  (`0x80050214 fmr f3,f1`), and the early exit is `+0x40C > height` (`cror 2,0,2` + `bc 4,2`).
- `game/worldmap.rs` `fn_80154f60`: `x > limit` (`0x80155434 bc 4,1`), strict
  `x < limit + 50` (`0x80155450 bc 4,0`), and the `+0x90098` timer test runs when `< 0`
  (`0x80155608 bc 4,0`).
- `framework/capture_mng.rs`: the `0x8008B2E0`/`0x8008B500` thunks load `r2-0x70D8` =
  `0x8042BFA8` = **0.0f** (not `3600.0`) and set `li r8,1` (the body passed `0`).
- `enemies/chain_chomp.rs` `fn_80b1e320`: the `0x80B32588` table index is the `+0x5F4` word
  toggled at `0x80B1E42C`, not the actor's facing byte (`0x80B1E440`).
- `enemies/kild.rs` `fn_80aad010`: missing re-arm `+0xE1C = +0xE0C` (`0x80AAD0F8`); without it the
  retry delay is consumed once and never restored.
- `stage/make_shadow_tex.rs` `fn_8008b2e0` / `stage/draw_shadow_proj_map.rs` `fn_8008b500`: the
  `0x8008B2E0`/`0x8008B500` thunks **overwrite** `r8` with `1` (`li r8,1`) after loading
  `0x8042BFA8` (0.0f); the wrappers forwarded their own `a6` instead.
- Rejected (auditor misread `bc 4,1` as branch-if-GT): `enemies/bramball.rs` `fn_80a7ab90` and
  `fn_80a7aca0` already match the listing - `bc 4,1` after `cmpli ...,0x2` branches on
  **less-or-equal**, and the branch target is the success arm, so `verdict+1 <= 2` is right.


### Batches 66-74 (same day): audio voices, enemy traits, fog, objects, engine, runtime

- `audio/seq.rs` `fn_80273dd0`: `0x802740C4 mullw r0,r0,r0` squares the zero-extended `+0x8F`
  byte in 32 bits; the body used a `u8` product (bend = 16 gave 0 instead of 256), changing the
  note key for every voice with `+0x8F >= 16`.

- `audio/seq.rs` `fn_80273dd0` doc: the `flag` wording is inverted - `0x80273F4C bc 4,2`
  (branch when EQ is false) skips `mr r0,r28`, so `-1` is stored when the flag is **non-zero**
  and `value` when it is zero. The code (`request[3] = if flag == 0 { value } else { -1 }`) was
  already right; only the comment changed. The auditor's proposed arm swap was rejected.

- `enemies/common/enemy_ice.rs` `fn_80114ba0`: `0x80114BB4 bl 0x80114C40` runs with r3 still the
  incoming object (which the callee stores through at `+0x3EC`/`+0x430`/`+0x434`); the body used
  `call0`, so the bind ran against address 0.

- `enemies/common/enemy_ice.rs` `fn_80115360`: `0x80115374 bl 0x8006CD40` with r3 = object
  (`0x8006CD40` clamps `+0xE8`/`+0xF4`/`+0x11C` through it).

- `enemies/common/enemy_ice.rs` `fn_80114fc0`: `0x80114FD4 bl 0x80162590` with r3 = object, and
  the three stores are `r31`-relative, i.e. they write the **object** (taking the target's prior
  values); the body resolved the target with `call0_u32` and stored into the target.

- `enemies/spiny_base.rs` `fn_8003edd0` / `fn_8003f5e0`: `0x8003EDE8` / `0x8003F5F4
  bl 0x8006CD90` with r3 = this (speed clamp); both bodies used `call0`.

- `platform::fsubs(a, b) = (a - b) as f32` (and `fadds` likewise) computes the difference in
  **double** and rounds once; the file documents this as the interpreter's behaviour. So the
  recurring "`fsubs` of `2^52 + x` against a `2^52` bias collapses to 0" worry is wrong under
  the corpus model: the exact integer reaches the single result. That settles, as already
  correct, `world_map/course.rs fn_807616e0`, `scenes/sc_world9_de_mo.rs fn_807b08b0` and the
  `sub_player`/`player` screen-cell bodies. It does **not** excuse computing a *product* or
  *quotient* in f64 without per-operation rounding (e.g. `audio/ax.rs fn_801a3290`).

- `runtime/dvd.rs` `fn_801c8b50`: the first divisor is `proj+0x28 - 1.0`
  (`0x801C8BA8 lfs f2,0x28(r5)` / `0x801C8BAC lfs f0,-0x4E44` (1.0) / `0x801C8BB4 fsubs` /
  `0x801C8BBC fdivs`), not `proj+0x40`.

- `runtime/dvd.rs` `fn_801c8920`: the ortho flag is bit **3** (`0x801C8940 rlwinm r30,r3,29,31,31`);
  the perspective 0xEE payload is `a = (farz*nearz)/((farz-nearz)*(endz-startz))`
  (`0x801C89C4/CC/D4`) rather than `farz/(farz-nearz)`; and the ortho arm stores
  `(1/span)*(farz-nearz)` in 0xEE and `(1/span)*(startz-nearz)` in 0xF1
  (`0x801C8984..0x801C8994`), not the same value twice.

- `runtime/dvd.rs` `fn_801c8920` (second part): the ortho degenerate arm is not a bare
  "zero both slots" exit - `0x801C89AC` loads 0.0/0.5 into f3/f4, sets f31 = f3 and branches to
  `0x801C89D8`, so the normalisation loop runs with fsel = 0 and the body still emits
  `0xEF | (scale*0.5 & 0xFFFFFF)` and `0xF0 | 1`. The second loop guard is CR0.GT
  (`0x801C8A10 fcmpo`, `0x801C8A18 rlwinm rc r0,r0,2,31,31`), i.e. `value > 0`, not
  `value != 0` - the old form spun forever on a negative fog span.

- `objects/lifts/lift_slide_kinoko.rs` `fn_806ddba0`: `0x806DDCFC..0x806DDD08` is
  `lfs f0,0x714` / `lfs f1,0x24` / `fdivs f0,f31,f0` / `fmuls f0,f0,f1`, a single rounded
  quotient; the body divided in f64 and rounded to f32 a second time.

- Benign, not patched: `objects/pipes/move_pipe.rs` names the `1/256` constant
  `W103_ANGLE_SCALE_8042B8C0`, but the loaded slot is `0x8042B7E8` (`0x800445AC c022875c`,
  `0x8004467C c0028768`); both words are `0x3B800000`, so behaviour agrees and only the
  annotation is off. `objects/pipes/rot_dokan_cannon.rs` `fn_80730be0` ends `li r3,1` while the
  Rust returns `()`; no caller reads r3 today.

- `audio/ax.rs` `fn_801a2e70`: `0x801A30E8 bl 0x801a0240` runs with r3 = the DSP table entry
  (`0x801A3030` + 0x168*index), the base every store above uses; the body passed `block`, so the
  hook cleared `block+0xC` and left the DSP state's own `+0xC = 1` in place.

- `audio/seq.rs` `fn_80277050`: `0x80277068/6C` store through `this`, then
  `0x80277070 bl 0x801b2e20` with no `addi r3` in between, so the mutex is initialised at `this`;
  the twin `fn_802776b0` does `0x8027773C addi r3,r3,84` first.

- `audio/seq.rs` `fn_80271e30`: `0x80271FF4 lbz r3,0xea` / `0x80271FF8 lhz r0,0xec` /
  `0x80272000 mullw r0,r3,r0` re-read the beat product after every `0x80271BB0` call; the body
  computed it once before the loop and only re-read `+0xD4`.

- `audio/seq.rs` `fn_80274630`: `0x80274638/44` load `vector` and `node+0x30`, `ps_sub`, then
  `0x80274670 bl 0x801c14c0` on the result; the body measured the raw vector, offsetting the
  ramp by the node's own position.

- Noted, not patched: `fn_80274b90` divides in f64 where the listing has three `fdivs`
  (`0x80274C48/50/78`); `length`/`max_length` arrive as f64 from the caller, so the change
  needs a lockstep word compare rather than a listing-only decision.

- `enemies/cooligan.rs` `fn_80b02040` / `fn_80b02430`: `0x80B022B0` / `0x80B0251C` are `lhax`,
  and the table at `0x80B318F0` starts `4000 C000`; the bodies read `read_u16`, so facing 1
  passed `0xC000` instead of `-0x4000` to `0x8015F4F0` (which compares signed).

- `enemies/remocon_cannon.rs` `fn_80af3950`: `0x80AF3A20 extsb r4,r0` before the call, so a
  `0xFF` name byte must arrive as `0xFFFFFFFF` (the reader treats `-1` as empty).

- `enemies/pokey.rs` `fn_80afb560`: `0x80AFB5C0 lwzu r3,0x1698(r9)` then `lwz +4/+8/+C(r9)`
  reads four distinct words from the template at `0x80B31698`; the body read one SDA word four
  times for `+0x414`/`+0x418` and two unrelated SDA words for `+0x41C`/`+0x420`.

- `bosses/obj_kameck.rs` `fn_80711590`: `0x807115FC bc 4,0` skips when `reference >= 0`, and
  `0x8071162C bc 4,1` exits unless `snapshot > current`; the predicate is
  `(reference < 0 && snapshot < current) || (reference > 0 && snapshot > current)`, and the body
  had both clauses inverted.

- `runtime/bt.rs` `fn_802037cc`: `0x802037EC mr r28,r4` is the packet size (`+0xB` at
  `0x8020385C`) and `0x80203884 mr r4,r27` sends param 1 as the opcode; the signature swapped
  `len`/`opcode`.

- `runtime/os.rs` `fn_8025fc30`: `0x8025FC48 mr r28,r4` is the matrix and `0x8025FC54
  lhz r0,0x0(r3)` reads the count descriptor from param 1; the body had them transposed.

- `runtime/os.rs` `fn_802471e0`: `0x802471FC lwz r0,0x0(r3)` copies from param 1,
  `0x80247200 mr r28,r5` takes the mask/slot base from param 3, and `0x80247304 mr r3,r27`
  passes param 2 as the drawable selector; the body modelled a 64-bit pair and hid the third
  argument.

- `engine/display.rs` `fn_800dac40`: `0x800DAD00 mr r31,r3` keeps the `0x801611C0` heading, and
  `0x800DAD5C subfic r0,r31,16384` / `neg` / `sth` stores `heading - 0x4000`; the body wrote a
  value derived from `this+0x40`, which the listing only uses for the `arc` subtraction.

- `engine/dsys.rs` `fn_800e27c0`: `0x800E27F0 lwz r4,-0x5200(r13)` then `0x800E2800 lwz r4,0x0(r4)`
  then `0x800E2808 lhz r3,0x4(r4)` - the display cell holds a pointer, so the body's single
  dereference read `0x8042A484` instead of the object's `+4`.

- `engine/main_loop.rs` `fn_802e5490` / `fn_802e51dc`: the MSL negative test is the sign bit of the
  high word (`0x802E54E0 cmpi cr0,5,r5,0` + `bc 4,0`; `0x802E5218` likewise), so `-0.0` and `-NaN`
  take the EDOM arm; `value < 0.0` does not.
- The `fsubs` rounding model is settled: the instruction rounds only the **result** to single,
  the operand doubles are not pre-rounded, which is exactly what `platform::fsubs` implements
  (`(a - b) as f32`). The earlier `audio/ax.rs` `fn_801a3290` rationale ("the position collapses
  to 0") is therefore withdrawn; that body's exact-f64 difference stands, and so do the
  `2^52`-bias conversions in `engine/dsys.rs` and `stage`.


### Batches 66-73 (same day): audio voices, enemy traits, fog, objects, engine, runtime

- `runtime/os.rs` `fn_8025fad0`: `0x8025FAE8/FAF0 mr r27,r3 / mr r28,r4`, every store goes
  through r27 and every read through r28; the body had `(source, destination) = (_arg0, _arg1)`,
  inverting the size guard and copying into the source block.

- `runtime/os.rs` `fn_8024b0e0`: `0x8024B0FC bl 0x8025fad0` still has r3/r4 = the two handoff
  words; the body used `call0`.

- `runtime/os.rs` `fn_8025d5b0`: `0x8025D5C4 lwz r6,0xd4(r3)` makes param 1 `this`; the body read
  `this` from param 2, so every field probe and both virtual calls used the wrong block.

- `runtime/os.rs` `fn_8024b090`: `0x8024B0B4 bl 0x802b9280` with r3 = object (the callee is
  `li r4,0` + `b 0x802b8f70`, the pointer entry); the body used `call0`.

- Noted, not patched: `runtime/os.rs` `fn_8025eeb0` omits five `mtspr` writes (IABR/DABR and SPRs
  916-919 with 0x05070507/0x08070807) at `0x8025EEE0..0x8025EF24`; they touch SPRs only, the same
  class as the deferred SPR bodies.
- The `psq_l ...,1,3` **GQR3 signedness was settled on 2026-12-04**: the boot setup writes
  GQR2 = u8 and GQR3 = **u16 unsigned** (`mtspr` SPR 914/915 = `0x00040004`/`0x00050005` at
  `0x8025EEE4..0x8025EF00`), so `psq_l ...,1,3` widens as `u16` and the `s16` sites are the
  defect. The full derivation is in the 2026-12-04 note below.


### Batches 75-83 (same day): coins, dvd low, audio walk, bowser, runtime, stage, boss demo

- `objects/coins/nice_coin.rs` `fn_80705080`: both busy tests compare with `cmp` (XO 0, signed) -
  `0x807050B4` and `0x807050DC` are `7c040000`, while the same REL spells its unsigned compare
  `7c040040` (`0x80643684`) - so the body's `u32 <` flips the decision once a counter carries
  bit 31 (a `-1` sentinel reads as 4.29e9).

- Note: `objects/blocks/light_block.rs` `fn_806e8c40`'s comment says "double precision"; the
  listing is `0x806E8CE8 fmuls` and the Rust `f32 * f32` is already single, so only the comment
  is loose.

- A sweep of the 618 `medium` objects bodies for signed `cmp` found 23 hits; the ones opened
  besides `nice_coin` (`block_mng`, `stock_item` `fn_80643040`, `freefall`, `block_base`) compare
  counters or equality where signedness is inert. `pipes/floor_dokan_eight` `fn_806809c0` still
  needs its full listing before its `% 3` fold can be called proven.

- `runtime/dvd.rs` `fn_801ca640`: `0x801CA640 lwz r3,-0x4DEC(r13)` reads the r13 block
  (`0x8042A894`); the body used `sda2(-0x4DEC)`, i.e. `0x8042E294`, so the GX status block never
  received its `+4 = 4`.

- `runtime/dvd.rs` `fn_801cced0` / `dvd_state_dispatch_801cda10`: at the `bcctr` the callback
  still has r4 = the state descriptor (`0x801CCF0C` / `0x801CDA78`); the body passed only r3, so
  the callee saw a stale r4.

- `runtime/dvd.rs` `DVD_LOW_CONTEXT_MAGIC`: `0x801D1370 lis 0xfeec` + `0x801D1380 addi -9491` is
  `0xFEECDAED`, and the check at `0x801D2FB0/2FB4` agrees; the constant was `0xFEEBDAED`, so both
  the writer and the checker used the wrong word.

- Noted, not patched: `dvd_low_init_801d1230`'s two align-ups are `& !0x1F` in Rust but the
  listing masks the low five bits (`0x801D129C` / `0x801D12FC` are `rlwinm ...,0,27,31`). The path
  looks dead (an unaligned IPC heap would kill the SDK) and the existing confidence note flags it.

- Note: `dvd_low_init_contexts` writes `+8` as a word where the listing uses `stb 0`
  (`0x801D1384/1398/13AC/13C4`); `+9..+0xB` stay zero in BSS and are never read.

- `audio/seq.rs` `fn_80272c40`: `0x80272C88..0x80272C98` probes the `+0x08` slot exactly once,
  on `*owner` (r30); the walk then follows plain `0x80272CB0 lwz r3,0x0(r3)` links, and every
  later use (`*holder` at `0x80272CD8`, the `+0x18` probe, `+0x274` at `0x80272D10`) reads the
  original r30. The body re-probed each link and then used the last link as the owner.

- Rejected: `enemies/clampy.rs` `fn_80a02150` direction inversion. `0x80A02174 bc 4,1` branches
  when CR0.GT is FALSE to `0x80A0217C`, i.e. it *skips* `li r0,1`; so index 1 means `angle > 0`
  and picks table[1] = `0xFE80` (-0x180), stepping a positive angle toward zero - exactly the
  body's `> 0` and its "stepped towards zero" docstring.

- `bosses/bowser.rs` `fn_80c23b60`: `f29`/`f30`/`f31` are all `fmr` copies of f28
  (`0x80C23BB4/BC/C0/C4`, all from `lfs 0x7CE8`), so the block at `0x80C23C18..C34` is only
  reached with `delta < fixed` and always branches to `0x80C23C38`; the body's
  `fixed <= delta && fixed <= best_delta && delta < best_delta` disjunct is dead in the
  original and makes it re-select between two non-negative distances.

- `stage/line_mng.rs` `fn_800c17a0`: `0x800C17E4 rlwinm r31,r3,0,24,31` then
  `0x800C17EC mr r3,r31` returns the lookup result zero-extended to a byte; the body returned the
  full word, and the lookup really can exceed `0xFF` (its tail leaves a 10-bit `tile & 0x3FF`).

- `runtime/os.rs` `fn_8024b6b0`: `0x8024B6C8 bl 0x8023d100` still has r3 = the entry record
  (the prologue only saves lr and reads `0(r3)`), so the channel probe needs the pointer; the body
  used `call0_ret`, leaving r3 unset.

- `runtime/os.rs` `fn_80245970` / `fn_80246f70`: `li r30,0` at the top, `li r30,1` in the resolved
  arm (`0x80245A1C` / `0x8024701C`) and `mr r3,r30` before the epilogue make both functions return
  the resolved flag; the signatures returned `()`.

- `runtime/cpp.rs` `fn_802dd47c`: `0x802DD4CC bc 12,2` sends an empty bin to `0x802DD58C`, which
  self-links and falls straight to the largest-block tail at `0x802DD598`; `0x802DD5CC` is called
  only from the insert arm (`0x802DD57C..584`). The body ran the successor coalesce on both paths.

- Candidate, not applied: the same body stores `merged` (flags included) at
  `previous + merged - 4`, while `0x802DD53C..54C` stores the masked size only
  (`(*(r4) & ~7) + r6`); inert unless a reader inspects `prev_size` bit 1.

- `runtime/dvd.rs` `fn_801c6610` mode 1: `0x801C6664 fmuls f0,f2,f1` (= b*a),
  `0x801C666C fsubs f1,f5,f2` (= 1-b), `0x801C6670 fdivs f3,f1,f0`, then `f3` -> `+0x20` and
  `f4 = 0.0` -> `+0x24`; the body stored 0.0 at `+0x20` and the quotient at `+0x24`. Modes 2 and 3
  were verified to match as written (`0x801C6688 f0 = f1*f3` gives a^2*b, and `0x801C66AC`
  likewise for mode 3), so the auditor's `f0`-is-the-weight rewrite of those arms was rejected.

- `stage/kinoko_kasa_draw.rs` `fn_800bc5a0`: `0x800BC5A0 fdivs` / `0x800BC5B4 fsubs` /
  `0x800BC5BC fmuls` are single-precision operations on the incoming f32 values; the body divided
  and summed in f64 and rounded once at each store (same double-rounding class as
  `lift_slide_kinoko` `fn_806ddba0`).

- `bosses/castle_kokoopa_demo1st.rs` `fn_8066dcf0`: `0x8066DD5C fsubs f0,f1,f0` then
  `0x8066DD6C fctiwz f0,f0` truncate the single-rounded difference; the body used the exact f64
  difference.

- Leftover-argument notes (not patched): `bosses/lemmy_tower.rs` `fn_80c38fc0` and
  `bosses/bowser_jr_b.rs` `fn_80c31690` call slot `+0x10` with only r3 set; the bodies pass
  `actor+0xEC4` / `actor+0xC3C` in r4 where the listing leaves the caller's r4, and no callee body
  is resolvable from the REL to prove a value.

- `stage/nice_boat.rs` `fn_80701d10`: `0x80701D18 cmpli r4,4` tests the new index unsigned, and
  `0x80701D48`/`0x80701D78 cmpli r0,4` test the sign-extended `+0x14` byte unsigned as well (the
  equality at `0x80701D88` is a signed `cmp`); the body used `< 4` on both signed values, so a
  byte of `0x80..0xFF` took the opposite arm.

- Doc-only: `stage/wire_circle.rs` `fn_80754e30` says the class name is inferred from the
  `daWaterAllRail_c` table (it is `daWireCircle_c`), and `scenes/sc_effect_proc.rs`
  `stage_block_bind_buffer_store` says r7 is untouched (the listing sets `li r7,-1`, but the
  callee never reads it).

- `audio/seq.rs` `fn_8027a670` / `fn_8027a750` / `fn_8027a7d0` / `fn_8027a850`: the `+0xF8`
  chain is headed at `this + 4`, not `+0x10` (`0x8027A778 lwz r31,0x4(r29)`,
  `0x8027A77C addi r30,r29,4`, `cmpl r31,r30`; same at `0x8027A7FC` / `0x8027A884`).

- `audio/seq.rs` `fn_8027a670`: the two teardown headers are `this+0x18` and `this+0x0C`
  (`0x8027A6DC addic. r3,r28,24` / `0x8027A6EC addic. r3,r28,12`), not `+0x60`/`+0x30` (Ghidra's
  `int*` offsets were multiplied by 4).

- `audio/ax.rs` `fn_8019f1f0`: the AI restart RMW at `0x8019F300` is `rlwinm r0,r0,0,26,24`,
  i.e. mask `0xFFFFFFBF` (bit 6 only); the body cleared bits 0/2/4/5/6 and re-set bit 5, which
  undid the `| 0x20` from the store two instructions earlier.

- Noted, not patched: `audio/seq.rs` `fn_80279510` / `fn_80279880` / `fn_80279a30` compute the
  tempo quotient in f64 while the listing uses `fsubs` + `fdivs`; there is no `platform::fdivs`
  helper, so this stays an open f32/f64 candidate.

- `runtime/dvd.rs` `fn_801c9c60` is correct as written. With the PPC ABI r3..r6 = (x, y, width,
  height): `0x801C9C80 add r6,r4,r6` adds the **4th** argument (height) to the low field and
  `0x801C9C84 add r3,r9,r5` adds the **3rd** (width) to the high field, exactly the body's
  `(x + width) << 12 | (y + height)`. The auditor labelled r5 as the 3rd and r6 as the 4th but
  then mapped r6 to "arg3"; the instruction operands are unambiguous.

- `bosses/floor_jr_c_mgr.rs` `fn_80686550` (two sites): `0x806866D8` / `0x80686958` are
  `lwz r0,0x8(r22)` then `lbzx r0,r28,r0` off `0x8042C1A0`, so the element's `+8` word is a raw
  table index; the body read it as `f32` and converted, giving 0 for every small index and always
  using table entry 0.

- Candidate, not patched: `bosses/iggy_wan_kusari.rs` `fn_800b9a90` truncates an f64 product while
  `0x800B9B78 fmuls` + `0x800B9B88 fctiwz` round to single first; no example where the truncation
  differs was exhibited.

- `runtime/dvd.rs` `dvd_cover_alarm_801cd850` (`cover & 1`, `4CF0 == 2` arm): `0x801CD8B8 cmpi
  r3,0` + `0x801CD8BC bc 12,2` returns before the `+0xC = 0x0C` store when the state pointer is
  null; the body stored through address `0xC`. The `+0xC = 5` arm at `0x801CD934` has no guard.

- `runtime/os.rs` `fn_80246900` / `fn_80245300`: `0x80246978 mr r3,r26` + `bl 0x801d5540`
  leave the block in r3, and the `+0x34`-slot `bcctr` calls the constructor with that r3; the
  bodies used `guest_fn!(..., fn())`, so the ctor ran on a stray pointer (it writes `+0x10`/`+0x14`).

- `runtime/os.rs` `fn_801bb680`: `0x801BB694 mr r27,r3` keeps only the first argument, and every
  use indexes with r27; the body took the channel from the low half of the pair.

- `runtime/os.rs` `fn_801bb680` timeout arm: `0x801BB75C neg.` + `0x801BB760 bc 4,2` enters the
  early return when `elapsed <= limit`, so equality belongs to that arm, not to the state reset.

- `runtime/os.rs` `wave98_si_timeout`: `0x801BB7C0 lis 0x431c` + `addi -8573` is `0x431CDE83`
  (the body had `0x431BDE83`), `0x801BB7FC/800` split the product into `(P>>15)&0x1FFFF` and
  `(P>>9)&0x7FFFC0`, and `0x801BB808 rlwinm 29,3,31` shifts the **sum** by 3. At 243 MHz the
  listing gives 3948 where the old helper gave 31164 (7.9x).

- `enemies/mechakoopa.rs` `fn_80ac2e70`: `0x80AC2F98 rlwinm r3,r3,1,31,31` makes the 0/1
  `partner.x < this.x`, and `0x80AC2F9C cmpl r3,r0` compares it with the raw `+0x348` facing byte;
  the body compared against `side != 0` (identical only for facing 0/1).

- `enemies/remocon_cannon.rs` `fn_80af3130`: `0x80AF31E8 cntlzw` + `0x80AF31F0 rlwnm
  r3,r3,r0,31,31` yields 1 for `clz == 0` (bit 31 set, i.e. negative) as well as `clz == 32`
  (zero), so the test is `remaining <= 0` signed, not `remaining == 0`.

- `runtime/dvd.rs` eight VI bodies (`fn_801c4fa0`, `4fb0`, `4fd0`, `4ff0`, `5050`, `5070`,
  `5090`, `50b0`): each loads `lwz rN,-0x4DE8(r13)` = `0x8042A898` (`SDA_GX_IRQ_STATUS`), but the
  bodies used `sda2(-0x4DE8)` = `0x8042E298`, which holds the `43300000` double bias; every
  `write_u16` then landed at `0x43300000+off`.

- `runtime/dvd.rs` `ISFS_ERROR_TABLE`: `0x801DA584 lis 0x802f` + `0x801DA58C addi 27448` is
  `0x802F6B38`; with the old base `0x802F6B34` every `(code, mapped)` pair shifted one word, so a
  real code never matched and the `-64` "unexpected" arm ran.

- `runtime/dvd.rs` `fn_801da6e0`: `0x801DA74C bl 0x801da370` is the ISFS path resolver, not
  `SPRINTF`; a relative name must be component-resolved (the resolver re-writes `..`/`.` and
  recurses).

- `runtime/dvd.rs` `fn_801c50d0` (high body, same class): `0x801C50E8/0x801C50F0` use
  `-0x4D98(r13)` = `0x8042A8E8`, not `sda2(-0x4D98)`.

- `bosses/needle_for_koopa_jr_b.rs` `fn_80700df0`: each probe is `*(parent+0x30)` and a hit
  returns the **parent** (`0x80700EB0/0x80700EB8 mr r3,r31`); after five failed probes (four
  advances) `0x80700EA4 lwz r3,0x30(r31)` recurses on the fifth probed node. The body returned the
  probed child and recursed one link too deep.

- `bosses/junior_clown_car_b.rs` `fn_8069a940`: `0x8069A9B0 lha r0,0x14(r3)` reads the halfword at
  `0x807F1354` (word `0x10000078` -> `0x1000`), `0x8069A9BC mullw`, `sth 0xd78`; the body
  multiplied by the `f32` bit pattern instead.

- `bosses/boss_koopa_demo.rs` `fn_806601b0`: `0x80660200 bc 12,0` sends `point < to` to the
  division and everything else (`point == to` included) to `1.0`; the body had two
  `if point == to { return 0.0; }` arms that the listing does not contain.

- `runtime/dvd.rs` `fn_801d82e0`: `0x801D8324 add r3,r3,r9` walks from the **table base**
  (r3) with r9 = 2*count, so `end = table + 2*count`; the body used `first + 2*count` (two bytes
  high). `0x801D83E0..0x801D83EC` then gives `(end+1-first)>>1 = count-1` iterations, not `count`;
  the extra step read the halfword past the table and could return 0 where the original returns 1.

- `runtime/cpp.rs` `fn_802dd674`: `0x802DD7B8 addi r4,r4,-8` / `0x802DD7C0 rlwnm r30,r0,0,0,30` /
  `0x802DD7C4 mr r3,r30` / `0x802DD7C8 bl 0x802dd47c` call the free routine as
  `(page, node-8)`; the body passed `(pool, page)`, swapping both roles.

- `runtime/bt.rs` `fn_8022a9f0`: `0x8022AA44 bl 0x8022ab50` leaves r4/r5 at the entry values, and
  `0x8022ab50` reads them as source/flags (`mr r30,r4`, `mr r31,r5`, `+0x168 = flags&1`, open
  mode = `flags&0xff`); the body forwarded `0, 0`. Latent (the only caller has no Rust body).

### Batches 84-96 (same day): coins, dvd low, audio, boss demo, runtime, stage

- `stage/wire_remocon.rs` `fn_80757320`: `0x80757438 extsh` sets CR0 from the **step** and
  `0x8075743C bc 12,0` takes the -0x180 clamp on `step < 0`; the body tested `target < 0`.

- `stage/bc.rs` `fn_8006d460`: in the delta<0 arm `0x8006D610 cror 2,1,2` + `bc 4,2` accept only
  when `pos0 >= edge - span`; the body had `<=`.

- `stage/da_mask.rs` `fn_801252d0`: `0x8012538C rlwinm r3,r3,16,16,31` takes the **high** half of
  the `0x800B5C50` result for `+0x49A`; the body stored the low half.

- `objects/blocks/slide_block.rs` `fn_80738ff0` / `fn_80739080` / `fn_80739300`: the owner-player
  byte is `extsb`-ed before every call (`0x80739054`, `0x80739098`, `0x80739324`); the bodies
  passed the zero-extended byte.

- `enemies/podoboo.rs` `fn_80a2ef70`: `0x80A2F024 fctiwz` + `stw`/`sth` truncate a **signed** int32;
  `speed as u32` saturates a negative entry (table entry 26 = -1.0) to 0 instead of 0xFFFF.

- `audio/ax.rs` `fn_8019b220`: `0x8019B244 rlwinm rc r0,r6,0,0,23` masks bits 0..23 =
  `0xFF00_0000`; the body tested `0xFFFF_FF00`.

- Rejected (audio pass 11): the `fn_8019b220` first/third role swap and the `fn_801aa550` year
  nibble. `rlwinm rX,rY,SH,28,31` extracts `(v >> SH) & 0xF`, so `28,28,31` is bits 4..7 (the
  body's `>> 4`), and `8,25,31` / `24,25,31` / `16,25,31` are `>>24`, `>>8`, `>>16` (r29 = the
  top field, i.e. the body's `first`, not `third`) - verified with the rl() helper.

- Candidates, not applied (audio pass 11): the `fn_801ae0e0` arena rebase per-field rewrite, the
  `fn_802770d0` mutex/return change, and the `fn_80279510` parameter swap; the first two disagree
  with batch 76's mutex-at-`this` finding only in the second lock site and need a re-decode.

### Batches 97-122 (same day): audio, runtime, dvd, engine, enemies, objects, stage, scenes

- `audio/seq.rs` `fn_802770d0`: `0x802770F8 bl 0x801b2e60` and `0x80277130 mr r3,r31` +
  `0x8027712f40 bl` run the mutex on `this`; `0x80277688 mr r3,r27` with r27 set once at
  `0x802771D0` returns the **first** base (the second base goes only to `second_offset`).

- `audio/ax.rs` `fn_801ae0e0`: `0x801AE5EC..0x801AE634` rebase `+0x20/+0x28/+0x30/+0x34` each from
  its own old value by the same delta (`[+0x1C]` is written last) and never store `+0x24`.

- `runtime/cpp.rs` `fn_802d0800`: `0x802D0800 addi r3,r2,-15192` + `bclr` returns
  `SDA2_BASE - 0x3B58`; the body returned 0.

- `runtime/cpp.rs` `fn_802d0830`: `0x802D0848 lwz r5,-0x3E3C(r2)` (= 0xFFFFFFFF) and
  `0x802D0850 lfs f0,-0x3B18(r2)` (= 1.0) feed `+0x2C` (word) and `+0x30` (float); the body wrote
  zero to both.

- `audio/seq.rs` `fn_80279510`: `0x80279534 mr r26,r3` and `0x80279538 mr r27,r4`, and the
  player-side uses (`0x80279610 lwz r24,0x4(r27)`, `+0x290`, `0x802724e0`/`0x80267400` with r3=r27)
  are all on the **second** argument; the signature had the two roles swapped (doc block already
  said the player is incoming r4).

- `enemies/glpole.rs` `fn_80a67b40`: `0x80A67CDC addic. r31,r31,-1` is the shared merge of all
  four arms, so the `stamp == 1` path also steps `budget` down; the body decremented only in the
  `stamp != 1` branch, so that path kept re-using the same bucket.

- `enemies/glpole.rs` `fn_80a67ae0`: `0x80A67AEC addi r3,r1,8` + `0x80A67AF0 bl 0x8006ced0` with
  r4 still the entry argument - the actor is r3 and the visited object is r4; the body declared a
  single `object` (r3) and forwarded the actor.

- `enemies/glpole.rs` `fn_80a68170`: `0x80A68230 slw` takes a five-bit count, so `& 31`, not `& 63`
  (ids 32..39 wrap to bits 0..7; the `1u64 << (id & 63)` form produced no bit).

- `stage/da_mask.rs` `fn_80125b80`: `0x80125C3C mr r3,r29` (object) feeds `0x80125F10`, then
  `0x80125C44 mr r29,r3` and `0x80125C48 bl 0x80057cd0` receive the returned **player**; the body
  passed `object`, so the `0x53`/`0x64` event-flag bits were read from the wrong actor and the
  `found && pad` gate could flip when the two actors disagreed.

- `runtime/dvd.rs` `fn_801dfac0`: the body is a single `b 0x801F3840` tail thunk, so its return
  value is the callee's r3; both guest callers consume it (`0x8017715C` stores it,
  `0x80178B74` bails on 0). The Rust dropped it (`fn() { call4(...); }`); the sibling
  `fn_801dfad0` already returns `u32`.

- `audio/ax.rs` `fn_8019b660`: `0x8019B6BC lwz r12,0x0(r3)` then `0x8019B6C4 lwz r12,0xa4(r12)`
  - the BRSAR load dispatches through the object vtable; the body read `system+0xA4` directly.

- `audio/ax.rs` `fn_801afef0`: `0x801AFF58 add r7,r3,r9` / `0x801AFF5C lbzx r6,r3,r9` read the
  match stream at `state + offset`; the body used the bare offset as an address.

- `audio/ax.rs` `fn_8019b220` (pan loop): `0x8019B358 stw r29,0xc(r1)` converts the **first**
  field, while the body used `magic(third)`; the muted/first path's `0x8019B2C4` does use r31
  (third), so only the loop line changes.

- `engine/display.rs` `fn_800d8420`: `0x800D845C lwz r3,0x4(r31)` loads the owner and r3 is
  untouched for the `0x60`-slot vtable dispatch (`0x800D8474..8480`), so the receiver is `owner`,
  not `owner+0x60`; and `0x800D8494 extsb r3,r0` sign-extends the player byte.

- `engine/main_loop.rs` `fn_802e4c04`: the infinite-y arm ends `0x802E4D9C`/`0x802E4DA4 b
  0x802E4E48` (the epilogue), so it must `return`, not fall into the quadrant fix; and the
  `|y| << |x|` guard tests `0x802E4DC4 cmpi r4,0` (the high word of the **first** argument, x),
  not `y < 0.0`.

- `runtime/input.rs` `fn_801f7aa0`: `0x801F7B90 rlwinm r5,r31,4,20,27` is `index*16`, and the
  `lhzx` at `0x801F7BB0` reads `GKI_POOL_SIZE + index*16` (the same stride at `0x801F7BCC`);
  the body used `* 8`, so the size comparison hit the wrong pool.

- Rejected (runtime pass 7): `runtime/os.rs` `fn_80241020` selector mapping. The dispatch is
  `0x80241070 addis r0,r3,0xc000` + `bc 12,2 -> 0x802410AC`, so `0x802410AC` is the
  **0x40000000** arm (calling `0x802403C0`); `0x8024112C` is 0x80000000 (`0x80240240`) and
  `0x802411AC` is 0xC0000000 (`0x80240100`) - exactly the body's mapping.

- Candidate, needs its own decode: `runtime/input.rs` `fn_801f7df0` uses `* 8` for the same pool
  fields, but its listing mixes `index*16` stores (`0x801F7E40` and the `sth` group at
  `0x801F7E58..68`) with word clears at `+0x8A40`/`+0x8A64`; the exact block layout (HEAD/TAIL/
  ARENA_END strides) must be decoded before editing.

- `objects/blocks/slide_block.rs` `fn_807387a0`: `0x80738840 extsb r4,r0` sign-extends the
  character byte passed to `0x800D8B00`; the body passed the zero-extended byte.

- Rejected (objects pass 30): the proposed `if (read_u8(character) as i8 as i32) <= 3` guard. The
  listing's comparison is `extsb` + unsigned `cmpli 0x3` + `bc 12,1` (GT skips), so negative bytes
  are unsigned-large and skip the arm; the existing `read_u8 < 4` is exactly equivalent and only
  the call argument needed the `extsb`.

- Known limitation (no patch): `objects/blocks/light_block.rs` `fn_806e81f0` stores a 12-byte
  position into the outgoing parameter area (`0x806E8230/38/3C d0410008/d0210010/d001000c`) and
  then `bcctr`s slot `+0xC`; the Rust has no caller-frame outgoing-argument path, the same class as
  `stage/light_water.rs fn_8073b1b0`.

- `runtime/input.rs` `fn_801f7df0`: the pool block is `index*16` - `0x801F7E40 rlwinm 4,20,27`,
  the `lhz` at `0x801F7E48` (`+8` = size), the four `sth` at `0x801F7E58..68` (`+8/+A/+C/+E`) and
  the two word clears at `0x801F7E6C/70` (`+0/+4` = head/tail). The body used `* 8` for the
  halfword fields and `* 4` for head/tail; `0x801F7E94` shows the arena-end clear is a separate
  `index*4` array (`+0x8A40` from the arena base), which the body already had right.

- `stage/bg_tex.rs` `fn_80082740`: `0x80082868 fctiwz` + `0x80082884 xoris r3,r3,0x8000` make
  `cell_z` a **signed** int32 (like `cell_x` beside it); `as u32` clamped negative quotients to 0
  and made the `(z as i32) < 0` guard dead.

- Noted, not patched: `stage/flag_obj.rs` `fn_8067e640` passes 9 arguments to `0x800E41C0` where
  the listing sets only r3..r9 (7); r10/stack stay caller values in the original - the established
  leftover-argument class, not provable without the callee.

- Noted, not patched: `stage/tarzan_ivy.rs` `fn_80741510` calls `0x802DE514` before the `crossed`
  test while `0x8074186C bl` sits inside the crossed arm; the callee is the branchless abs, so the
  extra call is invisible unless call counts are checked.

- Doc nit: `stage/bg_tex.rs` names `F64_19_8042BC50_F` after "19.0", but the word is `16.0`
  (`0x40300000_00000000`); the code reads it as an f64, so only the name/comment mislead.

- `runtime/cpp.rs` `fn_802dd3c4`: `0x802DD438 rlwinm r30,r31,0,0,26` overwrites r30 with
  `size & !0x1F`, and `0x802DD44C mr r3,r30` is the argument of the **second** `0x801ABF10`; the
  body passed `aligned_arena` (which only reaches r3 at `0x802DD440` for `0x801ABDF0`).

- Doc note: `runtime/init.rs` `init_fpu_registers` omits `0x801A9E60 mtfsf 0xff,f0` (FPSCR is
  written from the slot at `0x8042A658`); it is a real side effect not covered by the "partial"
  note or the `# Side effects` list.

- `audio/ax.rs` `fn_801aa140` split arm: `0x801AA2B4..0x801AA300` run a second
  `0x801AC530/0x801AC470` pair over `[*(0x8038E530) .. 0x801ABE80())` (start gate
  `0x801AA2C4 cmpl` + `bc 4,1`), which the body dropped; the MEM2 twin `fn_801aa320` already
  models the same block (with its `0x801ABE70` helper), so the omission was one-sided.

- Noted, not patched: `audio/seq.rs` `fn_80271000` ends `0x80271170 mr r3,r27` (returns `this`) but
  the Rust signature is `()`; no Rust caller reads it.

- Noted, not patched: `audio/ax.rs` `fn_801a69c0`/`fn_801a76f0` compute `(scale*pitch) as i32` in
  `f64` where the listing has `fmuls` + `0x802DCC4C`; equal if that helper truncates.

- `engine/main_loop.rs` `fn_802e886c`: `0x802E8874 lwz r6,0x38(r5)` loads `*[0x80350E68]`, then
  `0x802E88A0 lwz r5,0x10(r6)` / `0x802E88A4 lbzx r7,r5,r7` index the word at `+0x10`; the body
  used the field's address (`*[0x80350E68] + 0x10`) as the table base.

- `engine/display.rs` `fn_800d40f0` (four sites): `0x800D4128 rlwinm r30,r4,7,0,24` masks
  `0xFFFFFF80`, not `0x01FFFFFF`; the two agree for row bytes 0..0x7F and diverge for the
  sign-extended 0x80..0xFF.

- `engine/dsys.rs` `fn_800eb6e0`: `0x800EB8E0 extsb r3,r0` sign-extends the returned type byte;
  the body returned `u8 as i32`.

- Confirmed again: `fsubs` rounds only the result (the `2^52` sites in `fn_800ee1c0` /
  `fn_800d7350` would be all-zero under the pre-rounding reading), so the `2^52`-bias bodies and
  the withdrawn `fn_801a3290` rationale stand as recorded.

- `enemies/big_togetekkyu.rs` `fn_80a14e80`: the two sound calls sign-extend the volume
  (`0x80A14F7C extsh r6,r30`, `0x80A1508C extsh r7,r30`); the body passed the zero-extended `u32`.
  Inert below 0x8000 because `fn_80a14de0` is `10*max(|speed|)` truncated.

- `enemies/kaiten_houdai.rs` `fn_80a9b3c0`: `0x80A9B450 rlwinm r4,r3,5,0,26` uses the raw RNG
  result; the body narrowed it through `as u8 as i8 as i32`.

- Noted, not patched: `enemies/glpole.rs` `fn_80a684f0` uses a logical `>> 1` where the listing has
  `srawi`; inert because the stamp source is 0/1.

- `objects/blocks/question_balloon.rs` `fn_801121b0`: `0x801121C4 neg r9,r5` / `0x801121CC extsb
  r10,r9` (and `0x801121D0/E4` for dz) negate the **32-bit argument before** the byte
  truncation, so `dx = 0x80` stores `0xFFF80000`, not `0x00080000`; the body negated the already
  sign-extended, shifted value.

- `objects/coins/collection_coin_date.rs` `fn_80609440`: `0x8060951C addi r8,r1,8` leaves the text
  buffer in r8 through `0x80609660 bl 0x800C9A60`, which spills r8 (the variadic 6th argument);
  the id-arm call passed only five.

- `runtime/cpp.rs` `fn_802d1b50`: `0x802D1B60..6C` compute `(low_byte | -low_byte) >> 31`, i.e. 1
  for **any** non-zero low byte; the body tested only bit 7 (`>> 0x1f`), passing 0 for 1..0x7F and
  choosing a different `UI_SCALE_TABLE` entry.

- `runtime/input.rs` `fn_801f8ed0`: `0x801F8F38 extsb r4,r29` sign-extends the `mode` argument;
  the body zero-extended the `u8`.

- `runtime/input.rs` `fn_801fac44`: `0x801FAC88 rlwinm. r0,r3,0,16,31` tests only the low
  halfword of the pending word.

- `runtime/bt.rs` `fn_80218554`: `0x802185C0 rlwinm. r0,r3,0,24,31` tests only the low byte.

- `runtime/os.rs` `fn_801b91d0`: `0x801B9238 mr r3,r29` before the `_restgpr` epilogue returns the
  old callback word; the body's signature was `()`.

- `stage/bc.rs` `fn_800717a0`: `0x80071888 fadds f4,f2,f3` + `0x80071898 fctiwz` round the
  `x + near` sum to single before truncation (the body summed in f64); and `0x800718B4 fadds
  f1,f1,f2` / `0x800718B8 fadds f0,f0,f1` add `y + scaled` before `1.0`, so the body's
  `(1.0 + y) + scaled` grouping was wrong.

- `stage/bg_tex.rs` `fn_80082740` (the same `cell_z` fix as batch 109) was independently
  confirmed: `0x80082868 fctiwz` + `xoris 0x8000` at `0x80082884`, with `f5 = -16.0`.

- `engine/dsys.rs` `fn_800e9130`: `0x800E91F0 psq_l f1,0x0(r3),1,3` already yields `14848.0`
  (GQR3 scale 0) and `0x800E91F8 fmuls f1,f0,f1` applies the single `1/256`; the body divided by
  256 and then multiplied by the same `1/256`, giving 0.2266 rad instead of 58.0.

- `objects/blocks/block_angle.rs` `fn_80a1e2a0`: the first spawn record is 14 bytes
  (`0x80A1E3CC sth r0,0x14(r1)` after `0x80A1E3A4..C8`), and its y addend is `0x80B2B6E4`
  (16.0), not `0x80B2B6DC` (8.0); the body used a 12-byte buffer and the 8.0 constant.

- `objects/blocks/block_angle.rs` `fn_80a1e2a0`: the second record is 24 bytes -
  `0x80A1E540 stw r5,0x28(r1)` stores the whole `[this+0x70C]` word at `+0x10`, after the
  `+0x694` byte at `+0xC` and three zero bytes at `+0x14..16`; the body used a 20-byte buffer and
  scattered the state word into `record[3]`/`record[4]`.

- `audio/ax.rs` `fn_801abf60`: `0x801ABF8C` masks the old register with `0xFFFFFEFF`, the mode is
  ORed in, and `0x801ABF94 rlwinm r0,r5,0,25,23` (mask `0xFFFFFF7F`) clears bit 24 again; the body
  ORed the unmasked `mode << 8`, so a mode with bit 16 set would write `0x80`. Inert for the only
  caller (`fn_801abf60(1)`).

- `scenes/sc_stage.rs` `fn_807b84c0`: `0x807B862C rlwinm. r0,r0,1,31,31` is `condition >> 31`
  (the sign bit), and `0x807B8630 bc 12,2` skips the `base + 300` arm when it is clear; the body
  tested bit 30 (`0x4000_0000`), which is dead for every real `players` value.

- `objects/lifts/remocon_balance.rs` `fn_806d09b0`: `0x806D0AF4 neg` / `0x806D0AFC extsh` /
  `0x806D0B04 xoris 0x8000` against `43300000_80000000` produce a signed 16-bit value; the body
  converted the wrapped u32, giving ~4.29e9 for positive pose halves and a `target`/`step` seven
  orders of magnitude too large.

- `objects/lifts/line_train.rs` `fn_806ec930`: `0x806EC980 li r30,1` runs whenever `hit == 3`
  (after the `0x806EC978` skip), and only then is `+0x1B0` tested; the body stored the latch as
  `(hit == 3) && (byte == 0)`, so a persistent hit re-armed the burst every other frame.

### Batches 123-148 (same day): engine, enemies, bosses, runtime, stage, audio, objects

- `engine/dsys.rs` `fn_800ef570`: `0x800EF624 neg` / `0x800EF630 or` / `0x800EF634 srawi 31`
  yields 0xFFFFFFFF for **any** non-zero `mode`, and the byte is stored into the colour word the
  `0x8023D3C0` call reads; the body took the sign bit and `& 1`.

- `engine/display.rs` `fn_800d4790`: `0x800D47A4 xoris r0,r4,0x8000` against the
  `43300000_80000000` bias converts `level` as a **signed** int32; the body widened the unsigned.

- `engine/dsys.rs` `fn_800ef570`: see the batch-123 note (non-zero fold -> 0xFF).

- `engine/display.rs` `fn_800d4790`: see the batch-123 note (signed level).

- `enemies/spike_top.rs` `fn_80b10940`: the effect-record seeds are `0x80B32014` = 8.0
  (`0x80B10984 lfs r1,0x4c(r31)`, stored at `+4`/`+0x18`), not 24.0; the 24.0 in the cluster is
  `0x80B3201C` (the separate `0x800E23C0` argument).

- `enemies/spike_top.rs` `fn_80b10b20` (high sibling): the mirror table seeds are
  `0x80B32030` = -16.0 (`0x80B10B50 lfs r1,0x68(r7)`), not -24.0.

- `runtime/os.rs` `fn_80249bf0`: `0x80249C10 cror 2,1,2` + `0x80249C14 bc 4,2` send only
  `c < 0` to the shifted arm, and `0x80249C40 fsel f0,f1,f0,f31` is `reduced >= 0 ? 0.0 : period`;
  the body tested `c == 0.0` and had the adjust arms inverted (c=5,a=0,b=10 returned 15.0).

- `runtime/os.rs` `fn_802540b0`: `0x802540E8 bl 0x802544f0` still has r3 = the holder, and the callee
  dereferences it (`0x80254508 lwz r31,0x0(r3)`); the body used `call0`.

- `runtime/bt.rs` six sites (`fn_80227810`, `fn_802278c0`, `fn_80227990`, `fn_80227ae0`,
  `fn_80227a50`, `fn_802265c0`): each listing loads `r13-0x4A9C` = `0x8042ABE4`, the 0x140-byte IPC
  block heap, not `SDA_IPC_POOL` = `0x8042996C` (the 0x1000-byte small pool).

- `enemies/bullet_bill.rs` `fn_80aa7570`: `0x80AA75CC extsb r6,r0` sign-extends the player-kind
  byte before `0x800E20A0`.

- `enemies/cheep_cheep.rs` `fn_80ae6d70`: same `0x80AE6E18 extsb` at the first `0x800E20A0` call
  only; the later `lbz` use of the same byte is zero-extended.

- `enemies/lakitu.rs` `fn_80a91da0`: `0x80A91E28 extsb` then `0x80A91E2C rlwinm 1,0,30` index the
  `+0x504` halfword array signed, so a `0xFF` class addresses `actor+0x502`, not `actor+0x702`.

- `runtime/os.rs` `fn_801bafb0`: `0x801BB0EC addi x,-128` / `subfic x,128` / `nor` / `srawi 31`
  zero the 7-bit length field only at **exactly** `x == 0x80`; the body zeroed every length
  `>= 0x80`, so SI transfers of 0x81..0xFF lost their low 7 bits.

- `runtime/dvd.rs` six completion prefixes (`dvd_read_completion_801cb010`, `fn_801cb4f0`,
  `fn_801cc240`, `fn_801cc860`, `fn_801cc9f0`, `dvd_record_completion`): the listing stores the
  status at `0x80395AB8` only on the `idx == 0` path and otherwise only writes the ring header,
  then goes straight to `restore_interrupts`. All six bodies reloaded `G_DVD_LAST_STATUS` after
  the ring write and re-stored it outside the lock.

- `runtime/dvd.rs` `fn_801d9950`: `0x801D99A8`/`0x801D99B0` return `-8` only when
  `second != 0 && (length & 0x3FFF) != 0` (the body had the OR inverted, so every normal length
  returned -8 and a zero length proceeded).

- `runtime/dvd.rs` `fn_801d9950`: each of the seven `0x801DA570` calls sits directly behind a
  compare on the failing callee's `r3`, so the mapper receives that result; the body passed `0`.

- `runtime/dvd.rs` `fn_801d9950`: `0x801D9CB8 bc 12,2` stores `+0x8A` only when set-mode returns 0,
  and `0x801D9CBC bl 0x801DA570` returns the mapped error otherwise; the body ignored the failure.

- `runtime/dvd.rs` `fn_801c0da0`: `0x801C0E58 `fmuls f1,f4,f1` / `0x801C0E60 fmuls f0,f3,f0` /
  `0x801C0E64 fmuls f2,f5,f2` / `0x801C0E68 fadds f0,f1,f0` / `0x801C0E6C fadds f0,f2,f0`
  evaluate `(ex*rx + ey*ry) + ez*rz`; the body grouped `ez*rz` first (1-ulp class), and the same
  for the `upv` and `dir` dots.

- `runtime/input.rs` `fn_801ff024`: `0x801FF098 mulli r0,r4,52` and `0x801FF0A4 lhz r4,0x16(r4)`
  read a **u16** from `HID_LINK_TABLE + handle*0x34`; the body used a `u8` at `+handle*0x1A`, so
  every handle >= 1 read the wrong record and half the value.

- `objects/pipes/floor_hole_dokan.rs` `fn_806822b0` (rejected proposal): the `0x806822E4
  lfs r0,0x28(r30)` word `0x807C9740` = 25.0 is only the `1/25` divisor; the `0xB4` store at
  `0x80682370` uses the **-10.0** word reloaded at `0x8068232C` (`lfs r0,0x34(r30)` =
  `0x807C974C`), with no FPR0 write in between. The body keeps `-10.0`; no change.

- `bosses/bowser.rs` `fn_80c21bc0`: the `+0x730` box word (seed `0x80C61120`) is scaled by
  `0x80C21E78 fmuls f0,f0,f2`, where `f2 = lfs 0xDC(r23)` = scale.x; the body used scale.y (the
  `+0x734` word is the one that uses `f1 = lfs 0xE0(r23)`).

- Latent, not patched: `bosses/kokoopa_search_fire.rs` `fn_806b9a30`/`fn_806b9740` model `slw` as
  `1u64 << (x & 63)` then cast to `u32`; the instruction uses the low 5 bits (`rlwinm 0,24,31` then
  `slw`). Identical for the reachable values (loop index < 4; the picker returns [0,4)), so left as is.

- `runtime/dvd.rs` `fn_801dc6a0`: `0x801DC6D0 cmpl r27,r0` + `0x801DC6D4 bc 12,2,0x801DC75C`
  return the `r31 = 0` tail for a null destination, before the record lookup; the body fell
  through to `MEMCPY(0, ...)` and returned true.

- `engine/main_loop.rs` `fn_802e2108`: the `0x802E1CF4` lseek context is the two words built at
  `0x802E2134`/`0x802E2144` (`r6 = r1+0x18`), and the callback `0x802E18B0` reads/writes its `+4`
  flag (`0x802E18E0`, `0x802E191C`); the body supplied a single `u32` local.

- `stage/bg.rs` `fn_80077b40`: `0x80077D20 lis r4,0x8030` + `0x80077D28 addi r4,r4,-7032`
  install `0x8030_E488` at `node+0`, not `W101_VT_802FE488` (`0x802F_E488`, defined in
  `game/stage.rs`).

- `stage/bc.rs` `fn_800728c0`/`fn_80075ca0`: `0x80072A0C`/`0x80075E18 lfs r0,0x4(reg)` (the position argument) makes
  `fixed_y = int(scale * pos_y)` loop-invariant; the body used the scan cursor `y`.

- `stage/bc.rs` `fn_800728c0`: the `kind == 0` arm ends `0x80072AFC neg r0,r0` and the `kind == 2`
  arm `0x80072B1C neg r0,r0`, so both floors are **negative**; the body dropped the negation
  (the `0x40` arm already had it).

- `stage/bc.rs` `fn_80070760`: `0x800707B8 subfc` / `0x800707C0 subfe r3,r0,r3` / `addi 4` yield
  `3 + carry - sign`, so the sign term is subtracted; the arm is unreachable for negative values
  (the `value < 0x4FD` arm takes them), so this is latent.

- `audio/ax.rs` six `FN_80275780` call sites (`fn_8019dc90` 7 words; `fn_8019ab20`,
  `fn_80196190`, `fn_80196600`, `fn_801974a0` twice, 2/4 words): `0x80275FD0` stores all eight
  words `+0..+0x1C` on every success path (`0x8027607C..C4`, `0x802760C8..D4`), so the records
  must be `[u32; 8]`.

- `stage/*` several `fctiwz` spans are modelled `as u32` (`bg.rs fn_80077b40`, `far_bg.rs
  fn_80117a10`): identical unless a span is negative.

- `audio/ax.rs` `fn_8019ea20`: `checked_shl(shift)` vs `slw` (5-bit count) differs only when
  `cursor == current_id` and bit 31 is set; left for a lockstep sample, as with `0x801A32BC`.

- `objects/coins/star_coin.rs` `fn_80b07d70`: `psq_l ...,1,3` GQR3 sign is now **resolved**:
  the boot-time setup at `0x8025EEE4/0x8025EEE8` writes SPR 914/915 (`mtspr` with SPR 914 =
  `0x00040004`, SPR 915 = `0x00050005`), i.e. GQR2 = u8 and GQR3 = u16, scale 0. The
  `(phase as u16) as f32` form is therefore the faithful one; a signed widening would be the
  defect.

- `stage/bc.rs` `fn_80070760` note above: the sign subtraction is cosmetic because the else arm
  implies a positive `value`.

- `bosses/iggy_wan_kusari.rs` `fn_800b96a0`: `0x800B9704 fcmpo` compares `end_x` (0x638) with
  `anchor_x` (0x62C), `0x800B972C cror 2,1,2` + `cntlzw` + `rlwinm 27,5,31` make the table index
  **1 iff `end_x < anchor_x`**; the body had `anchor_x <= end_x`, swapping the two angle-table
  entries and the first alternated step's lean.

- `runtime/dvd.rs` `fn_801d94a0`: both call arms branch straight to the epilogue
  (`0x801D9588`/`0x801D9594` → `0x801D9598`); the mapper `0x801DA570` is called by the two
  wrappers at `0x801D972C`/`0x801D97AC`, so returning `map_isfs_error(result)` mapped negative
  codes twice.

- `runtime/dvd.rs` `fn_801db840`: `0x801DB8A4 bc 4,2,0x801DB8C4` jumps to `state = 2` when the NAND
  mount returns non-zero; only a successful mount (`r3 == 0`) calls `0x801DBA00` to read the
  settings image. The body inverted the test, so a good mount never read settings and a failed one
  wrote into an unmounted FS.

- `runtime/cpp.rs` `fn_802d21f0`: `0x802D2214 lwzx r3,r30,r29` loads the node word from the
  `0x80424820` table and `0x802D2230 bl 0x802D3370` receives that node; the body passed the table
  slot address. The index is the 32-bit `mulli` product, so it must wrap in 32 bits.

- `runtime/cpp.rs` `fn_802d1da0`: replaced the comment-only stub with the full `0x802D1DA0..0x1E14`
  body (clear low two bits of `r13-0x5B00`, `-1` at `r13-0x5AFC`, `0` at `r13-0x4750`, four zero
  words and twelve float copies in `0x80424820` from `r2-0x3AE8`).

- `runtime/os.rs` `fn_802481b0`: the second-array fill word is `0x802482DC lfs f0,0xffffb5c4(r2)`,
  i.e. `sda2(-0x4A3C)` = `0x8042E644`, not the r13 slot `0x8042AC44`; the same offset is already
  `sda2` at `os.rs:18111`.

- `runtime/os.rs` `fn_80242c30` and `fn_802481b0`: the vtable `+0x34` constructor is called with
  `r3 = block`. `fn_80242c30` writes vtable `0x8034E1E4` (slot `0x8034E218`), `fn_802481b0` writes
  `0x8034E690` (slot `0x8034E6C4`; the body read the other body's slot). The callees
  `0x80242B50`/`0x80247700` read only `r3` (loop over `0x10(r3)`, `0x8000` halfwords at
  `*(0x14(r3))`), so both calls are now `fn(usize)` with `block`.

- `objects/pipes/floor_hole_dokan.rs` `fn_806822b0`: batch 132 changed the `+0xB4` seed to the
  25.0 word and is reverted. The store `0x80682370 stfs r0,0xB4(r3)` uses the **-10.0** value
  reloaded at `0x8068232C` (`lfs r0,0x34(r30)` = `0x807C974C`); 25.0 only feeds the `1/25`
  divisor at `0x806822F4`. Net tree change for this body: none.

- `audio/seq.rs` `fn_802769d0`: `0x80276A98 rlwinm r0,r3,2,0,29` + `0x80276AA0 add r3,r5,r0`
  scale the index and add the base in the 32-bit GPR, so any negative index other than the
  `-1` sentinel must wrap; the body formed a 64-bit host address.

- `audio/seq.rs` `fn_802746d0`: `0x802749A4..0x802749B4` computes `X = other*scale*ratio`,
  `Y = weight*(1-r)`, `X+Y`, `1.0+(X+Y)`, then `offset + ...`, all in single precision; the body
  grouped `(1.0 + X) + Y`.

- `audio/seq.rs` `fn_80274480`: the `ps_madd` dot is already exact - `x*a` (both f32) is exact in
  f64, `yz` is the single-rounded `ps_mul`, their f64 sum is exact, and the cast to f32 is the one
  rounding, which is the fused result.

- `objects/blocks/block_base.rs` five `((mode << 4) & 0x0FFF_FFFF)` sites: the listing is
  `rlwinm 4,0,27` (`& 0xFFFF_FFF0`); identical for every shipped caller (`mode` 0/1/2), so left as
  is (literal form would be `0xFFFF_FFF0`).

### Batches 149-169 (same day): stage, dvd, audio, enemies, objects

- `stage/line_mng.rs` `fn_800c18b0`: `0x800C18F4/0x800C1900` load `this+0x44`/`+0x40`,
  `0x800C1904/0C` add the node's `x`/`y`, `0x800C1910/18` divide by the `16.0` grid step
  (`0x8042C838`), and `0x800C191C..0x800C1958` truncate to int32, reinterpret as u32 and multiply
  back by the step before the `0x800C17A0` query; the body passed the raw node coordinates.

- `stage/ice.rs` `fn_8011e1a0`: `0x8011E3A4 extsb` before the `-1` test and `0x8011E3D0/0x8011E400
  extsb r5` before `0x8011EB00`; the name byte is signed.

- `stage/ice.rs` `fn_8011e420`: the same `extsb r5,r0` at `0x8011E554`, `0x8011E5D0` and
  `0x8011E640`; all three name arguments are signed.

- `runtime/dvd.rs` `fn_801db250`: `0x801DB268 cmpi r0,-255` compares the NAND error latch with
  `0xFFFFFF01` (the state-9 arming value), not `0xFFFFFFFF`; the shipped compare made the "first
  report" arm dead and the `0xFFFFFF02` consume unreachable.

- `runtime/dvd.rs` `dvd_read_completion_801cb010`: `0x801CB0B8` loads the old state object into r4
  and `0x801CB0E0 bcctr` runs the `+0x28` callback with r4 still holding it; the body called
  `call1(callback, 0)`, dropping the second argument.

- `runtime/dvd.rs` `fn_801dbd70`: `0x801DBE68 bcctr` invokes the completion with
  `SYSCONF_RESULT` and only then `0x801DBE6C stw r30,0x15C` clears the slot; the body cleared it
  before the call.

- `stage/bc.rs` `fn_80070900`: both arms are tail branches (`0x80070914`/`0x8007091C
  b 0x800708C0`), so `0x800708C0`'s r3 is this function's return; the body discarded it
  (callers `game/worldmap.rs:31330`, `player/player_base.rs:13866` store it at `+0x1128`).

- `stage/da_mask.rs` `fn_801260f0`: `0x80126278 fctiwz` converts the 8.0 word (`0x8042D740`) into
  r27, `0x801262EC cmp r26,r27` + `bc 12,1` loops while the `r26` limit (decremented by 16 at
  `0x801262E8`) is above 8; the body tested `snapped_y < limit`.

- `audio/seq.rs` `fn_8027be40`: `0x8027BEA8 neg`/`or`/`0x8027BEB0 rlwinm 1,31,31` is
  `(x|-x)>>31`, i.e. 1 for a **non-zero** byte-1; the body wrote 1 for zero, mislabelling every
  cooked entry as raw.

- `audio/seq.rs` `fn_8027c4b0`: `0x8027C550 lbz r3,0x0(r3)` + `0x8027C554 lwz r4,0x4(r4)`
  resolve the record from the tag **byte**; the body passed the whole word at `entry`.

- `audio/seq.rs` `fn_8027ede0`: `0x8027EE64 cmpl` + `bc 12,0` gate the wrap block on unsigned
  `value >= boundary`; the body used a signed compare (the arithmetic inside is signed).

- `audio/seq.rs` `fn_802720a0`: `0x80272174 fmuls` then `0x80272178 fdivs` round the product and
  the quotient in single precision; the body multiplied in f64 and rounded once.

- `runtime/dvd.rs` `fn_801d96d0`: `0x801D9728 bl 0x801D94A0` is followed by `0x801D972C
  bl 0x801DA570`, so the wrapper maps the core result (required now that the core returns it raw);
  the guard path (`-128`) still bypasses the mapper.

- `runtime/dvd.rs` `fn_801d9750`: same shape at `0x801D97A8`/`0x801D97AC`.

- `runtime/dvd.rs` `dvd_low_transaction_callback_801d1060` (high-confidence body): `0x801D10CC
  stb` + `0x801D10D0 ori r3,r3,8` set bit 3 of the callback result when the 4C78 byte was 1, and
  `0x801D10E4 lwz r12,0x0(r4)` / `0x801D10EC bcctr` pass `(result, context)`. The body called
  `call0` and never ORed 8.

- `enemies/piranha_plant_pipe_base.rs` `fn_8002d480`: `0x8002D570 fcmpo` + `cror 2,1,2` fold
  `v >= 0`, and `cntlzw>>5` of the extracted EQ bit is 1 only when that is false, so
  `side = !(v >= 0.0)` (v==0 and negatives take the 1 arm); the body used `v > 0.0`. The class
  argument also carries `0x8002D510 extsb` (`mr r6,r29` at `0x8002D53C`).

- `enemies/stalking_piranha_plant.rs` `fn_80b1aa20`: `0x80B1AA64 extsb` + `0x80B1AA68
  rlwinm 1,0,30` + `add r3,r28,r0` index the `+0x504` halfword array with the sign-extended class
  byte and wrap the add in 32 bits (two evaluations).

- `objects/blocks/block_help.rs` `fn_80b20de0`: `0x80B20DF0 mr r31,r3` keeps the actor in r3 for
  `bl 0x80064540`; the body used `call0` (guest r3 = 0).

- `objects/coins/coin.rs` `fn_80a3f450`: same at `0x80A3F460`/`0x80A3F470`; `call1(this)`.

- `audio/ax.rs` `fn_80195510`: `0x801955B4 stfs f31,0x924(r26)` stores level_b as a float (not a
  truncated word), and `0x801955A4 fmr f1,f30` passes **level_a** to `0x8019E9A0`; the body had the
  two levels swapped and truncated.

- `stage/strong_box.rs` `fn_8073dc50`: `0x8073DCD8 lhz r0,0xffff8730(r3)` + `cmpli 0x2EE` read the
  halfword (shipped `0x02EE`); the body's 32-bit read (`0x02EE02EE`) always cleared `+0x905` and
  made the item-collect arm dead.

### Batches 170-179 (same day): dvd, audio, stage, enemies, objects

- `runtime/dvd.rs` `fn_801dafa0`: the six callees are the two-halfword routines
  `0x802E4498` (`lhzu`/`cmpl` strcmp) and `0x802E4454` (`lhzu`/`sthu` memcpy), not the byte-wise
  `STRING_COMPARE 0x802E1AB4` / `MEMCPY 0x80004364`; the result is only compared with 0 and both
  copies move 0x20 bytes, so this is a call-target fidelity fix.

- `audio/ax.rs` `fn_80195fb0`: `0x80195FC0`/`0x80195FC8` keep `first`/`second` in r31/r30 and
  `0x80195FD4 bl 0x80195F90` still has them in r4/r5; the callee tails to `0x80266440` with both
  registers. The body used `call1(manager)`, dropping the pause/frame arguments.

- `stage/da_mask.rs` `fn_80125a30`: `0x80125A44 bl 0x800CD240` runs **before**
  `0x80125A4C lwz r3,0xffffa920(r13)` / `0x80125A50 lbz 0x20(r3)`; the body read the SDA
  pointer and mode first, so a callee that re-points `r13-0x56E0` would be observed differently.

- `enemies/polter.rs` `fn_80ae3c60`: after the block pair, `0x80AE3D48 mr r27,r3` rebinds r27 to the
  `0x80239E30` "pol_light" model and the three holder pairs store r27 at `0x80AE3D98`,
  `0x80AE3E00` and `0x80AE3E60`; the body passed `*block` in all three.

- Rejected: `stage/far_bg.rs` `fn_80115d10` half-extent swap. The listing stores `width*0.5` at
  `0xffffac7c(r13)` = `SDA_BASE - 0x5384` (`0x80115D40`) and `height*0.5` at `0xffffac84(r13)` =
  `SDA_BASE - 0x537C` (`0x80115D44`), exactly the body's `W89_SDA_5384_HALF_WIDTH` /
  `W89_SDA_537C_HALF_HEIGHT` lines. The proposed swap came from reading the two displacements
  backwards; no change.

- `runtime/dvd.rs` `fn_801da860`: `0x801DA8C4 bc 4,2,0x801DA95C` takes a failing `ISFS_MOUNT` to a
  tail that locks, sets `ISFS_STATE = 0`, restores interrupts and returns `map_isfs_error(code)`;
  the body fell through the home-path, hook installation, `state = 2` and NAND service and
  returned 0.

- `runtime/dvd.rs` `fn_801dd6f0`: both key comparisons sign-extend the key byte
  (`0x801DD744`/`0x801DD7A8 extsb`) before the xor with the text byte and `& 0xDF`; the body
  zero-extended it (latent for ASCII keys).

- `audio/ax.rs` `fn_8019a970` and `fn_8019aa70`: `0x8019AA40`/`0x8019AAEC lwz r3,0x0(r3)` load the
  row's first word for the non-zero test **and** pass it to `0x802674B0` (which stores `f1` at
  `r3+0xBC`); the bodies passed the row pointer, writing the level into the cue-slot record.

- `objects/coins/coin_red.rs` `fn_80af19b0`: `0x80AF1AA4 rlwinm r0,r30,2,22,29` masks the
  effect-slot return to its low byte before the `*4` index (`mask_table + 0x488 + (slot&0xFF)*4`);
  the body used the full 32-bit slot.

- `objects/lifts/line_spin_lift.rs` `fn_806eae50`: `0x806EAEB0 extsb` then `0x806EAEB4 cmpli 4` +
  `bc 4,0` is an **unsigned** guard, so bytes 0x80..0xFF skip the arm; the body's signed `< 4`
  entered it.

- `stage/da_mask.rs` `fn_80126310`: `0x8012633C bl 0x80125F10` resolves the player before the
  record read (`0x80126348`) and distance probe; the body deferred it into the speed arm.
### 2026-12-06 clean-worktree audit wave (p14): runtime, engine, stage, enemies, bosses

First wave after the 2026-12-04 pause; run in the clean worktree `C:\NSMBW-rust\p14`
at `9cc50ec`/`de53b75`. Every checked body is also recorded in
`docs/rust-plan/audit-ledger.tsv`.

- `runtime/input.rs` `fn_801e7960`: `0x801E7B30 fmuls f1,f2,f1` squares the
  weight before `0x801E7B34 fmuls f0,f0,f1` applies the scale; the body's
  `scale * weight * weight` rounded `(scale*w)` first.
- `runtime/input.rs` `fn_801e74c0`: the same pair at `0x801E7600`/`0x801E7604`,
  and the `& 0xFF` is `0x801E7614 rlwinm r8,r8,0,24,31`; patched the same way.
- `runtime/input.rs` `fn_801eae90`: `0x801EAF34 fmuls f6,f8,f7` folds the gain
  into the inner product and `0x801EAF40 fmuls f8,f8,f6` multiplies by it; the
  body had `(w*w)*gain`.
- `runtime/os.rs` `fn_801b4020`: `0x801B4050 lbz r3,0x13(r8)` reads the same byte
  lane the `0x801B4064 stb 0x13` writes; the guard read `+0x12`.
- `runtime/os.rs` `fn_801b7690`: `0x801B76B0 lbz r0,0x9(r1)` on the fill base
  `r1+8` is `info[1]`, not `info[7]`; and `0x801B7704..0C` tests sda(-0x5048)
  **before** the `0x801B7810` call and returns on non-zero.
- `runtime/os.rs` `fn_801b82f0`: `0x801B8418 addi r30,r5,1` stores index+1 only
  for a non-zero kind, so `r30` is the last non-zero index+1, not a count; the
  body's `seen` mis-indexed the `+0x98` kind word and the `aux` subtraction.
- `runtime/bt.rs` `fn_8022b3c0` / `fn_8022b3d0`: the four-byte thunks branch to
  DMA setup stubs (`0x801AC710` / `0x801AC740`) that build SPR 922/923 from
  `r3/r4/r5`; the bodies took no arguments and issued `call0`. Signatures now
  forward `(a, b, trigger)` with `call3`.
- `runtime/bt.rs` `fn_8022d5f0`: `0x8022D648`/`0x8022D658 extsb` sign-extend the
  two page bytes (`info[6]`, `info[4]`) before the `xoris 0x8000` conversion;
  the body widened them as `u8`.
- `runtime/bt.rs` `fn_8022d2f0`: both vtable counts are converted signed
  (`0x8022D334` / `0x8022D368 xoris`); `fn_8022d3c0` has the same signed count
  at `0x8022D3F4`.
- `bosses/junior_clown_car_b.rs` `fn_8069a680`: `0x8069A694 rlwinm` +
  `0x8069A698 slw` mask the shift count to five bits; the body shifted a `u64`
  by `(player & 0xFF) & 63`.
- `bosses/junior_clown_car_b.rs` `fn_8069a170`: `0x8069A1D8..E4` and
  `0x8069A1F8..FC` are two `bc 4,0` (LT==0) tests, so the band is the strict
  `lower < dy && dy < upper` and the fall-through returns 0 unless `dy < 0`;
  unordered lands in the 0 arm. The body's negated `>=` form returned 1 (and 2)
  on NaN. The constants at `0x807CA0BC`/`C0` are +-pi/8 exactly.
- `engine/main_loop.rs` `fn_802e2c8c`: `0x802E2F1C sth r7,0x2e(r1)` lands in the
  record copied to `r1+0x18`, so the `'d'` byte is record+7; the body wrote
  record+6 and the callee read the halfword at +6 as `0x6400`.
- `engine/main_loop.rs` `fn_802e9874`, `fn_802e98a0`, `fn_802e992c`,
  `fn_802e9940`, `fn_802e9820` and `fn_802e9d3c`: every listing sets
  `r3 = 0x804256D0` before the `bcctr`; the bodies used `call0` (or
  `call0_ret`), so the handler saw a stale `r3`. They now pass
  `HANDLER_SLOT_804256D0` with `call1`.
- `engine/display.rs` `fn_800de020`: `0x800DE1C4 addi r0,r5,4` advances the
  stream cursor by **4** in the `0x00800000` (signed-halfword) arm, not 2.
- `stage/bc.rs` `fn_80071dc0`: the grid record is the incoming `r4`
  (`0x80071E08 lwz r0,0x8(r4)` / `0x80071E0C lwz r5,0x4(r4)`), never
  `this+0x10`; the near offset is a single-precision `fsubs`
  (`0x800720B8`); and the probe kind is masked to a byte
  (`0x80071F40 rlwinm r3,r3,0,24,31`).
- `stage/bg.rs` `fn_80078670`: `0x8007871C..24` keeps the arm when
  `scale <= split`; the body had `split <= scale`.
- `enemies/swoop.rs` `fn_80a0b770`: `0x80A0B7BC..D8` compares player.x with
  this.x and returns 1 only when player.x > this.x; the body's operands were
  swapped (1 when this.x > player.x).
- `enemies/swoop.rs` `fn_80a0c2d0`: `0x80A0C3D4..E8` gives side 1 only for
  `target.x - self.x > 0`; the body tested `0 <= dx`.
- `enemies/swoop.rs` `fn_80a0a730`, `fn_80a0a8a0`, `fn_80a0aa10`: the two stack
  pairs passed to `0x801650D0`/`0x80166830` hold the `0x80239E30` **animation**
  and the clip/track (`0x80A0A7C4 stw r31,0x14(r1)` et al.), not the model that
  is stored only into the actor; the bodies passed `model`.

Notes and open items from the same wave:

- `runtime/os.rs` `fn_8025f0c0`: `rlwinm 31,31,31` / `0,31,31` really is
  `bits&1` / `(bits>>1)&1`; `fn_801b3e20`'s fixed `0x8038E91C` accesses are
  reachable on every non-re-entrant path because `fn_801b4020` clears the lock.
- `runtime/bt.rs` `fn_80247a50` reloads the vtable and slot inside the loop
  while the body hoists them (differs only if a `vtable+0x40` method re-points
  `table[0]`); `fn_80229e20`'s trailing signed-clamp block is unreachable as
  emitted and matches the body.
- `runtime/cpp.rs` / `engine/main_loop.rs`: `fn_802e29d0`'s doc labels
  `0x802DCFFC`/`0x802DCDD8` as quotient/remainder; the listing is the reverse
  (digit from `0x802DCFFC`, quotient from `0x802DCDD8`) and the code is right.
- `audio/ax.rs`: the `fn_801a0e90` doc says "eight then four" DSP addresses;
  the listing has **six** in each arm and the code already pushes six. The
  `0xFFFF_FFFF` doc phrase is wrong: the original stores float **C** (the code
  stores C). `fn_80195bf0`'s release call passes `r4` through, not `0`.
- `audio/seq.rs` / `audio/ax.rs`: frame-slot scratch (`r1+8`) is modelled as a
  `GuestLocal`; harmless for the callees read, same class as the `banzai_bill`
  note. `fn_8027a900`, `fn_80279b70`, `fn_8027b960`, `fn_801a0e90` listed.
- `engine/display.rs` / `engine/dsys.rs` reload nits: `fn_800d70e0` re-reads
  `[object+0x08]` and `0x80355EF8+slot*4` per dispatch; `fn_800e65e0` reloads
  `[stream]` before the second call; `fn_800eb410` re-reads `+0x141`;
  `fn_800e8dc0` stores `previous+0x54` before `node+0x50`; `fn_800daa10` reads
  its forward link after the filter calls and seeds `best_angle` from an
  uninitialised register.
- `enemies/remocon_cannon.rs` `fn_80af2f60`: `0x80AF2FC4 bl 0x80A00150` is the
  REL import placeholder (`b 0x80160A10`, a lone `blr` in `main.elf`), the same
  unresolved class as `bosses/wendy_tower.rs` `fn_80c4b230`; the loop and guards
  are literal, only the resolved callee is missing.
- `enemies/clampy.rs` `fn_80a01040`: the first probe is tested as a word and the
  second as a byte (`0x80A010BC rlwinm 0,24,31`); the body tests both as words
  (inert for a `bool` return).
- `enemies/bramball.rs` `fn_80a7bd30`: `!(1u8 << index)` needs `index < 8`; the
  original `slw` masks the count to five bits (shipped table is `00 01 01 00`).
- `objects/blocks/question_balloon.rs` `fn_80112db0`: the `16.0 + projected`
  comparison is an f64 sum while `0x80112E14 fadds` rounds to single first.
- `stage/ice.rs` `fn_8011f630` calls `0x80162590` with `call0_u32` while the
  listing still has `r3 = object`; explicit `call1` is the faithful form.
- `enemies/swoop.rs` `fn_80a0a730/8a0/aa10` after the fix: the locals are named
  `animation_and_clip`/`animation_and_track`.


### 2026-12-06 clean-worktree wave 2 (lanes L71-L80): runtime, engine, audio, bosses

- `runtime/bt.rs` `fn_8022852c`: `0x802285D0 rlwinm r0,r28,0,19,31` masks the
  **length**; the command word used the buffer pointer instead.
- `runtime/bt.rs` `fn_8022c600`: `0x8022C8E4/0x8022C8E8` store the same level
  word as `+0x2C` into `+0x38`/`+0x3C`; the body wrote `1`.
- `runtime/bt.rs` `fn_80227cc0`: `0x80227D14` re-tests `SDA_EXI_READY` **outside**
  the first block, so the state store is a sibling, not a nested arm.
- `runtime/bt.rs` `fn_80229990`, `fn_802293b0`, `fn_80229860`: `context+8` is a
  float (`lfs` at `0x802299E8`/`0x80229AAC` and the two twins); six sites used
  `read_i32(..) as f32`.
- `runtime/dvd.rs` `fn_801da990`: the 64-bit `500 - quotient` test exits on
  `quotient <= 500` (`0x801DAA24..38`); the body used `<`.
- `runtime/os.rs` `fn_801b2670`: the MEM_PROT base/end pair is
  `0xCC004000`/`0xCC004002` (`0x801B26DC/0x801B26E8`), not `+0x2E`/`+0x30`.
- `runtime/os.rs` `fn_801b2be0`: `0x801B2C2C sth r0,0x4028(r3)` writes the
  halfword register; the body used `write_u8`.
- `runtime/input.rs` `fn_801e93b0`: `0x801E94C4 lha r9,0x6(r29)` is ORed back
  after the Z field is assembled, so the low bits already in `out+6` survive.
- `runtime/input.rs` `fn_801e83e0` (and the four siblings at `fn_801e8270`,
  `fn_801e82d0`, `fn_801e8700`, `fn_801e8850`, `fn_801e8ee0`): `0x801E8484
  rlwinm r0,r0,25,31,31` takes **bit 7** of the report byte; all six sites had
  `>> 6`.
- `runtime/input.rs` `fn_801e7380` / `fn_801e6d10`: `0x801E73DC..F0`
  (`cntlzw` + `rlwinm 27,5,31`) selects buffer half **1 when the byte is zero**,
  index 0 otherwise; the bodies used the byte as the index.
- `runtime/input.rs` `fn_801e4a40`: only the first `0x801EA820` queue call sends
  seven bytes; the other three send one (`0x801E4B40/58/70 li r5,1`).
- `runtime/input.rs` `fn_801e0700`: `r28` starts at `-1`, keeps the first free
  channel (`0x801E07A8..BC`) and a key match overrides it (`0x801E07A0`); the
  body started at 0 and returned the last index when nothing matched.
- `runtime/input.rs` `fn_801faf0c`: `0x801FAF78/0x801FAF84` index a **word**
  table at `index*4`; the body read `u8(base+index)`.
- `runtime/cpp.rs` `fn_802d6ac0`: the gate probe `0x80270310` receives the
  object returned by `0x80270B70` (`0x802D6B00/04`); the body passed `0`.
- `engine/main_loop.rs` `fn_802ec374`, `fn_802ec4c4`, `fn_802ec5bc`,
  `fn_802ec6f8`, `fn_802ec85c`: the prelude is a single `stb` to
  `0x8035162D` (`0x802EC51C` et al.); the bodies rewrote the whole word.
- `engine/display.rs` `fn_800d62f0`: the limit is the zero-extended halfword at
  `handle+0x20` (`0x800D63C8/0x800D63D8`), not the row word re-read as `f32`.
- `engine/display.rs` `fn_800d19e0`: the listing's `r3` is the record and `r4`
  the grid state (`0x800D1A70/0x800D1A74`, stores through `r28 = r3`, arrays
  through `r29 = r4`); the parameter names were swapped.
- `engine/dsys.rs` `fn_800e3ba0`: the `+0x120E` index byte is read from
  `G_STATE_54B8` (`0x800E3E8C/0x800E3E94`), and the slot-fill loop runs eight
  times (`0x800E3BC8 li r0,8` + `bdnz`), not nine.
- `engine/dsys.rs` `fn_800e2de0` / `fn_800e2f10`: the three control points are
  `start+12k`, `+12`, `+24` (resp. `+8` stride) and all advance together
  (`0x800E2E1C/20`, `0x800E2F4C/50`); the bodies re-derived the middle point
  from `previous`, making p0 == p1.
- `engine/dsys.rs` `fn_800ee850`: `found` is assigned only on the match path
  (`0x800EE8C8`); the body set it on every probe.
- `engine/dsys.rs` `fn_800edf70`: the texture descriptor is 0x28 bytes; the
  `0x80170808 stw r31,0x24(r30)` pointer is read back at `0x80170854` and
  `0x80170900`, so the `[u32; 8]` local was one word short.
- `bosses/junior_clown_car_c.rs` `fn_806a13c0`: the tail recursion receives the
  fifth probed node (`0x806A1474 lwz r3,0x30(r31)`), i.e. `current`, not its
  `+0x30`.
- `bosses/obj_iggy_wanwan.rs` `fn_8070e1b0`: `0x8070E250..268` is the
  `neg`/`or`/`rlwinm 1,31,31` **non-zero** idiom (`0x8015F470` returns 0/1),
  and the spread is `CA3C * (CA10 * radius[0])` (`0x8070E274..280`).

Open from the same wave:

- `runtime/os.rs` `fn_801b2bc0` is an `rfi` leaf (`srr0 = target & ~3`,
  `srr1 = msr & 0xFFFFFFCF`, `rfi`); the body still calls `0x801ACE30` with the
  code address as a context. A faithful model needs an SRR/rfi harness hook, so
  it is left for the next pass rather than half-fixed.
- `audio/ax.rs` `fn_80195300`: the record passed to `0x8027B270` is 32 bytes
  (words 6/7 explicitly cleared) while the body allocates three; the callee's
  use of `+0x18/+0x1C` is unread. `fn_80195490` is a tail call whose return the
  body drops; `fn_8019f370` enters the direct callback with `r3 = callback`.
- `audio/seq.rs` `fn_8027a310` forwards neither hidden argument; `fn_8027e590`
  hoists a slot word the listing reloads.
- `runtime/cpp.rs` / `engine/main_loop.rs`: `fn_802d6e00`'s second hook is
  reached with no register setup; `fn_802eb268` keeps its scratch in the arena
  rather than the original frame slots.
- `engine/dsys.rs` `fn_800f8230` re-reads `+0x6BC` after a vcall; `fn_800e2de0`
  / `fn_800e2f10` still return `()` where the listing returns the cursor.
- `runtime/bt.rs` `fn_8022c9c0` collapses the four-way kind table to
  `kind < 2`; `engine/display.rs` `fn_800d3380` enters `0x80165520` with `r8`
  unset; `fn_800df890` truncates `-limit` to a halfword in the listing only.
- `runtime/dvd.rs` `fn_801db2b0` does not save `r5..r10` in its `va_list`;
  `fn_801de010` was certified only through its first ~1.5 KB.
- `runtime/input.rs` `fn_801de9d0` compares the low quotient word signed;
  `fn_801e1630` zeroes stack bytes the original leaves uninitialised.
- `runtime/os.rs` `fn_801b3ce0` drops a 26-bit mask on the command word;
  `fn_801b3670` passes a different (aliasing) scratch buffer.
- `audio/ax.rs` `fn_80195300` and `audio/seq.rs` `fn_8027a310` remain the only
  shape-level uncertainties in those files.
- `bosses/obj_iggy_wanwan.rs` `fn_8069ea30` still calls `rel(0x80C33C60)`
  through the unresolved `0x80600150` stub; `enemies/remocon_cannon.rs`
  `fn_80af2f60` has the same import shape.
- `engine/display.rs` / `engine/dsys.rs` reload and store-order nits recorded in
  the wave-1 section still stand.


### 2026-12-06 follow-ups: sweep-left36 and lanes L85/L89

- `engine/dsys.rs` `fn_800ee850`: the first sweep that included this body
  (`sweep-left36`, scenes e14/e20) panicked with "guest address is wider than
  32 bits". `FN_8023B2A0` returns a 32-bit pointer in `entry: i32` and
  `entry as usize` sign-extended it; the read is now `(entry as u32 as usize)`.
  This was pre-existing and only surfaced once the body entered a sweep set.
- `stage/ice.rs` `fn_8011ea00`: the first `0x8011DCE0` argument is `partner`
  (`[arg2+4]`, `0x8011EA14/0x8011EA50`), not the record itself.
- `stage/ice.rs` `fn_8011f8d0`: `8.0` is added after `y + +0x5B8`
  (`0x8011F91C..930`), not before.
- `runtime/dvd.rs` `fn_801dc6a0`: `0x801DC6D0/0x801DC6D4` skip the lookup and
  return false for a null destination; the body ran the lookup and copy.

Still open from these lanes: `fn_8011f130`'s hint mask, `fn_8011d050`'s
`-0x5B54`/`-0x5B10` constants (values coincidentally equal), and `fn_801d5940`
(the varargs register-save stub).


## Tools

- The lockstep checker does not compare writes to the GX FIFO (0xCC008000); review FIFO-writing bodies
  against their listing.

## 2026-12-03 second audit wave (DeepSeek, unheld folders)

Ten parallel lanes over the folders no other AI held (`world_map/`, `ui/`,
`resource/`, `game/` except `player.rs`, `menus/`, `hud/`, `framework/`,
`game_data/`, `scenes/`, `render/`). Every fix below was decoded from the
shipped PowerPC; the runtime lockstep gate cannot be built on this host (no
MSVC linker or CMake), so `cargo check --lib` (0 errors, 24 warnings) plus the
listings are the evidence. Full per-lane notes are in `docs/rust-plan/audit-2026-12-03/lane-*.md`.

### Lane A: world_map/player.rs, sub_player.rs (39 bodies, 5 fixed)

- `0x807986B0`, `0x807987E0`: `+0x2B4` is the `s16` at `0x8031D454`
  (`0x807986CC lha`, `0x8079880C lha`), stored with `stw`; the body read a
  `u32` and lost the sign.
- `0x80780E20`: `r29` is `0x807CF608` (`0x80780E44/48`), so the two scale arms
  are the constants: level present stores `+0x1C8(r29)` = `0x807CF7D0` (0.95)
  at `0x80780E94/98`, absent stores `+0x94(r29)` = `0x807CF69C` (1.0) at
  `0x80780EA0/A4`; the body had them the other way round.
- `0x807816B0`: the listing divides before scaling - `(angle_rate*index)/
  (count-1)` at `0x80781724/3C`, then `*32767` (`0x80781754`), then `/180`
  (`0x80781764`); the body multiplied by 32767 first.
- `0x80798F10`: returns the index (`0x807991E0 mr r3,r31`; the index was saved
  at `0x80798F48`), not the pose word.

### Lane B: killer_bullet/map/island/killer/multi_course_select (36 bodies, 5 fixed)

- `0x80768590`: the overlap probe `0x80768680` is called unconditionally
  (`0x8076863C bl`) and only its result is discarded while carrying; the body
  skipped the call.
- `0x80772AD0`: the half-span in the second arm is the signed floor
  `(span + sign) >> 1` (`0x80772B88 rlwinm ...,1,31,31` extracts the sign,
  `0x80772B8C add`, `0x80772B90 srawi`), not an unsigned `span / 2`.
- `0x8062D120`: the pane table `0x807C7AE0` is indexed by the selector word
  (`0x8062D168 lwzx r0,r31,r0`, `r0 = selector << 2` from `0x8062D160`), not
  by the loop counter.
- `0x806306C0`: the else arm forwards the `0x807C7BF0` table word in `r4`
  (`0x806306FC lwzx`, call at `0x8063076C`), not the course index.
- `0x80630E60`: the record is at `r1+8` (`0x80630E84 addi r3,r1,8`) and word 3
  (`r1+0x14`) is never written; the body zero-filled it.

### Lane C: world_map course/select/koopa ship (63 bodies, 5 fixed)

- `0x807702A0`, `0x807706B0`, `0x80770840`: `0x80816C64`, `0x80816C88` are
  `s16` table halfwords read with `lha` (`0x807703EC`, `0x80770404`,
  `0x80770728`, `0x807708C0`); the body read words, turning 90 into 5,898,240
  and 30 into `0x001E0000`.
- `0x80788090`: the part table stores the word's low byte (`0x807881A0 lwz`,
  `0x807881A8 stb`); the body read the big-endian high byte.
- `0x807B9E40`: `0x8042A254` is cleared with `stw` (`0x807B9E90`), not one byte.

### Lane E: ui/lyt.rs (35 bodies, 10 fixed)

- `0x8017F450`: the 16-byte copy at `0x8017F4A8` is `memcpy` (`0x80004364`),
  not `strncpy` (`0x802E19F8`).
- `0x80189B50`, `0x80189BC0`, `0x80189C30`, `0x80189A80`, `0x8018BCA0`,
  `0x8018E660`: the font-metric virtual results are the signed `xoris 0x8000`
  + `2^52 + 2^31` conversion (`0x80189B78`, `0x80189BE8/F8`,
  `0x80189C58/68`, `0x80189AC8`, `0x80189B00`, `0x8018BCE8`,
  `0x8018E6A8/B8`); the body divided unsigned.
- `0x80193740`: product order is `(minute*second)*percent`
  (`0x801937CC fmuls f1,f1,f0` then `0x801937DC fmuls f1,f0,f1`); the body
  grouped percent first.
- `0x801938C0`: `0x8019392C rlwinm r0,r0,0,15,13` clears bit 14; the body
  cleared bit 17.
- `0x80193FF0`: command `+0x14` is `stfs` (`0x80194180`); the body stored the
  numeric cast.

### Lane F: ui/menu.rs, ui/hud.rs (34 bodies, 8 fixed)

- `0x80170980`: `fdivs` at `0x801709C0` keeps the scale in single; the body
  divided in `f64`.
- `0x80173620`: `0x801DFB40`'s result is masked to a byte
  (`0x801737B0 rlwinm ...,24,31`) before `< 0x56`.
- `0x80174CC0`: the listing computes `A*(B*curve)` (`0x80174D1C/20`).
- `0x8017D520`: the final sum is low-value, high-value, low-slope, high-slope
  (`0x8017D6C8..D0`); the body had the reverse order.
- `0x8017E380`: the base constructor gets `this` (`0x8017E394 bl` with
  `r3 = this`), so `call1`, not `call0`.
- `0x80173880`: the record base is `[this+0x20]` (`0x801738AC`), not
  `[this+8]`.
- `0x80172840`: the chain descriptor is `0x80377FD8` (`0x80172854/64/98`).
- `0x8001CBF0`: the singleton is `SDA_BASE - 0x5940` (`0x8001CC04`), not
  `-0x59EC`, and the slot `+0x1C` call keeps `r4 = 0x80352670`
  (`0x8001CC44/60`), so it needs `call2`.

### Lane K: menus (53 bodies, 5 fixed)

- `0x8010DC80`: `lwzu r12,0x5C(r3)` (`0x8010DD24`) leaves `r3 = owner+0x5C`
  for the slot `+0x28` call; also `previous > 3` (`0x8010DD10`) skips only the
  four-word `+0xB8E` test, not the following checks.
- `0x80615E80`: the loop bound is `cmpli`/`bgtlr` (`0x80615EE0`), so the
  compare is unsigned.
- `0x80603860`: `0x8042A480` is dereferenced twice (`0x806038E0/E8`,
  `0x806038F0`).
- `0x806258D0`: `0x800CE210`'s result is masked to a byte
  (`0x80625920 rlwinm rc ...,0,24,31`).
- `0x80625AC0`: the effect block is 16 words at `r1+8`: words 0-2 are the
  `+0x90`/`+0xA0`/`0x807C6F80` singles, word 3 is untouched, words 4-15 copy
  `widget+0x84..0xB0`.

### Lane L: hud, framework, game_data (51 bodies, 2 fixed)

- `0x8060EA50`: record word 2 is the `lfs` value at `0x807C69F4`
  (`0x8060EA60 lfs`, `0x8060EAF0 stfs`), not its address.
- `0x800B6250`: `0x800B6274 rlwinm r0,r0,3,31,31` extracts bit 28 of
  `state+0x64`; the body used bit 29.

### Lane G: resource/archive.rs (41 bodies, 12 fixed)

- `0x80269E10`: the budget/count test is the signed `cmp` at `0x80269E28`.
- `0x8026DBA0`, `0x802610C0`, `0x80261B20`, `0x80261BF0`, `0x80266250`,
  `0x80266440`, `0x802666C0`, `0x80269740` and the local `ramp_80260000`
  helper: every cursor/duration conversion is the signed `xoris 0x8000` +
  `2^52 + 2^31` idiom (`0x8026DBD8`, `0x802610F8/100`, `0x80261B5C/64`,
  `0x80261C94/C9C`, `0x80266354`, `0x802664CC/65E8`, `0x80266730`,
  `0x802697F8/9864`), not a `u32 as f32` cast.
- `0x802B4EE0`: the spline products follow the exact `f32` sequence at
  `0x802B501C..0x802B5088` (order changes the rounding).
- `0x802B8F70` (`arc_heap_free`): the free hook's context is three words
  (`0x802B8FC0..CC`), the third being the free-list target.

### Lane I: game/stage.rs, task.rs (27 bodies, 6 fixed)

- `0x8015F480`: the final overshoot product is `fmuls` (`0x8015F4C0`), so it
  needs `platform::fmuls`, not an `f64` multiply.
- `0x80080880`: `0x800808E8 fcmpo` + `0x800808F0 rlwinm r0,r0,2,31,31` +
  `cntlzw` is `!(extent > hi)`; the body had `hi < extent`.
- `0x800C3B50`: `0x800C3B60..8C` installs `count` in `ctr` with a zero guard,
  so the `0x4000` step runs exactly `count` times; the old `loop` never
  terminated for `count == 0`.
- `0x800722C0`: the filter argument is double-dereferenced
  (`0x800722FC lwz`, `0x80072308 lwz r30,0(r3)`).
- `0x800BC2E0`: `0x800BC420 stfs f31,0xC0` stores the third float argument
  (f3), not `scale`.
- `0x800BC5D0`: `0x800BC66C stfs f31,0xC0` stores the second float argument
  (f2), not `scale`.

### Lane J: game/worldmap.rs, enemies.rs (46 bodies, 4 fixed)

- `0x801430E0`: the ceiling sum adds `owner.y + patch/scale` first
  (`0x80143218 fadds`), then the high-low term.
- `0x80103410`: the wrapper does `mr r9,r8; mr r8,r7; li r7,0` before the
  tail branch, so the target receives `(base,tag,p3,p4,0,p5,p6)` and the
  incoming `r9` is dropped.
- `0x80A3CDD0`: the squared length groups `x*x + y*y` first
  (`0x80A3CDF4..E08`), then adds `z*z`.
- `0x80B2A360`: the success store reloads the scene pointer from
  `0x80429DD0` (`0x80B2A46C`) for the second `+0x909CB` write.

### Lane N: world_map misc (28 bodies, 4 fixed)

- `0x80102DB0`: `0x80102DDC fdivs` keeps the quotient in single; the body
  divided in `f64` before narrowing.
- `0x80106620`: the spline output pairs the `index+1` point with `w3` and the
  `index+2` point with `w2` (`0x801067C4/CC`, `0x801067D0/6800`); the body had
  the two terms crossed. The four weights are pure `f32` in the listing's
  association: `w0 = span*((scale*wa - wb) - t)`,
  `w1 = c + ((scale-span)*wb + (span-q)*wa)`,
  `w2 = span*(wb-wa)`,
  `w3 = span*t + ((span-scale)*wb + (q-scale*span)*wa)`.
- `0x807A0BD0`: the third `+0xAC` vcall argument is `*(node+4)`
  (`0x807A0C00` load, `0x807A0C0C` use), not `node+4`.

### Lane O: resource registry/bres (30 bodies, 3 fixed)

- `0x80161180`: the table index is `rlwinm r0,r0,1,0,30` then `lhzx`, so both
  the doubled index and the base addition wrap in the 32-bit GPR; a negative
  index must read below the table base, not form a 64-bit host address.
- `0x8016E3A0`: the plane dot's first term is fused `ps_madd`, so
  `platform::fmadds(nx, x, yy)` avoids the double rounding.
- `0x80238930`: the beam degree factor is `r2-0x4B94` (`0x8023896C`), not the
  equal-valued copy at `r2-0x4B34`.

### Lane P: scenes (46 bodies, 2 fixed)

- `0x807B8CB0`: `lis 0x8043` + the sign-extended `lwz -0x5FC8(r3)`
  (`0x807B8DA8`) is `0x8042A038`; likewise `0x8042A1C8`, `0x80429E98`,
  `0x8042A225` for the other cells (0x807B8D74/78/8E28). The body used the
  unmapped `0x8043xxxx` addresses.
- `0x807ADC00`: the second rectangle call re-reads the raw `screen+4` height
  (`0x807ADD08 lhz`, `0x807ADD20 fsubs`); only the first call uses the scaled
  value.

### Lane Q: render (20 bodies, 7 fixed)

- `0x8000E910`: r5 is the translation pair applied last and r6 the two scale
  factors multiplying the global's `u16` fields (`0x8000EAC4/EAD4` scale,
  `0x8000EB98/EB9C` translate); the body had the roles inverted.
- `0x802A0660`: the projection word is read with `lfs` + `fctiwz`
  (`0x802A06F4`), i.e. the float value truncated, not its bit pattern; the
  `direction[2]` arm also takes negative or unordered (`0x802A0750 cror`).
- `0x80282040`: the band's lower-right output is `-0.12 + (2d + 0.88x)`
  (`0x802820F4/FC`), not `(-0.12 + 2d) + 0.88x`.
- `sincos_table`, `band_table_sincos`, `0x80296260`, `0x802963B0`: the
  `ps_madds0/ps_madds1` steps are fused (`0x802961BC`, `0x80296320/3C/94`), so
  they use `platform::fmadds`, not `f64` add + `f32` cast.

### Lane S: ui/menu.rs, ui/hud.rs (29 bodies, 4 fixed)

- `0x8017D1D0`: `+0x458` is the signed `xoris 0x8000` + `2^52 + 2^31`
  conversion (`0x8017D334..368`), so it is read as `i32` for both the `+0x79C`
  store and the callback argument.
- `0x801769B0` state `0x10`: `+0x79C` is `lfs` (`0x80177C44`) and the scale is
  `fdivs` (`0x80177C4C`); the body read an `i32` and multiplied in `f64`.
- `0x801769B0` state `0x13` else: the `0x458-0x454` difference is
  sign-converted (`0x801782C4..E0`) and `+0x79C` is `lfs` (`0x801782D4`).
- `scroll_progress`: the index is sign-converted and divided with `fdivs`
  (`0x801799F0..A08`, repeated at `0x80179A64`, `0x80179CC0`, `0x80179D44`).
- `0x8002F870`: `0x8002F8E8 rlwinm r0,r0,1,0,30` clears only the LSB, so the
  mask is `0xFFFF_FFFE`; the body dropped the sign bit.

### Lane U: ui/lyt.rs (25 bodies, 3 fixed)

- `0x8018D540` and its wide twin `0x8018FF00`: text tag 4 returns the consumed
  `length` (`0x8018D7E4 mr r3,r30`, `0x801901A4`), and the glyph advance rounds
  the `fmuls` product before `fadds` (`0x8018D888/8C`, `0x80190248/4C`); the
  body returned `cursor-text` and computed the advance in `f64`.
- `0x80185870`: the same `fmuls`-then-`fadds` rounding (`0x80185B74/78`); its
  tag-4 path already returned `length` (`0x80185AD0`).

### Lane V: resource/archive.rs (30 bodies, 7 fixed)

- `arc_get_file_array` (`0x802B78A0`): the callback context is
  `{files, capacity, &count}` (`0x802B78B0..D8`, callback `0x802B7874..94`)
  and the count lives in a separate word.
- `0x802BFF70`: the flush call at `0x802BFFDC` still has `out` in `r3`, so it
  is `call1(FN_802C0010, out)`.
- `0x8026DC40`: the products are `46C4 * this[0x14]` then `46C8 * that`
  (`0x8026DC78/7C`).
- `0x802B8450`, `0x802B84B0`, `0x802B8510`, `0x802B8570`: the decoder wrappers
  only set `r3`; the callees read `r4` (source) and `r5` (length)
  (`0x801D6B7C/BB0`, `0x801D68D4/900`, `0x801D6F74/84`, `0x801D7D78/80`), so
  all four forward `src` and `len`.

### Lane R: menus remainder (70 bodies, 2 fixed)

- `0x80613680`: the `0x80069530` cue value is queried after the first
  `0x80195380` cue (`0x80613700` cue, `0x80613710` query, `0x8061371C` second
  cue), not before both.
- `0x8010C510`: the timer-expiry tail `0x8010C780` still has `r3 = this` and
  `r4 = index` at the call, so it is `call2`, not `call0`.

### Lane W: game/stage.rs (20 bodies, 4 fixed)

- `0x800CACB0`: `0x800CACD8` calls the cave-count getter with `r3` still the
  texture record (the callee reads `+4/+6/+7`).
- `0x8007BD40`: the two axes clamp up to `1.0` first and then down to `depth`
  (`0x8007BE18..30`, `0x8007BE74..84`); the vertical sum is
  `(top + (z0 - z1)) + bottom`.
- `0x800A4C40`: `0x800A4C68/70` are `extsb` + `xoris 0x8000`, so the table
  entries are signed bytes (`0xFF/0xE0/0xFC` are -1/-32/-4, not 255/224/252).
- `0x800909A0`: `0x800909D4 rlwinm r31,r0,24,28,31` is `(flags>>8)&0xF` (not
  `>>4`), and `0x80078520` receives the child slot reloaded after the relink
  (`0x80090C5C`), not the pre-relink child.

### Lane X: world_map/player.rs, sub_player.rs (31 bodies, 2 fixed)

- `0x8079A7D0`: `0x8079A7FC` calls `0x80775150` with `r4` still the record id
  (the callee forwards it to `0x800F32F0` and reads `+0x50`), so the call takes
  `(scene, id)`.
- `0x80780010`: the three stack vectors were crossed. The original clears
  A(`r1+0x2C`).Y and C(`r1+0x14`).Y (`0x80780118/120`), passes A to
  `0x80780BD0` (`0x80780134`) and B,C to `0x807813F0` (`0x80780144/148`).

### Lane AA: world_map misc, second pass (34 bodies, 5 fixed)

- `0x807A0090`: the post-transform offsets are the table values, not zero -
  `0x8081BEA4/A8/AC` = 0/20/0 (`0x807A0188`) and `0x8081BEF0/F4/F8` = -50/0/200
  (`0x807A0228..234`).
- `0x8075DA30`: the spawn id is the `lha` at `0x808147D4` (`0x8075DAB0`), i.e.
  the signed halfword 60, not the word `0x003C0000`.
- `0x8075DC40`: the third spawn float `f1` is reloaded from `[r8+0x4C]`
  (`0x8075DCF0`), not the 2.5 constant used for the two scaled components.
  **Re-decoded and corrected during review:** the two spawn arms must stay in
  listing order - the fallthrough arm loads f2 from `[r8+0x54]` and f3 from
  `[r8+0x58]` (`0x8075DCD0/8`), the branch arm the reverse (`0x8075DD08/10`).
  `r8 = record - 0x48`, so `+0x4C/54/58` are `record+0x04/0x0C/0x10`.
- `0x80776440`: `0x807765E8 cror 2,0,2` is LT|EQ, i.e. `abs(d) <= eps` (not
  `!(abs(d) >= eps)`, which is also true for NaN).
- `0x8076DA30` state 1: the `0x8076E490` rate is the 0.5 constant at
  `0x807CF228` (`0x8076DBAC`), not 1.5.

### Lane AB: resource/archive.rs, second pass (37 bodies, 6 fixed)

- `0x8026F630`: `addi r3,r3,8` + tail branch keeps `r4`/`r5`, so the range
  remover `0x8026D9B0` is three-argument `(this+8, start, len)`.
- `0x802B68B0`, `0x802B2BC0`, `0x802B2C70`: the heap free `0x801D5550` takes
  `(root_heap, block)` - the live `+0x04`/`+0x40` block stays in `r4`
  (`0x802B68D8/E8`, `0x802B2BFC/2C08`, `0x802B2D3C/2D48`).
- `ramp_102` (used by `0x80260AF0` and friends): the inlined
  `fsubs`/`fmuls`/`fdivs`/`fadds` sequence (`0x80260C04..20`,
  `0x80266E70..8C`, `0x80261370..90`) rounds every step to `f32`.
- `0x802B4DF0`: the window delta is `fsubs f1,f1,f2` at `0x802B4E98`, so both
  operands are narrowed before subtracting.

### Lane AC: ui/menu.rs, ui/hud.rs, second pass (20 bodies, 7 fixed)

- `0x8002E020`: `0x800A7C00` gets `r4 = 0` (`0x8002E0AC`), and the manager is
  `SDA-0x5630` (`0x8002E0D0`), not `-0x5770`.
- `0x8003A5D0`: the mask is `rlwinm 1,0,30` = `0xFFFF_FFFE` (`0x8003A718`), and
  the second `0x80070BA0` y operand is `16.0 + y` (`0x8003A664/674`).
- `0x80171E10`: `found` is set whenever the `+0x48` test accepts; only
  `selected` depends on `+0x4C` (`0x80171E9C..C4`).
- `0x8017A120`, `0x8017AF70`, `0x8017BA40`: `0x8017CF10` is `(menu,
  button_table)` (`0x8017A138/144`, `0x8017AF84/8C`, `0x8017BA70/7C`), so the
  two latter bodies take the second object and forward it.
- `0x80178C50`: the frame count is `fdivs` + `fadds` (`0x80178D6C/70/74`), not
  `f64` arithmetic.

### Lane AE: world_map/player.rs, sub_player.rs, final pass (9 bodies, 1 fixed)

- `0x8077FA10`: `0x80160AE0` receives `actor+0xAC` (`0x8077FAB4 addi
  r3,r30,172`), not `actor`.

### Lane Z: resource registry/bres, second pass (30 bodies, 8 fixed)

- `0x8016E230`: the depth/lateral/vertical folds are `c + (z + (x + y))`
  (`0x8016E25C/E268/E26C`, `E2C0/E2CC/E2D0`, `E334/E340/E344`).
- `0x80165AE0`, `0x801666E0`, `0x801672D0`, `0x80167E50`: the `1.0`/`-1.0`
  slots are `r2-0x5418/-0x5414`, `-0x5408/-0x5404`, `-0x53F8/-0x53F4`,
  `-0x53E8/-0x53E4` (`0x80165B24/B2C`, `0x80166724/72C`, `0x80167314/71C`,
  `0x80167E94/E9C`), not the earlier duplicates.
- `0x80160800`: the holder's virtual `+0x18` also receives the pending `+0x18`
  object in `r4` (`0x80160864/870/878/880`), so `call2`.
- `0x80237D10`, `0x80237ED0`: in the `p1 < 0` arm the small numerator is the
  old `p1` (`0x80237D58/788`, `0x80237F18/F48`), not `p2`; using `p2` forced
  the ratio to 1.

### Lane AD: ui/lyt.rs, second pass (28 bodies, 4 fixed)

- `0x80189E70` rebuilt from the 644-byte body: four GX vertices
  (`position, colour, u16 u, u16 v`), `u/v` from the glyph extents
  `+0x0C`/`+0x0E` and bases `+0x10`/`+0x12`, and x/y advanced by the glyph
  bytes `+0x05`/`+0x07` scaled by `writer+0x24`/`+0x28`. **Review correction:**
  the `rlwinm ...,15,0,16` is a top-17-bit mask after `<<15`, which for a
  16-bit input is exactly `value << 15`; the `& 0x1FFFF` first written zeroed
  the UVs.
- `0x8018DA40` and `0x80190420`: the tag context is five words
  `{writer,cursor,start_x,start_y,wrap == 0}` (`0x801904C8..F4` etc.), the
  width max is `f32` (`fsubs`/`fcmpo`), and the glyph advance is signed
  int-to-single then `fmuls` before `fadds`.
- `0x80183550`: the stored byte is `(r5 == 0)` via `cntlzw`/`rlwinm`, not 0.

### Lane AG: menus, third pass (69 bodies, 2 fixed)

- `0x80017BB0`: `0x80017BE4 add r4,r5,index*4` then `lwz r4,4(r4)` - the record
  is `table + index*4 + 4`, not `*(table + index*4) + 4`.
- `0x80637910`: the tag test `nor`/`srawi` at `0x80637960..70` maps tag 2 to
  record 7 and tags >= 3 to record 8; the body had them swapped.

### Lane AF: game/stage.rs, third pass (24 bodies, 4 fixed)

- `0x80090CF0`: `0x80090DC4 rlwinm r0,r0,28,31,31` is `(x >> 4) & 1`, so the
  `0.5f` scale gate reads bit 4, not bit 28.
- `0x800BEA00`: the height is the entry `f1` (`0x800BEA20 fmr f31,f1`,
  `0x800BEAB4`), not the `0x8042B...` zero constant.
- `0x800B38D0`: `0x800B3934 fmuls`, then `neg` the full `fctiwz` word and only
  then `extsh` (`0x800B394C/3950`), so `0x8000` becomes `-32768`.
- `0x800B7290`: the angle clamp is two-sided against the signed `+0x234` limit
  (`0x800B7354 cmp`, `0x800B7368`), applied with the angle's own sign
  (`0x800B7334..384`).

### Lane AI: hud/framework/game_data, second pass (35 bodies, 3 fixed)

- `0x800C8BB0`: the alternate path template starts at `0x802F1018`
  (`0x800C8BE4/EC/F8`); the length word at `0x802F1014` was being copied.
- `0x80107FC0`: the canvas is double-indirect - `lwz r7,r13-0x5200`, then
  `0x80108008 lwz r8,0(r7)`, then `lhz 4/6(r8)`.
- `0x80108420`: modes 1-4 are tail branches that leave `r3 = this` (only mode 0
  sets `li r3,0` at `0x8010842C`), so they are `call1`, not `call0`.

### Lane AJ: game/, second pass (36 bodies, 5 fixed + 1 reverted)

- `0x80C56390`: the height ratio is `fmuls` then `fdivs` in `f32`, not `f64`.
- `0x80127600`: the flag-`0xD` arm reads the `0x43` pose vector
  (`0x801276E4 lfs 0x350(r5)`), not `0x79`.
- `0x801107D0`: the `+0x822` guard is inverted and the position is built from
  `this+0xAC/B0/B4` (`0x8011083C..58`), not from the player.
- `0x8011BC30` / `0x8011BB30`: the payload is `2.0 + 0.5*height` /
  `2.0 + 0.5*slope` (`0x8011BCD0..CF8`), and `0x8011BBB4 oris r0,r4,0x4`
  sets `0x00040000`, not `4`.
- **Reverted on review:** `0x80C509B0`. `0x80C50A6C cror 2,1,2` sets
  **CR0.EQ** = (limit >= length); `0x80C50A74 rlwinm ...,3,31,31` extracts it,
  and `rc` + `beq` skips the store when that bit is 0, so the store runs when
  `length <= limit` (the original body). The lane's `!(length <= limit)` was
  wrong.

### Lane AK: world_map misc, third pass (31 bodies, 2 fixed)

- `0x807A0D80`: the effect id is the `lha` halfword at `0x8081BE6C`
  (`0x2C(r8)`), i.e. 25, not the word `0x00190000`.
- `0x8075F270`: the mode 0/8 arm subtracts `0x807CED0C` = 1.0
  (`0x8075F42C lfs 0x24(r31)`), not the separate 100.0 constant.

### Lane AL: ui/menu.rs, final (5 bodies, 1 fixed)

- `0x80173920`: the `0x801742E0` record base is `[this+0x20]`
  (`0x80173950 lwz r3,0x20(r3)`), the twin of the earlier `0x80173880` fix.

### Lane AN: resource/bres.rs, second pass (40 bodies, 6 fixed)

- `0x8023C610`, `0x8023C6F0`, `0x8023CB00`, `0x8023CB30`, `0x8023D5B0`,
  `0x8023DDD0`: every non-sync GX emit arm writes the FIFO byte `0x40`, then
  the block address, then the selected size (`0x8023C678/680/684`,
  `0x8023C744/748/74C`, `0x8023CB1C/24/28`, `0x8023CB4C/54/58`,
  `0x8023D5D4/D8/DC`, `0x8023DE2C..98`). The bodies wrote only the size.
  FIFO writes are not compared by the lockstep checker; these need a visual or
  trace check on a build host.

### Lane AP: menus, fourth pass (34 bodies, 1 fixed)

- `0x8063CD50`: `0x8063CDB8 lwz 0x244`, `0x8063CDBC add`, `0x8063CDC0
  lwz 0x6EC` - the pane record is loaded from that table slot and then
  dereferenced again before writing `+0xBB`.

### Lane AH: render, third pass (13 bodies + 2 helpers)

- `0x8028E5E0`, `0x8028E6F0`, `0x8028E7E0`, `0x80296CE0`, `0x80298720`,
  `0x8029CFC0`, `0x802A64B0` and the `normalize3`/`normalize_axis` helpers:
  the ordered compares let **unordered (NaN)** take the arm the listing takes -
  `bc 4,0`/`bc 4,1` branch when the ordered test is false.
- `0x80292B60`: the factory is one dereference deeper
  (`0x80292B88..AC`, four loads after `manager`), and the virtual call's
  receiver comes from that object.
- `0x80294B30`: array 0 stores its first pointer at `vectors+4` and reads the
  first delta at `vectors+4*count+4` (`0x80294BF8`), so the cursor/delta are not
  pre-incremented.
- `0x80298B80`, `0x80298ED0`: `2*pi*frac` is associated as `2*(pi*frac)`
  (`0x80298CE0/CE4`).
- `0x80296820`: the spin matrix uses `0x80*r1` and `2*(pi*r2)` in that order.
- `0x802AC0E0`: the missing `stb (param_3==0)` is the `cntlzw`/`rlwinm` idiom
  at `0x802AC11C`.

### Lane AM: resource/archive.rs, third pass (10 bodies)

- `0x802B6860`, `0x802B9360`, `0x802B9840`, `0x802B9B80`: the heap free/init
  forwards its block/offset/alignment in `r4`/`r5`/`r6`
  (`0x802B6874/888`, `0x802B93B0`, `0x802B9890`, `0x802B9BD8`).
- `0x802BC670`: the allocation at `0x802BC6A4` forwards `r5` as the heap.
- `0x802BAC30`: the second virtual call uses `parent` in `r3` (`0x802BAC5C`),
  not the child at `*(parent+4)`.
- `0x802BB030`: the rectangle fields are `stfs` (`0x802BB07C..88`), not
  fixed-point integers.
- `0x802BD4A0`, `0x802B1C90`: the base constructors keep `r3` (and `r4`), so
  they are `call1`/`call2` with `this`.
- `0x802BBFD0`: the selection ladder/groups and zero tests were re-derived from
  `0x802BC064..FC`.

### Review catches (AR/AS), 2026-12-03

- `fn_801938C0`: `rlwinm r0,r0,0,15,13` clears **value bit 17**, not bit 14 -
  mask `0xFFFDFFFF` (lane E's `0xFFFFBFFF` was wrong). AR.
- `fn_80189E70`: the UV shift `rlwinm ...,15,0,16` is a top-17-bit mask after
  `<<15`; the mask belongs before the shift, which for a 16-bit load is just
  `value << 15`. The `& 0x1FFFF` after the shift zeroed the UVs. (AD/coordinator)
- `fn_80780E20`: `0x80780E90 bc 12,2` jumps to `0x80780EA0` on `level == 0`,
  which loads `0x94(r29)` = `0x807CF69C` = **1.0**; `level != 0` loads
  `0x1C8(r29)` = `0x807CF7D0` = 0.95. Lane A had them swapped; AS restored
  1.0/0.95.
- `fn_80798F10`: `r31` (the return index) is rewritten to 4/2 in the `0x0E`
  remap (`0x80798FEC`/`0x80799000`), so the Rust index must be updated there
  before the `mr r3,r31` return. AS.
- `fn_80C509B0`: `0x80C50A6C cror 2,1,2` sets CR0.EQ = (limit >= length);
  the extracted bit plus `rc`/`beq` skip the store when that is 0, so the
  store runs on `length <= limit` (original). AJ's inversion was reverted.

- **Review correction (BJ):** `fn_80073290`'s four box tests are **inclusive**.
  `0x800733D4 fcmpo` + `0x800733D8 cror 2,0,2` + `0x800733DC bc 4,2` skips only
  when `point.z > entry+0x64`; the sibling tests at `0x800733E4/E8`, `0x800733FC`,
  `0x8007341C` are the same shape. AV's strict `<` was reverted to `<=`.
  Stage/boot lane AV's other seven findings were verified correct by BJ.

### Lane BH: resource/archive.rs display side (17 bodies, 2 fixed)

- `0x802BAC30`: the step callback is `*(receiver+0x1C)` directly
  (`0x802BAC50/54` with `receiver = *(parent+4)`), not
  `*(*(receiver)+0x1C)`; the extra vtable dereference was removed.
- `0x802BC9E0`: `first_mix` uses `third[2]` (`0x802BCB9C`) and `second_mix`
  uses `second[0]`/`second[1]` (`0x802BCBC8..E4`); the old terms were
  zero-valued, so the expression is now literal.

### Review lane BC: render/archive/bres (39 bodies reviewed, 2 wrong)

- `0x80296820`: the spin matrix builds `f2 = 2*(pi*r1)` first
  (`0x80296B98/B98/BA4`) and then `f1 = 0x80*r2` (`0x80296B9C/B0`); lane AH
  had the two seeds exchanged. Corrected.
- `0x802BBFD0`: every `third_is_zero` arm was inverted. `r29` is the byte
  zero-test result, so `beq` selects the **not-zero** load; the corrected map
  is inner/wide `third?1:6`, inner/!wide `third?4:9`, outer/wide `third?0:5`,
  outer/second `third?3:8`, else `third?2:7` (`0x802BC084..FC`).
- `0x802BBF40`: `addi r0,r3,-1; cmpli 1; bc 12,1` sends modes **1 and 2** to
  `r2-0x3F28` (FAST) and every other mode to `-0x3F24` (SLOW)
  (`0x802BBF4C..58`). Lane BH's flag that this "contradicts the listing" was a
  branch misread; the committed `wrapping_sub(1) < 2 { FAST }` is correct.

### Lane BI: world_map final pass (45 bodies, 0 fixed)

All remaining medium/low world_map bodies were decoded; no listing-proven
difference. Highest-value clean checks: `fn_8062c690`/`fn_8062c8e0` record copy
and snapshot, `fn_8062b5c0` pane guard, `fn_80630820` special-case ladder,
`fn_80760b90` 932-byte loader, `fn_80010b50` jump table `0x802FE9F8`,
`fn_807bac40` file-name walk. This exhausts `src/world_map/` (the player files
were already exhausted by A/X/AE).

### Lane BM: game final pass (29 bodies, 0 fixed)

All remaining address-bearing medium/low bodies in `src/game/{worldmap,bases,
bosses,enemies}.rs` decoded; every one matches its listing. This exhausts the
surface (the only open item is lane J's `fn_80141580` tail-return question, and
10 host-side wrappers have no original address). Notable clean checks:
`0x80128190` event gate, `0x8078B1D0` spawn gate, `0x8078B460` GPR0/FPR0
distinction, `0x80108F70` GX block, `0x806687A0` `rlwinm 24,29,31`, and the
`0x807A6xxx` float groupings.
