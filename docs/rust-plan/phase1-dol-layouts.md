# Phase 1 proven DOL layout evidence

Scope: layout facts that can be stated from checked-in constructor/disassembly
evidence. This note does not promote a field from `unk_*` on the strength of
its offset alone. The broader source sweep requested for this phase is
read-only; no source layout is changed here.

## Actor base chain, SMNE01 rev 1

`phase1-actor-base-layout.md` records the constructor-derived chain and field
evidence. The following facts are directly supported there by constructor
stores, zero initialization, or constructor calls:

| Type | Offset | Size | Proven field / type | Evidence |
|---|---:|---:|---|---|
| `fBase_c` | `0x00` | 4 | `id: u32` | constructor store |
| `fBase_c` | `0x04` | 4 | `params: u32` | constructor store |
| `fBase_c` | `0x08` | 2 | `profile_name: u16` | constructor store |
| `fBase_c` | `0x0A` | 1 | `lifecycle_state: u8` | zero initialization |
| `fBase_c` | `0x0B` | 1 | `delete_request: bool` | zero initialization |
| `fBase_c` | `0x0C` | 1 | `update_request: bool` | zero initialization |
| `fBase_c` | `0x0D` | 1 | `create_request: bool` | zero initialization |
| `fBase_c` | `0x0E` | 1 | `group_type: u8` | constructor store |
| `fBase_c` | `0x0F` | 1 | `proc_control: u8` | constructor store |
| `fBase_c` | `0x10` | `0x4C` | `manager: fManager_c` | constructor calls `0x80161530` |
| `fBase_c` | `0x5C` | 4 | `heap: EGG::FrmHeap *` | zero initialization |
| `fBase_c` | `0x60` | 4 | vtable pointer | constructor store |
| `dBase_c` | `0x60` | 4 | vtable pointer | constructor store |
| `dBase_c` | `0x64` | 4 | `owner_set: cOwnerSetMg_c` | constructor store |
| `dBase_c` | `0x68` | 4 | `kind_string: const char *` | constructor store |
| `dBase_c` | `0x6C` | 4 | `profile_name_string: const char *` | constructor store |
| `dBaseActor_c` | `0x70` | `0x0C` | `actor_link: fLiNdBaLink_c` | constructor store |
| `dBaseActor_c` | `0x7C` | `0x30` | `matrix: mMtx_c` | zero initialization |
| `dBaseActor_c` | `0xAC` | `0x0C` | `pos: mVec3_c` | constructor stores |
| `dBaseActor_c` | `0xB8` | `0x0C` | `prev_pos: mVec3_c` | constructor stores; postExecute relation is documented in `CONTEXT.md` |
| `dBaseActor_c` | `0xC4` | `0x0C` | `pos_change: mVec3_c` | zero initialization; postExecute computes `pos - prev_pos` |
| `dBaseActor_c` | `0xD0` | `0x0C` | `center_offset: mVec3_c` | constructor stores |
| `dBaseActor_c` | `0xE8` | `0x0C` | `speed: mVec3_c` | zero initialization |
| `dBaseActor_c` | `0xF4` | `0x0C` | `speed_target: mVec3_c` | zero initialization |
| `dBaseActor_c` | `0x100` | 6 | `angle: mAng3_c` | constructor stores, 2-byte units |
| `dBaseActor_c` | `0x106` | 6 | `move_angle: mAng3_c` | constructor stores, 2-byte units |
| `dBaseActor_c` | `0x10C` | 4 | `forward_speed: f32` | zero initialization |
| `dBaseActor_c` | `0x110` | 4 | `forward_speed_target: f32` | zero initialization |
| `dBaseActor_c` | `0x114` | 4 | `gravity: f32` | zero initialization |
| `dBaseActor_c` | `0x118` | 4 | `fall_speed_limit: f32` | zero initialization |
| `dBaseActor_c` | `0x11C` | 4 | `accel: f32` | zero initialization |
| `dBaseActor_c` | `0x120` | 4 | `flags_120: u32` | constructor store |
| `dBaseActor_c` | `0x124` | 1 | `draw_enabled: bool` | constructor store; read by `preDraw` |

`dBaseActor_c::unk_dc` and byte `unk_125` remain unknown: their constructor
activity proves initialization and extent, not semantic names. The constructor
correction and inherited sizes are in the referenced layout note. No stronger
field claims for the other requested subsystems were found in the checked-in
evidence inspected for this audit.

## Name-index accounting

`phase1-dol-names.tsv` indexes all **9,926** `main.dol` rows in
`phase1-name-table.tsv` with `assessment=agreement`. Each row's evidence is
three-source agreement (`reviewedE1`, `normalizedE1`, and `recomp`) plus its
reviewed symbol row. It is an evidence index, not a claim that 9,926 new names
were discovered in this pass. The table contains **zero** `main.dol`
`currentName` values matching `fn_80...` or `sub_80...`; the request for 500ΓÇô
1,000 remaining automatic names therefore has no supported candidates in this
checkout. Do not fill the gap with body-inferred names or unsupported guesses.

