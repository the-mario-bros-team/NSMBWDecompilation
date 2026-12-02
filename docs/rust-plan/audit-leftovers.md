# Static-audit leftovers (2026-12-01)

What the 2026-12-01 static audit (see `CONTEXT.md`, Handoff log) found but did not fix, for whoever
picks it up next. Addresses are analysis addresses (REL bodies: the `fn_<addr>` name). Nothing here is
claimed. Every item was seen in the listing (`node tools/disasm-ppc.js <elf> 0x<addr>`) unless it says
otherwise.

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

## Not held, not fixed

- `src/ui/lyt.rs` `fn_8018d540`, `fn_8018da40`, `fn_8018ff00`, `fn_80190420`, `fn_80180780`: call
  `0x802DCBFC` (next char) without r12 and pass the cursor's value where the original passes the address
  of the cursor on the stack (r1+0x28/0x40). Each needs the descriptor at its stack slot and
  `fn_802dcbfc_target`.
- Boss files, actor vtable read at +0 instead of +0x60: lemmy_ball.rs `0x806C4460`, `0x806C4560`,
  `0x806C4660`, `0x806C4760`, `0x806C49E0`, `0x806C3990`, `0x806C3DA0`, `0x806C3F00`, `0x806C40D0`;
  lemmy_foothold_main `0x806C6680`; larry_fire `0x806C2530`; obj_roy `0x80718CF0`.
  lemmy_tower `0x80C37DF0`: the slot 0x288 call is missing.
- runtime/dvd.rs `0x801D5540`/`0x801D5550` (allocator/free wrappers): pass r4 through and return r3
  (signature change; not hooked). `0x801C74C0`: the GX function pointer at +0x518 gets no r3/r4.
- audio/seq.rs `0x8027D960`: compares against its r6 parameter; the original compares against
  `r13-0x4A60` and never reads r6.
- runtime/cpp.rs `0x802DF248`: `>> (32 - shift)` breaks when the source is aligned (unreachable in
  practice). `0x802DFCB4`: an unsupported printf conversion divides by the caller's r29:r28 (unreachable).
- audio/ax.rs `0x801ACC00`, `0x801ACDB0`, `0x801ACF20`, `0x801ACF50`, `0x801AD3B0`: assembly context
  switches; they can't be lockstepped.
- `0x801ACD30`, `0x80234720`: save or fill the FPU context (stores leftover float registers).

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

- Held files:
  - `0x80047c40` player/player_base.rs: e33-03-22-a0-e2
  - `0x800651c0` actors/base/actor.rs: e07-04-38-a0-e6,e31-05-01-a1-e0
  - `0x8006ca80` actors/base/base_actor.rs: e27-06-04-a0-e1,pu-penguin-4-1
  - `0x8006cba0` actors/base/base_actor.rs: e03-03-03-a2-e0,e12-07-24-a0-e1,e14-04-24-a2-e4,e17-02-03-a2-e0,e18-06
  - `0x800a16a0` actors/base/enemy_base.rs: e15-03-24-a0-e5,pu-star-1-1
  - `0x800d0e90` (dAcPy_c, worldmap.rs): pause-1-1
  - `0x80128b00` (dAcPy_c, worldmap.rs): e02-06-38-a0-e1,e03-03-03-a2-e0,e05-06-22-a1-e1,e07-04-38-a0-e6,e08-05
  - `0x80130f40` player/player.rs: pu-penguin-4-1
