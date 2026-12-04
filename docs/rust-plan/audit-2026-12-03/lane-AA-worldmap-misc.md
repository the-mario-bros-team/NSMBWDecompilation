# Lane AA - world_map misc (`# Confidence: medium`)

Repo: `<repo>`.
Bodies are decoded from `work/rels/elf/d_basesNP.elf` unless the address is
`0x800xxxxx`/`0x8010xxxx`, which is `work/dol/main.elf`.

Lane N had no report file; its commit `64319e7` settled four bodies
(`bgm_sync::fn_80102db0`, `puku::fn_807a0bd0`, and the two `spline` bodies).
Those four are not re-audited here.

Verification: `cargo check --lib` -> 0 errors, 24 warnings (baseline 24).

## FIXED (5)

### 1. `puku::fn_807a0090` - 4 offset constants were 0
File `src/world_map/puku.rs`.  Letter `FUN_807a0090` @ `0x807A0090`.

- `0x807A017C`-`0x807A019C`: after `pos -= vcall(+0xAC)` the code loads
  `0x8081BEA4` (0.0), `0x8081BEA8` (20.0), `0x8081BEAC` (0.0) with `lfs` and
  adds each. The Rust added literal `0.0` to all three, so Y was 20 low.
- `0x807A0200` (`lfs f0,0xB8(r4)` = `0x8081BEF8` = 200.0),
  `0x807A0208` (`0x8081BEF4` = 0.0), `0x807A021C` (`0x8081BEF0` = -50.0),
  used at `0x807A0228`/`0x807A0230`/`0x807A0234`: the aim point is
  `(node - element) + (-50, 0, 200)`. The Rust added `0.0` to all three.
- Data proven from `fn_807a1170` (`0x807A1180`-`0x807A1344`) and the literals at
  `0x807D02A0`/`0x807D02B8`/`0x807D02BC`/`0x807D02C0`.
Fixed by loading the three constants through `crate::platform::rel(..)`.

### 2. `bubble::fn_8075da30` - `read_u32` where the original uses `lha`
File `src/world_map/bubble.rs`.  Letter `FUN_8075da30` @ `0x8075DA30`.

- `0x8075DAB0`: `a8c8003c lha r6,0x3C(r8)` with `r8 = 0x80814798` loads the
  signed halfword at `0x808147D4` (value 60). The Rust passed
  `read_u32(0x8081_47D4)` = `0x003C0000`.
Fixed to `read_u16(..) as i16 as i32 as u32`.

### 3. `bubble::fn_8075dc40` - wrong `f1` and swapped spawn floats
File `src/world_map/bubble.rs`.  Letter `FUN_8075dc40` @ `0x8075DC40`.

- `0x8075DCC8` loads `2.5` into f1 only to scale the two amplitudes; the value
  actually passed is reloaded at `0x8075DCF0` from `0x4C(r8)` (= `record+4`,
  `18.0`). The Rust forwarded `scale` (2.5), so the third float was wrong.
- `0x8075DCC0` branches (not-taken when `pos.z < actor.z`) to the f2/f3 arms
  at `0x8075DD00` (`f2=[r8+0x58]`, `f3=[r8+0x54]`) and `0x8075DCC8`
  (`f2=[r8+0x54]`, `f3=[r8+0x58]`). The Rust's two arms were swapped.
Fixed `first = read_f32(record + 0x04)` and exchanged the b/c arguments.

### 4. `note::fn_80776440` - epsilon comparison was strict / NaN-wrong
File `src/world_map/note.rs`.  Letter `FUN_80776440` @ `0x80776440`.

