# Lane M audit: `# Confidence: medium` bodies in `src/scenes/`

Status: **stopped early by the coordinator; no listing-level audit was completed and no
source file was edited.** This report records the inventory and risk triage that was done,
so the next lane can start from it rather than re-scanning.

## What was done

1. Read `work/audit/BRIEF.md`, `CONTEXT.md` (rules and bug classes), the start of
   `docs/rust-plan/audit-leftovers.md`, and `src/scenes/scene.rs` in full.
2. Enumerated every `/// # Confidence` block in `src/scenes/*.rs` (200 bodies: 148 high,
   51 medium, 1 low) and resolved each medium/low block to its function name, source
   line and analysis address. The 52 medium/low bodies are listed below.
3. Ran `cargo check --lib` **once**: 0 errors, 24 warnings (baseline), exit 0.
   Nothing was changed, so no file outside `src/scenes/` was touched.
4. `git status` shows only `M src/platform.rs`, which is another lane's in-progress
   edit and was not made here.

## Risk triage (not decoded; for the next lane)

Highest-risk medium bodies, by the brief's categories (state machines, `read_* as f32`,
width/signedness, call shapes, virtual slots):

| file:line | function | address | why risky |
|---|---|---|---|
| `scene.rs:160` | `scene_base_update` | `0x800E1BE0` | scene transition state machine; two virtual helpers documented as "receiver unknown"; `G_SCENE_CURRENT == 0x2EE` gate, `proc_control` bit 1/0xFA, two `clz>>5 == 0` tests |
| `scene.rs:445` | `scene_teardown` | `0x800E1D20` | fade-manager receiver passed implicitly in r3 (`guest_fn!`); thunk `0x80162110(this, free)` |
| `sc_boot.rs:35` | `load_save_icon` | `0x800DF180` (caller) | "the flow and strings are exact; `0x800DF180`'s first argument is …" — argument identity open |
| `sc_boot.rs:293` | `dsc_boot_update_controller_info` | `0x8015C8D0` region | boot controller/state setup, global pointer `0x80377548` |
| `sc_crsin.rs:287` | `fn_807b1c20` | `0x807B1C20` | course-in state machine: many pointer globals (`0x8042A220`, `0x8042A038`, `0x80374188`), five calls |
| `sc_crsin.rs:521` | `fn_807b29a0` | `0x807B29A0` | PMF thunks `0x802DCD74`/`0x802DCDC0`, `0x80315B98` scene globals, descriptor tables `0x80833E68`/`0x80833EA8` |
| `sc_crsin.rs:603` | `fn_807b2b10` | `0x807B2B10` | thunks `0x802DCD70`/`0x802DCDBC`, gate word `0x80429E98`, `0x80101F00` role open |
| `sc_crsin.rs:710` | `fn_807b2d40` | `0x807B2D40` | thunks `0x802DCD6C`/`0x802DCDB8`, four globals incl. `0x8042A44C` |
| `sc_crsin.rs:871` | `fn_807b23b0` | `0x807B23B0` | course-entry: `0x8006A240`/`0x8006A260`/`0x8006A730`/`0x8006A6F0` family, `0x80429F7C`, descriptor `0x80833DA8` |
| `sc_crsin.rs:1156` | `fn_807b2550` | `0x807B2550` | `0x800DF7D0`, three-way global pair `0x80373D88`/`0x80373DC8`, `0x8031A834` |
| `sc_multi.rs:42` | `fn_807ad000` | `0x807AD000` | multiplayer scene ctor: `0x8015FC90`/`0x8015F600`, `0x802BF3D0`/`0x802BFF30`, `0x80833890` |
| `sc_multi.rs:182` | `fn_807ad420` | `0x807AD420` | thunks `0x802DCD68`/`0x802DCDB4`; `0x8062ED90` (REL) call with `0x80429F80` |
| `sc_multi.rs:237` | `fn_807ad4f0` | `0x807AD4F0` | global pointer `0x8042A440` + descriptor `0x808338E0` |
| `sc_multi.rs:272` | `fn_807ad720` | `0x807AD720` | `0x8042A4A8` then `0x800B53A0` — one call/one global, easy to settle |
| `sc_game_over.rs:40` | `fn_807b3c70` | `0x807B3C70` | game-over ctor, `0x8015F600`/`0x8015FC90`, string `0x8081F350` |
| `sc_game_over.rs:89` | `fn_807b3d70` | `0x807B3D70` | ret/teardown twin `0x802B9280`, tiny |
| `sc_game_over.rs:209` | `fn_807b4230` | `0x807B4230` | `0x80102A40` role open, `0x800E1E60` (scene_request) |
| `sc_world9_de_mo.rs:107` | `fn_807b0280` | `0x807B0280` | world-9 demo ctor: `0x800E1690`/`0x800E04B0`/`0x800E0540`, `0x8042A040` |
| `sc_world9_de_mo.rs:141` | `fn_807b02d0` | `0x807B02D0` | `0x800E0450`, `0x8042A040` + `0x80429FB8`, two string tables |
| `sc_world9_de_mo.rs:187` | `fn_807b03b0` | `0x807B03B0` | `0x80109340`/`0x80107F10`/`0x80108160`, `0x8042A468`, `0x80833BE0` |
| `sc_world9_de_mo.rs:236` | `fn_807b0840` | `0x807B0840` | twin of `fn_807b0780`; `0x807B0780`, `0x8042AE10`, `0x80007610` |
| `sc_world9_de_mo.rs:899` | `fn_807b08b0` | `0x807B08B0` | `0x8042A480`, `0x802BF420`/`0x802BFFF0`, thunk `0x802DCC4C`, `0x800B54B0` |
| `sc_game_setup.rs:206` | `fn_807aadd0` | `0x807AADD0` | "table stride, factory chain and comparison constant" — table shapes |
| `sc_game_setup.rs:293` | `fn_807aaf40` | `0x807AAF40` | thunks `0x802DCD70`/`0x802DCDBC`, `0x800B4710`, `0x80371870` |
| `sc_game_setup.rs:334` | `fn_807ab010` | `0x807AB010` | `0x8042A440` load vs address, descriptor `0x80833620` |
| `sc_game_setup.rs:399` | `fn_807ab100` | `0x807AB100` | `0x800E1940`/`0x800E1840` scene pair, `0x80354E90`, `0x80060EF0` |
| `sc_game_setup.rs:502` | `fn_807ab2d0` | `0x807AB2D0` | twin of `fn_807ab010` with `0x808336A0` |
| `sc_stage.rs:690` | `fn_807b8c50` | `0x807B8C50` | ret twin of `0x807B8CB0` (stage ctor), `0x80007610` |
| `sc_stage.rs:759` | `fn_807b84c0` | `0x807B84C0` | "halfword divisors" note in CONTEXT; `0x80315B98`, `0x8042A070`, `0x80429E98` |
| `sc_stage.rs:1066` | `fn_807b8b90` | `0x807B8B90` | six calls incl. `0x80164B30`/`0x80253E60`, `0x8042A480` |
| `sc_stage.rs:1230` | `fn_807b8cb0` | `0x807B8CB0` | stage ctor: `0x807AC270`/`0x807AC260`/`0x807AC280`, `0x80164B70`/`0x80164B80`, thunks `0x802DCD6C`/`0x802DCDB8` |
| `sc_stage.rs:1316` | `fn_807b65c0` | `0x807B65C0` | two-gate body, easy to settle |
| `sc_stage.rs:1350` | `fn_807b6660` | `0x807B6660` | twin of `fn_807b65c0`, second virtual slot |
| `sc_stage.rs:1386` | `fn_807b6d60` | `0x807B6D60` | `0x802E17DC` (engine), `0x8016B410`, `0x8081FE60` |
| `sc_stage.rs:1430` | `fn_807b7080` | `0x807B7080` | `0x807B87F0`, `0x8042A1F0` load, `0x80162B00`, `0x80315B9D` |
| `sc_stage.rs:1580` | `fn_80101aa0` | `0x80101AA0` | "Ghidra prints only `owner`; two forwarded arguments visible" — argument registers |
| `sc_movie.rs:42` | `fn_807b4de0` | `0x807B4DE0` | movie ctor, nine globals incl. `0x8042A1B8`, `0x802DC9A0` |
| `sc_movie.rs:143` | `fn_807b5bf0` | `0x807B5BF0` | ret twin of `0x807B5C60`; `0x8042AE10` |
| `sc_movie.rs:380` | `fn_807b4cd0` | `0x807B4CD0` | `0x8042A44C` + three engine calls |
| `sc_result.rs:42` | `fn_807ae720` | `0x807AE720` | results ctor, `0x8015FC90`/`0x8015F600`, `0x80833990` |
| `sc_crsin.rs:111` | `fn_807b1800` | `0x807B1800` | tiny ret/twin pair `0x802B9280` |
| `sc_crsin.rs:141` | `fn_807b1840` | `0x807B1840` | twin of `fn_807b1800` |
| `sc_crsin.rs:241` | `fn_807b1af0` | `0x807B1AF0` | `0x800E1BE0` + `0x800C9560`, class identity inferred |
| `sc_crsin.rs:475` | `fn_807b22e0` | `0x807B22E0` | `0x8008EB20`/`0x8008EC40`/heap `0x80377C48`, `0x80833D68` |
| `sc_crsin.rs:827` | `fn_807b15d0` | `0x807B15D0` | `0x800DF7D0`, `0x8042A038`, two string tables |
| `sc_crsin.rs:964` | `fn_807b27a0` | `0x807B27A0` | `0x807B1EE0` self-ish call, `0x80354E50`/`0x80354E8C`/`0x80354E90` |
| `sc_crsin.rs:1048` | `fn_807b2050` | `0x807B2050` | `0x80315B97`/`0x801024A0`/`0x803741D0`, `0x80429CC0` |
| `sc_crsin.rs:710` | `fn_807b2d40` | `0x807B2D40` | (see above) |
| `sc_effect_proc.rs:43` | `stage_block_bind_buffer_store` | `0x80092C00` region | "forwarded arguments reconstructed from `0x80092C00`" — arg regs |
| `score_mng.rs:52` | `scene_play_sound` | `0x800B3540` region | `0x8005FB90`/`0x80060690`/`0x80060460` triple, role of `0x80102A40`-style calls |
| `share_bg_tex_proc.rs:36` | `bg_buffer_configure` | `0x800833E0` | small, `0x80077B40` |
| `share_bg_tex_proc.rs:69` | `bg_buffer_release` | `0x80083440` | small, single call |
| `sc_game_over.rs:182` | `fn_807b3f50` | `0x807B3F50` | **low** confidence (one `low` body in the folder) |