- Not held:
  - `0x8004aac0` game/player.rs: e05-06-22-a1-e1,e08-05-24-a1-e0,e13-08-22-a1-e1,e19-03-22-a1-e1,e20-07
  - `0x80064030` objects/pipes/zoom_pipe_base.rs: e07-04-38-a0-e6
  - `0x800709c0` stage/bc.rs: e15-03-24-a0-e5
  - `0x800925f0` stage/eff_actor_mng.rs: e40-09-08-a0-e1
  - `0x800bae50` bosses/iggy_wan_kusari_piece.rs: e08-05-24-a1-e0
  - `0x800e4680` engine/dsys.rs: boot-to-map
  - `0x800e7de0` engine/dsys.rs: e38-08-38-a0-e2
  - `0x80196190` audio/ax.rs: pu-fire-1-1,pu-ice-1-1,pu-ice-3-1,pu-mini-1-1,pu-penguin-1-1,pu-pengui
  - `0x80663180` bosses/boss_koopa_jr_demo.rs: e38-08-38-a0-e2
  - `0x8066e0c0` bosses/castle_kokoopa_demo1st.rs: e08-05-24-a1-e0
  - `0x8066e2a0` bosses/castle_kokoopa_demo1st.rs: e08-05-24-a1-e0,e23-02-24-a1-e1,e24-07-24-a1-e1,e25-06-24-a1-e1,e37-03
  - `0x8066e2d0` bosses/castle_kokoopa_demo1st.rs: e08-05-24-a1-e0,e23-02-24-a1-e1,e24-07-24-a1-e1,e25-06-24-a1-e1,e37-03
  - `0x80676f30` objects/pipes/dokan_cannon.rs: e26-08-38-a0-e3
  - `0x806b9930` bosses/kokoopa_search_fire.rs: e20-07-22-a1-e1
  - `0x806c2530` bosses/larry_fire.rs: e05-06-22-a1-e1,e22-05-22-a1-e1
  - `0x806c3da0` bosses/lemmy_ball.rs: e19-03-22-a1-e1,e37-03-24-a1-e1
  - `0x806c3f00` bosses/lemmy_ball.rs: e19-03-22-a1-e1
  - `0x806c40d0` bosses/lemmy_ball.rs: e19-03-22-a1-e1
  - `0x806c4460` bosses/lemmy_ball.rs: e19-03-22-a1-e1
  - `0x806c4560` bosses/lemmy_ball.rs: e19-03-22-a1-e1
  - `0x806c4660` bosses/lemmy_ball.rs: e19-03-22-a1-e1
  - `0x806c4760` bosses/lemmy_ball.rs: e19-03-22-a1-e1
  - `0x806c6680` bosses/lemmy_foothold_main.rs: e37-03-24-a1-e1
  - `0x806fe020` objects/mini_game_wire_mesh_mgr_obj.rs: e36-01-27-a1-e0
  - `0x807103d0` bosses/obj_kameck.rs: e13-08-22-a1-e1
  - `0x807479e0` enemies/waki_fire.rs: e09-02-03-a3-e3
  - `0x80747c30` enemies/waki_fire.rs: e09-02-03-a3-e3
  - `0x8074e460` enemies/waki_togetekkyu.rs: e30-08-02-a0-e6
  - `0x80a04a90` enemies/buku.rs: e06-04-04-a1-e7
  - `0x80aaeb30` enemies/banzai_bill.rs: e40-09-08-a0-e1
  - `0x80ab1df0` enemies/kopone.rs: e14-04-24-a2-e4
  - `0x80ab2050` enemies/kopone.rs: e14-04-24-a2-e4
  - `0x80abeeb0` enemies/monty_mole_manhole.rs: e02-06-38-a0-e1
  - `0x80af3950` enemies/remocon_cannon.rs: e11-01-26-a1-e0
  - `0x80b10110` enemies/spike_top.rs: e17-02-03-a2-e0
  - `0x80b110f0` enemies/spike_top.rs: e17-02-03-a2-e0
  - `0x80c146b0` bosses/roy_castle.rs: boot-to-map
  - `0x80c38230` bosses/lemmy_tower.rs: e19-03-22-a1-e1,e37-03-24-a1-e1
  - `0x80c390b0` bosses/lemmy_tower.rs: e19-03-22-a1-e1

## Tools

- `tools/disasm-ppc.js` still prints mfspr/mtspr SPR numbers with the halves swapped (mflr shows as
  `mfspr r0,256`) and prints `or.` without the dot.
- The lockstep checker does not compare writes to the GX FIFO (0xCC008000); review FIFO-writing bodies
  against their listing.