- `0x807765E8`-`0x80776600`: `fcmpo` + `cror 2,0,2` + `mfcr` + `rlwinm ... 3,31,31`
  + `beq` is the `abs(d) <= FLT_EPSILON` idiom (confirmed by the identical
  `0x80160C00` sequence in `0x80160AE0` and by `fn_807bf860`'s existing note).
  The Rust used `!(abs(d) >= eps)`, i.e. `<` and true for NaN.
Fixed to `distance.abs() <= 1.192_092_9e-7`.

### 5. `koopa_jr::fn_8076da30` - state 1 spawn scale
File `src/world_map/koopa_jr.rs`.  Letter `FUN_8076da30` @ `0x8076DA30`
(state 1 at `0x8076DB2C`).

- `0x8076DBA4`-`0x8076DBB8`: `lfs f1,0xA8(r31)` (5.0), `lfs f2,0x88(r31)`
  (`0x807CF228` = 0.5), `lfs f3,0x90(r31)` (0.0) into `0x8076E490`.
  The Rust passed `1.5` for f2 (state 2 at `0x8076DBE0` correctly uses
  `0xAC(r31)` = `0x807CF24C` = 1.5).
Fixed state 1 to 0.5.

## CORRECT (29)

| file | body | address | proof |
|---|---|---|---|
| puku.rs | `fn_807a1170` | `0x807A1170` | all stores/loads `0x807A1184`-`0x807A1344` match (incl. `0x807A11C0` store of `[0x8042CF6C]` and `0x807A11F4` guard) |
| puku.rs | `fn_8079fe20` | `0x8079FE20` | `0x8079FE34`-`0x8079FF2C` (r4/r5 strings, `0x224` part size, pair `r1+0x10`/`r1+0xC`, slot `0x18` at `0x8079FEFC`) |
| route_manager.rs | `wm_effect_weight` | `0x80103D30` | `lwz r3,4(r3); b 0x80106C70` (2 words) |
| anchor.rs | `fn_8075aa50` | `0x8075AA50` | `0x8075AA70`/`0x8075AA74`/`0x8075AA78` `lha`s + `0x8075AA98` transform + `0x8075AAC4` `0x8016EF50` (0x8016EF50 reads only `lhz 0`) |
| anchor.rs | `fn_8075ab00` | `0x8075AB00` | `0x8075AB28` string, `0x8075AB50` relocation add, `0x8075AB90`-`0x8075ABA4` `0xBF8` stride, `0x8075ABC0` tail |
| surrender.rs | `fn_807a1610` | `0x807A1610` | `0x807A1630`-`0x807A1700` (loop table, `0x807D02D8` flag), `0x807A1718`-`0x807A17A8` guards (result==0 arm uses `0x220` and stores 0; !=0 uses `0x1E8` and stores 1) |
| bubble.rs | `fn_8075d300` | `0x8075D300` | `0x8075D328`-`0x8075D488` (three 0x40/0x2C/0x38 strides, names at `0x808149BC/C8/D4`), `0x8075D4B4`-`0x8075D570` (ten 0x7C records) |
| bubble.rs | `fn_8075e010` | `0x8075E010` | `0x8075E034`-`0x8075E13C` (inside test with `0x807CEC50`, midpoint scale `0x807CECA4`, `0x8042A26C` effect 0xF, `0x80832610`) |
| manta.rs | `fn_807714f0` | `0x807714F0` | `lbz r3,0xFFFFA24D(r3)` with `lis r3,0x8043` |
| manta.rs | `fn_807712f0` | `0x807712F0` | `0x807712F0`-`0x80771390`: position/angles, `0x801C0BD0`, `0x8016EF50`, target slots |
| yogan_pillar.rs | `fn_80786cf0` | `0x80786CF0` | `0x80786D28`-`0x80786DF0` (strings `0x80818E68/78`, part `0x27`, pane at `0x224`, table 0x8016 0x9F80) |
| teresa.rs | `fn_807839d0` | `0x807839D0` | jump table `0x80828890` (states 0-7 + 0x10), `0x80783A2C` `lha` 10, `0x80783B88` state 6 (`-180/10`, dir/step), all stores match |
| koopa_castle.rs | `fn_80791610` | `0x80791610` | `0x80791630`-`0x807916A8` identical transform shape |
| koopa_castle.rs | `fn_807916c0` | `0x807916C0` | `0x807916EC`-`0x80791884`: mode ladder, `0x9/10/11` states, `0x268` values, `0x801016B0` with `(scheduler, state, this, player, 0xC8)` |
| director.rs | `fn_8078e7e0` | `0x8078E7E0` | `0x8078E7F8`-`0x8078E8B0`; the two-call predicate at `0x8078E828`-`0x8078E84C` and fail/vcall arms match |
| director.rs | `fn_8078e8d0` | `0x8078E8D0` | `cmpi 1/2` returns 4/2/1 |
| director.rs | `fn_8078e910` | `0x8078E910` | `0x8078E920` `0x8019BC20([0x8042A4A8])`, `0x8078E934` conditional `0x80101110` |
| director.rs | `fn_8078e950` | `0x8078E950` | `0x8078E958`-`0x8078E998` |
| director.rs | `fn_8078ecc0` | `0x8078ECC0` | `0x8078ECD4` `0x8078EDF0(this)`, `0x8078ECDC` byte store, `0x8078ECE0` nonzero arm |
| peach_castle.rs | `fn_80777670` | `0x80777670` | `0x8077767C`-`0x807776B4`: `0x800E0380([0x8042A040],-1)`, `0x800CE3F0(obj,0,0x28,0x10)`, `[0x80429F7C]+0x60=2` |
| ibara.rs | `fn_807901e0` | `0x807901E0` | `0x80790210`-`0x80790258`: 0x15 loop, marker `0x8081AB94`, `0x80168400`/`0x80164F00` |
| cannon.rs | `fn_8075ea40` | `0x8075EA40` | `0x8075EA5C`-`0x8075EAB4`: manager, slot `+0x60`, `0x164` byte, model `+0x1C`, `0x801006C0` |
| togezo.rs | `fn_80784740` | `0x80784740` | `0x80784760`-`0x807847C4`: 2000/1 landing call, events 0x0E/0x56, vtable `+0x68` |
| dokan_route.rs | `fn_807630c0` | `0x807630C0` | `0x8076314C`-`0x80763268`: `0x2D` sound, `(hi-lo)` seed, `(1-(fade-next)/fade)*amp` |
| se_manager.rs | `wm_effect_record_play_position` | `0x80105060` | `0x8010508C`-`0x80105190`: id/kind/channel, id overrides 2/3/0xD, action==5 -> 0x18, `0x8019A6D0` |
| se_manager.rs | `wm_effect_record_submit` | `0x80105240` | `0x80105264`-`0x80105348`: kinds 2/3/4/5/6 with slots `+0x20`/`+0x24` and `0x80195370`/`0x801954A0` |
| se_manager.rs | `wm_effect_record_dispatch` | `0x80104CC0` | `0x80104CF0`-`0x80104F8C`: `+0x28`/`+0x2C` vs `+0x30`, tag 0xC, kinds 0/2/3/4/5, `lha` short args |
| switch.rs | `fn_807828c0` | `0x807828C0` | `0x807828E0`-`0x80782958` transform shape |
| board.rs | `fn_8075c6f0` | `0x8075C6F0` | `0x8075C734`-`0x8075C908`: RTTI `0x802F8FF0`, option `(0x30001,0)`, nodes 1..8, `0x8000D660` active flag |

## UNSURE / not settled

- `koopa_jr::fn_8076da30` states `0x8..0xF`: state 1 fix is listing-proven and
  states 0-7 were compared instruction-by-instruction; states 8-0xF were only
  structurally checked (their jump-table targets are `0x8076E000`-`0x8076E450`
  and the constants at `0x807CF260`-`0x807CF270` match). No other difference
  was found, but those four states were not fully register-traced.
- `teresa::fn_807839d0`: the dispatch table lives at `0x80828890`, inside the
  module's zero-file-size bss section, so entries for states 8..0xF could not
  be read statically. The Rust `_ => {}` matches the observed body layout
  (only states 0-7 and 0x10 have code blocks).

## Not edited outside the assigned set
No changes to `CONTEXT.md`, docs, `generated.rs`, `layouts/`, `ledger/`, or any
other lane's files.