## Suggested order for the next lane

1. The twins/ret stubs (`fn_807b1800`, `fn_807b1840`, `fn_807b3d70`, `fn_807b8c50`,
   `fn_807b65c0`, `fn_807b6660`, `bg_buffer_configure`, `bg_buffer_release`) — cheap,
   settle first.
2. `scene.rs` `scene_base_update` / `scene_teardown` — highest gameplay impact and both
   are flagged for an unknown receiver.
3. Course-in `sc_crsin.rs` state machines (`fn_807b1c20`, `fn_807b29a0`, `fn_807b2b10`,
   `fn_807b2d40`, `fn_807b23b0`) and world-9 demo (`fn_807b0280`..`fn_807b08b0`); check
   every `0x802DCDxx` PMF thunk's `r4`/`r5` and every `0x8042A0xx`/`0x80429Exx` global
   for load-vs-address.
4. `sc_game_setup.rs` table bodies (`0x807D0738`, `0x80833620`, `0x808336A0` are data,
   not code) and the two `fn_807ab010`/`fn_807ab2d0` twins.

## Evidence / verification

- `cargo check --lib`: 0 errors, 24 warnings (matches baseline 24).
- No listings were decoded in this session, so there are **no FIXED bodies** and no
  claims of correctness. All 52 medium/low bodies remain unaudited.
