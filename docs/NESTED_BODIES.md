# Rust bodies that call each other (direct mode)

Hand-off of 2026-12-24. Goal, in the owner's words: only the Rust code runs, and speed comes from adding or
improving Rust code, never from better emulation (so not from `ppc-recomp`'s translated code).

## Where the time goes

World 1-1, 4,000 fields, `NSMBW_RUST_BODIES=direct`, interpreter, counted from field 700 (`tools/add-prof.py`):

- 3,819 M instructions were interpreted. **84% of them belong to functions that already have a Rust body**, 16% to
  functions with none.
- 89% were interpreted inside calls made by Rust bodies: a body called by a body runs the original. 80.7 M calls
  were skipped for that, 10.2 M because the FPU was off, and 1.9 M bodies ran.
- So the lever is nesting (`NSMBW_RUST_BODIES_NEST=1`), which has never got through a boot. No single function is a
  hotspot: the largest is 3.2% (`0x801A5C10`).
- Largest without a body: `0x802B3B00` SetupGX, `0x8022BE60` GetCharWidths, `0x802ABA60` Pane::CalculateMtx,
  `0x802DCEC4` __div2i.
- Speed today without translated code, on 4 slow-priority threads: 60 FPS in menus, about 40 to 55 in 1-1, and
  stalls of 0.3 to 0.6 s at screen changes.

## What was wrong with nesting

1. **Fixed:** a body's scratch buffer for a guest call was always at `0x80001800`, so an inner body overwrote its
   caller's. In direct mode it is now on the game's stack (`call_frame_with_scratch`).
2. **Fixed (DOL complete; REL audited on `origin/nest-rel-returns`):** 125 bodies returned nothing where the original
   returns a value (lockstep never compared `r3` for `Kind::Void`).
   - **All 87 DOL entries resolved (2026-12-26):** 61 missing-return Rust bodies and adapters (`Kind::Word` /
     `Kind::Float`, 26 in wave 1 + 35 in wave 2, plus `0x801E1E20` already `Kind::Word`) were fixed; 20 were verified
     void false positives (loop pointer/counter increments, timebase spin loops, `__OSFPRInit`, or 0-arg indirect
     callbacks); 5 were already in `EXCLUDED`/`DIRECT_ORIGINAL` (`0x800041C0`, `0x800C9F90`, `0x801A9C90`,
     `0x801ACC00`, `0x801B5FA0`). `0x801AD610` (`OSSetErrorHandler`, self-forwarding shim) was added to
     `DIRECT_ORIGINAL`, and `WRONG_RETURN` in `crates/native-hooks/src/lib.rs` is now empty (`&[]`).
     `find-returns.py` confirms **0 unfixed DOL wrong-return bodies remain**.
   - **All 38 REL entries resolved (2026-12-26, Codex on `desktop`, gated & merged on `tri-beast`):** merged from
     `origin/nest-rel-returns` (`4c77f047`, 19 real `Kind::Word` fixes + 19 documented false positives).
     `find-returns.py` now reports **0 unfixed wrong-return bodies across both DOL and REL**; targeted `-Set` USA
     rev 1 gate **PASS** (98/98 hashes, `13,216,297,630` instructions, 255 validated, 0 failed); 9,701-frame
     zero-skip nested 1-1 passes identically.
3. **Avoided:** `OSInit` hangs with its bodies nested. Nesting now starts when the first module is linked.
4. **Fixed (2026-12-26):** the 4 direct-mode nesting crash bugs were diagnosed and fixed (`0x80175510`,
   `0x8017DFE0`, `0x800931F0`, `0x80295400`).

## Current nested direct-mode results (2026-12-26)

World 1-1 headless (`--interpreter --unpaced --no-audio`, `--profile quick` without LTO, `NSMBW_RUST_BODIES=direct`,
`NSMBW_RUST_BODIES_NEST=1`, **zero `NSMBW_NEST_SKIP`**, `WRONG_RETURN = &[]`, BelowNormal priority, zero `ppc-recomp`):

- **4,001 frames:** exit 0 in **21.56 s** (~185 FPS avg), **26,785,860** nested Rust bodies run, **854.1 M**
  interpreted instructions (down from 3,819 M), 14.21 M calls skipped with FPU off, 124.6 K on another thread,
  8 sleepers, 19 fields > 16.7 ms.
- **9,701 frames (full 1-1 replay):** exit 0 in **48.98 s** (~198 FPS avg), **69,465,374** nested Rust bodies run,
  **1,777.2 M** interpreted instructions (down from 13,216.3 M baseline, **86.6% reduction**), 34.51 M calls skipped
  with FPU off, 245.9 K on another thread, 8 sleepers (`0x80163280`, `0x80194C50`, `0x801B2F40`, `0x801B5D80`,
  `0x801DFA50`, `0x802ADDA0`, `0x802BCDE0`, `0x802D6560`), only **18/9,701** fields > 16.7 ms (99.81% under budget).

USA rev 1 lockstep gate (`scripts/rust-gate.ps1`, 9,700 frames):

- **Targeted `-Set` on all 24 1-1 called fixed DOL bodies + crash fixes:** **PASS** — 98/98 RAM hashes exact,
  `13,216,297,630` instructions exact, **1,914 validated, 0 failed**, 32 inconclusive.
- **Full 36,162-body run:** 98/98 RAM hashes exact, `13,216,297,630` instructions exact, **617,140 validated**,
  **0 regressions** (only the pre-existing `0x801EEC10` checker artifact).

## E1 integer leaves with FP and interrupts off

In nested direct mode, add `NSMBW_RUST_BODIES_FP_LEAVES=1` to try the E1 integer bodies.
The default is off. With EE set, the normal FPU-unavailable exception still restores this thread's
registers. With EE clear, the integer table in `crates/hle-os/src/fp_off.rs`, checked interrupt
operations and integer memcpy paths can bypass the FP check. REL entries are section 1 offsets by module,
resolved at registration. Thread, startup,
special-hook and disabled-body checks still apply. Never force MSR_FP here.

Run `python tools/check-fpu-leaves.py main.elf ram.bin MAP.txt prof.txt` with E1 inputs and all four
modules linked in the dump. Use the matching live map from `analyze-prof.py`. Add `--write` to
regenerate the table after hook changes, review the diff and rerun without it. The checker compares
DOL bytes with the ELF, uses relocated REL instructions from RAM, and screens generated adapters and
Rust source for integer operations, memory accessors and known helpers. This source check depends on
the generator's syntax. Review any new helper patterns before accepting them.

For the hooks at `1911e1ca` the table covers 7,853 leaves and 36 one-level callers (3,161 DOL
and 4,728 REL). The two eligible hand adapters use an integer register pair or a ninth stack argument.
Direct tail branches must target verified leaves. The public `memset` wrapper saves LR and calls
`__fill_mem`. Both qualify. The long paths of `memcpy` use floating-point loads and stores.
`__AXSyncPBs` calls cache maintenance and other unverified routines.

OSDisableInterrupts, OSEnableInterrupts and OSRestoreInterrupts remain outside the generated
table. With both FP and EE clear, direct mode checks the live instruction sequence and uses
the Rust interrupt-mask operation instead of calling guest MSR helpers. It preserves CR0, the
volatile registers, the return address and the 5, 7 or 8 elapsed cycles. If a scheduler poll
could fall anywhere in the function, including its return, the original runs. Otherwise a
pending external interrupt or decrementer remains pending until the normal branch poll.

For the hooks at `970ed8b6`, the checker also admits 62 DOL callers including `__iosAlloc`,
`iosFree`, both scheduler operations and `WUDGetStatus` (7,951 entries total). Each executes
one Disable and one Restore. No branch can bypass or repeat either call, and r3 carries the
original EE value unchanged between them. The Rust check follows the saved mask through the
reviewed SDK calls or OS wrappers. These callers cannot qualify further callers. They account
for 592,284 skips in the earlier non-nested profile.

`memcpy` stays out of the table. The direct E1 helper checks the live integer instructions and
accepts equal pointers, lengths below 128, or pointers with different low three bits. All other
copies reach floating loads. Nonempty transfers require disjoint RAM ranges and an untracked
destination outside the routine. The helper computes volatile registers, CR, CTR and cycles
before committing, and declines if a slice would expire through the final return. The separate
`NSMBW_RUST_MEMCPY` experiment owns its special hook when enabled.

The earlier **non-nested** profile counted 2,608,719 of 10,218,872 skips at 57 eligible DOL addresses
(previous eight alone, 1,510,722). It recorded no REL skips. Caller and callee counts can overlap.
Measure again with nesting. Run the same seeded 1-1 replay twice with the flag unset and set, compare
`F` counts, interpreted instructions and sleepers, and time uninstrumented runs separately.
Lockstep does not exercise this dispatch path.

### Eight sleepers in the nested 1-1 run

`run_in_place` marks the active body when a guest call switches thread and returns in a later field.
These are static E1 caller sites, not a recording of the switch. None are eligible leaves.

| Body | Incoming site and possible continuation |
|---|---|
| `80163280` m2d draw | d2d draw tail branch at `800067A0`, then virtual draw at `801632C0`. |
| `80194C50` SndAudioMgr calc | Thunk at `80197244`, then SimpleAudioMgr at `80194C68`. |
| `801B2F40` OSUnlockMutex | 276 DOL call sites including `800CEE64`. Wakes waiters at `801B2FE0`. |
| `801B5D80` OSWakeupThread | Called from unlock, send (`801B2488`) and receive (`801B256C`). Calls SelectThread at `801B5E54`, which can load another context at `801B50AC`. |
| `801DFA50` WPADInit | KPADInitEx at `801EDB48`, then WUDInit at `801DFA84`. |
| `802ADDA0` Picture DrawSelf | Pane Draw at `802ABD98` via slot +0x18 (`8034F8D0`), then DrawQuad at `802ADE58`. |
| `802BCDE0` CoreController beginFrame | Manager at `802BD934` via slot +0x30 (`8034FFD0`, `80350060`), then KPADReadEx at `802BCE0C`. |
| `802D6560` SimpleAudioMgr calc | `80194C68` or thunk at `802D4BC4`, then ArcPlayer calc at `802D6594`. |

## How to go on

1. `python tools/add-prof.py <copy of the source>`, build the copy (`--profile quick`), run 1-1 in direct mode with
   `NSMBW_PROF=prof.txt`; `tools/analyze-prof.py prof.txt <symbol map>` prints the table above.
2. Finish the search: put the addresses below and the two above in `nest-bad.txt`, one a line, then
   `python tools/nest-hunt.py <nsmbw-port.exe> <port.toml> prof.txt 300 700 1000 1300`. It halves the range until it
   has the first function that breaks the game, adds it and goes on. By hand: `NSMBW_NEST_RANGE=lo-hi`,
   `NSMBW_NEST_SKIP=a,b` (hex). A search tests "does it crash or hang", not "is it right".
3. Read each one found: a shared cause fixes many at once (1 and 2 above were found that way).
4. When 1-1 plays to its end nested, profile again, then: bodies whose original has no float instruction could run
   with the FPU off; write bodies for what is left; turn nesting on by default in direct mode.
5. `tools/find-returns.py` finds wrong returns without running the game. Run it after adding bodies. It can't see
   results used only through virtual calls.

`scripts/play-package/pack.sh <folder>` makes the package that builds itself on its first start. It holds source only.

## The 125 bodies with a missing return value

"A": the original writes the register last and returns. "B": a caller reads it (the address is that call). Calls are
from the 1-1 run above.

| Address | Calls | How found | Name |
|---|---:|---|---|
| `0x8023CEC0` | 11590 | A r3 | CopyTo__Q34nw4r3g3d9ResTexSrtCFPv |
| `0x8025FAD0` | 5780 | A r3 | Import__Q34nw4r3g3d12LightSettingFRCQ34nw4r3g3d12LightSetting |
| `0x80229990` | 1224 | A r3 | CalcRect__Q34nw4r2ut19TagProcessorBase<w>FPQ34nw4r2ut4RectUsPQ34nw4r2ut15PrintContext<w> |
| `0x80118450` | 1018 | A r3 | CalcScrollBG__9daFarBG_cFv |
| `0x80248E00` | 129 | A r3 | Bind__Q34nw4r3g3d12AnmObjChrResFQ34nw4r3g3d6ResMdl |
| `0x80283BD0` | 126 | A r3 | ReadWaveInfo__Q44nw4r3snd6detail14WaveFileReaderCFPQ44nw4r3snd6detail8WaveInfoPCv |
| `0x800CB490` | 40 | A r3 |  |
| `0x80244190` | 16 | A r3 | Bind__Q34nw4r3g3d15AnmObjMatClrResFQ34nw4r3g3d6ResMdl |
| `0x800E69C0` | 15 | A r3 | MsgIDSet__14TagProcessor_cFP8MsgRes_cUlUl |
| `0x802724E0` | 10 | B r3 at 8027969c | Setup__Q44nw4r3snd6detail8SeqSoundFPQ44nw4r3snd6detail17SeqTrackAllocatorUlPQ44nw4r3snd6de |
| `0x800E6E80` | 7 | B r3 at 800e7358 | getMenuButton__14TagProcessor_cFP8MsgRes_cPv |
| `0x80287930` | 6 | A r3 | CreateEmitter__Q34nw4r2ef7EmitterFPQ34nw4r2ef15EmitterResourcePQ34nw4r2ef21EmitterInheritS |
| `0x8027F650` | 4 | B r3 at 802798bc | Setup__Q44nw4r3snd6detail9StrmSoundFPQ44nw4r3snd6detail14StrmBufferPooliUs |
| `0x800E6BB0` | 4 | B r3 at 800e72f4 | getOkCancellDisp__14TagProcessor_cFP8MsgRes_cPv |
| `0x800E7040` | 4 | B r3 at 800e737c | getEasyPairing__14TagProcessor_cFP8MsgRes_cPv |
| `0x800E6A90` | 2 | B r3 at 800e72d4 | getWorldNum__14TagProcessor_cFPv |
| `0x800E6B50` | 2 | B r3 at 800e72e0 | getCourseNum__14TagProcessor_cFv |
| `0x800816A0` | 1 | A r3 | expandUnit__11dBgGlobal_cFv |
| `0x80087510` | 1 | A r3 | create__11dBgTexMng_cFPQ23EGG4Heap |
| `0x800892F0` | 1 | A r3 | create__13dCaptureMng_cFv |
| `0x802D8E70` | 1 | A r3 | createMemoryManager__Q23EGG13EffectManagerFPQ23EGG9EffectArg |
| `0x8008ECC0` | 1 | A r3 | CurtainInfoAllClear__13dCurtainMng_cFv |
| `0x800B0EB0` | 1 | A r3 | clearAllFlagData__11dFlagCtrl_cFv |
| `0x800EB4C0` | 1 | A r3 | WaterEntryInital__16dWaterEntryMng_cFv |
| `0x80197BF0` | 0 | A r3 | startSound__11SndObjctEmyFUlRCQ34nw4r4math4VEC2Ul |
| `0x80198660` | 0 | A r3 | holdSound__14SndObjctCmnEmyFUliRCQ34nw4r4math4VEC2Ul |
| `0x80199390` | 0 | A r3 | holdSound__14SndObjctCmnMapFUliRCQ34nw4r4math4VEC2Ul |
| `0x8019A310` | 0 | A r3 | holdSound__11SndObjctPlyFUlsUl |
| `0x8019A490` | 0 | A r3 | startSound__11SndObjctPlyFUlRCQ34nw4r4math4VEC2Ul |
| `0x8019F490` | 0 | A r3 | __AI_SRC_INIT |
| `0x801A8E10` | 0 | A r3 | __CalcLFO |
| `0x801A9990` | 0 | A r3 | __CalcLFO |
| `0x801A9C90` | 0 | A r3 | PPCMfwpar |
| `0x801ACC00` | 0 | A r3 | __OSSaveFPUContext |
| `0x800041C0` | 0 | A r3 | __init_registers |
| `0x800E0540` | 0 | A r3 | startNandSave__10dSaveMng_cFv |
| `0x800E2DE0` | 0 | A r3 |  |
| `0x800F35E0` | 0 | A r3 | RouteInfoInit__10dCsvData_cFv |
| `0x80058B20` | 0 | A r3 | startSound__14NMSndObject<4>FUlRCQ34nw4r4math4VEC2Ul |
| `0x80058EE0` | 0 | A r3 | holdSound__14NMSndObject<4>FUlRCQ34nw4r4math4VEC2Ul |
| `0x8008BBD0` | 0 | A r3 | drawShadowMdl__FPQ34nw4r3g3d6ScnObjPv |
| `0x8008F460` | 0 | A r3 | cCc_Init__4dDylFiPCQ24dDyl13DynamicName_tiPQ23EGG4Heap |
| `0x800A0550` | 0 | A r3 | hitCallback_YoshiFire__5dEn_cFP5dCc_cP5dCc_c |
| `0x80103150` | 0 | A r3 | initialize__18dWmEffectManager_cFv |
| `0x8016CD40` | 0 | A r3 | vfa8__Q23mEf8effect_cFv |
| `0x8020D0A4` | 0 | A r3 | btsnd_hcic_link_key_req_reply |
| `0x802DF0E4` | 0 | A r3 | __copy_longs_aligned |
| `0x802DF1A0` | 0 | A r3 | __copy_longs_rev_aligned |
| `0x802DF248` | 0 | A r3 | __copy_longs_unaligned |
| `0x801C4B70` | 0 | A r3 | __GXAbort |
| `0x801A9D40` | 0 | A f1 | __OSFPRInit |
| `0x801E1E20` | 0 | A r3 | WPADControlSpeaker |
| `0x801EEF00` | 0 | A r3 | IUSB_CloseDeviceAsync |
| `0x801F1F70` | 0 | A r3 | __wudInitDevInfo |
| `0x801F36F0` | 0 | A r3 | __wudStartSyncDevice |
| `0x801AD610` | 0 | A r3 | OSSetErrorHandler |
| `0x801B06A0` | 0 | A r3 | ParseStringW |
| `0x801B5FA0` | 0 | A r3 | OSGetTick |
| `0x801BB250` | 0 | A r3 | SITransfer |
| `0x801BB680` | 0 | A r3 | SIGetType |
| `0x801BE480` | 0 | A r3 | WaitMicroTime |
| `0x801BE860` | 0 | A r3 | __VISendI2CData |
| `0x8018CC80` | 0 | A f1 | Printf__Q36nw4hbm2ut17TextWriterBase<c>FPCce |
| `0x8018F640` | 0 | A f1 | Printf__Q36nw4hbm2ut17TextWriterBase<w>FPCwe |
| `0x8018FA40` | 0 | A f1 | Print__Q36nw4hbm2ut17TextWriterBase<w>FPCwi |
| `0x8018FBA0` | 0 | A f1 | Print__Q36nw4hbm2ut17TextWriterBase<w>FPCw |
| `0x80174560` | 0 | A r3 | AudioSoundThreadProc__24@unnamed@HBMAxSound_cpp@FPv |
| `0x807998F0` | 0 | A r3 |  |
| `0x807A0BF0` | 0 | A r3 |  |
| `0x807A9410` | 0 | A r3 |  |
| `0x807D03B0` | 0 | A r3 |  |
| `0x8083D380` | 0 | A r3 |  |
| `0x80843940` | 0 | A r3 |  |
| `0x8084B3C0` | 0 | A r3 |  |
| `0x8084D0E0` | 0 | A r3 |  |
| `0x808893A0` | 0 | A r3 |  |
| `0x808CBBB0` | 0 | A r3 |  |
| `0x809A8DA0` | 0 | A r3 |  |
| `0x809DD160` | 0 | A r3 | ? |
| `0x80A36DC0` | 0 | A r3 |  |
| `0x80A3E080` | 0 | A r3 |  |
| `0x80A4A9F0` | 0 | A r3 |  |
| `0x80A896A0` | 0 | A r3 |  |
| `0x80A97D00` | 0 | A r3 |  |
| `0x80A9D3E0` | 0 | A r3 |  |
| `0x80AB3A10` | 0 | A r3 |  |
| `0x8016D9A0` | 0 | A r3 | createEffect__Q23mEf12oneEmitter_cFUlPC6mMtx_c |
| `0x801AB1C0` | 0 | B r3 at 801df99c | OSRegisterVersion |
| `0x800E6BE0` | 0 | B r3 at 800e7300 | getTotalCollectionCoin__14TagProcessor_cFv |
| `0x800E6C30` | 0 | B r3 at 800e7310 | getCrossKeyDisp__14TagProcessor_cFP8MsgRes_c |
| `0x800E6C40` | 0 | B r3 at 800e7324 | getCourseSelectIcon__14TagProcessor_cFP8MsgRes_cPv |
| `0x800E6CE0` | 0 | B r3 at 800e7330 | getSaveFileNumber__14TagProcessor_cFv |
| `0x800E6D40` | 0 | B r3 at 800e7344 | getCourseSelectButtonFunction__14TagProcessor_cFP8MsgRes_cPv |
| `0x800E6E00` | 0 | B r3 at 800e73dc | setRuBi__14TagProcessor_cFPv |
| `0x800E6EF0` | 0 | B r3 at 800e7368 | getScissor__14TagProcessor_cFPv |
| `0x800E7060` | 0 | B r3 at 800e7388 |  |
| `0x800E70B0` | 0 | B r3 at 800e7394 | getDebugDisp__14TagProcessor_cFv |
| `0x800E7130` | 0 | B r3 at 800e73a0 | getPlayNumber__14TagProcessor_cFv |
| `0x800E7190` | 0 | B r3 at 800e73b0 | getOkCancellDisp__14TagProcessor_cFP8MsgRes_c |
| `0x800E71A0` | 0 | B r3 at 800e73c4 | getRedBlock__14TagProcessor_cFP8MsgRes_cPv |
| `0x802E9398` | 0 | B r3 at 800041a4 | InitMetroTRK_BBA |
| `0x800C9F90` | 0 | B r3 at 800041b4 | main |
| `0x80108C60` | 0 | B r3 at 801083e4 | CleanUpGX__Q26dReset8Manage_cFv |
| `0x8010A030` | 0 | B r3 at 80109c9c | StopMotor__Q24dHbm8Manage_cFv |
| `0x801DB840` | 0 | B r3 at 801f3218 | SCInit |
| `0x80819240` | 0 | B r3 at 807c81bc |  |
| `0x80838690` | 0 | B r3 at 8083890c |  |
| `0x808B47A0` | 0 | B r3 at 808b3eb8 |  |
| `0x808B51B0` | 0 | B r3 at 808b52fc |  |
| `0x808B6930` | 0 | B r3 at 808b765c |  |
| `0x808D6CA0` | 0 | B r3 at 808d6798 |  |
| `0x808EE840` | 0 | B r3 at 808ebe44 |  |
| `0x808F74E0` | 0 | B r3 at 808f65e0 |  |
| `0x808FA720` | 0 | B r3 at 808fa77c |  |
| `0x80901240` | 0 | B r3 at 8090780c |  |
| `0x80906C20` | 0 | B r3 at 808d2764 |  |
| `0x8090CB80` | 0 | B r3 at 8090a26c |  |
| `0x809CE440` | 0 | B r3 at 809ce354 |  |
| `0x80A123E0` | 0 | B r3 at 80a120d4 |  |
| `0x80A1D7F0` | 0 | B r3 at 80a1d8a8 |  |
| `0x80A5BCA0` | 0 | B r3 at 80a5bc64 |  |
| `0x80A64990` | 0 | B r3 at 80a65c38 |  |
| `0x80ABCAF0` | 0 | B r3 at 80abcbe0 |  |
| `0x80AC2CD0` | 0 | B r3 at 80ac2aa8 |  |
| `0x80010B40` | 0 | B r3 at 8092f5a8 | doDelete__20dCourseSelectGuide_cFv |

## REL return audit (2026-12-26)

The 38 REL entries above were checked against their REL ELF instructions and
Rust bodies. Nineteen have a meaningful word result in `r3`; their Rust body
and native adapter now preserve it:

`0x80819240`, `0x808893A0`, `0x808B47A0`, `0x808B51B0`, `0x808B6930`,
`0x808D6CA0`, `0x808EE840`, `0x808F74E0`, `0x80901240`, `0x80906C20`,
`0x8090CB80`, `0x809CE440`, `0x80A123E0`, `0x80A1D7F0`, `0x80A3E080`,
`0x80A5BCA0`, `0x80A64990`, `0x80ABCAF0`, `0x80AC2CD0`.

The other nineteen were false positives: `r3` held an input, scratch value,
loop cursor, or call result that the body did not expose as its result:

`0x807998F0`, `0x807A0BF0`, `0x807A9410`, `0x807D03B0`, `0x8083D380`,
`0x80838690`, `0x80843940`, `0x8084B3C0`, `0x8084D0E0`, `0x808CBBB0`,
`0x808FA720`, `0x809A8DA0`, `0x809DD160`, `0x80A36DC0`, `0x80A4A9F0`,
`0x80A896A0`, `0x80A97D00`, `0x80A9D3E0`, `0x80AB3A10`.
