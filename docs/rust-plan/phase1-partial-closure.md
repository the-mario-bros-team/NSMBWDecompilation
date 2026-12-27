# Phase 1 partial/deferred closure audit

This is a specification audit, not a source edit. Statuses and categories are
from the frozen inventory in `docs/COVERAGE_FINAL.md`; addresses and Rust
locations are the checked-in name table. The two deferred `d_basesNP` entries
are described as `stub` in the ledger summary but are called deferred in the
coverage heading. They are counted once below. ΓÇ£SafeΓÇ¥ means expressible in the
current pure-Rust ABI without inventing caller state or changing the contract.

## Partial rows

| Address | Rust location / identified routine | Missing operation and exact closure requirement | Safe to close under current contract? |
|---|---|---|---|
| `0x801ACE30` | `src/audio/ax.rs`, `os_load_context` | Restore the saved context including `rfi`/machine-state transition. Requires a PPC context-restore/`asm` ABI that can resume the supplied image. | No; unsafe register/privileged-state transfer. |
| `0x800041C0` | `src/boot/entry.rs`, `init_registers` | Restore initialization of the saved general-register image as the original routine does. Requires register-level assembly at the original ABI boundary. | No. |
| `0x802E9300` | `src/engine/main_loop.rs`, `init_metro_trk` | Preserve the exact MetroTRK initialization register/SPR effects; needs the missing machine-state semantics represented as inline PPC operations. | No under portable Rust. |
| `0x802E9398` | `src/engine/main_loop.rs`, `init_metro_trk_bba` | Same class: reproduce exact TRK BBA initialization machine state with PPC operations and correct ABI-preserved registers. | No under portable Rust. |
| `0x802EA6BC` | `src/engine/main_loop.rs`, `trkrestore_extended1_block` | Restore the extended register block, including the original SPR/FPR/GPR image effects. Requires assembly rather than ordinary Rust assignments. | No. |
| `0x802EC9CC` | `src/engine/main_loop.rs`, `trk_interrupt_handler` | Preserve interrupt-entry/exit and machine-state effects (`mtmsr`/register image). Needs a privileged interrupt ABI. | No. |
| `0x802ECCB4` | `src/engine/main_loop.rs`, `trkswap_and_go` | Complete the context swap and transfer control with the original LR/MSR composition. Requires non-returning PPC context-switch assembly. | No. |
| `0x801A9D40` | `src/runtime/init.rs`, `init_fpu_registers` | Reproduce the FPR initialization state exactly, including machine register effects. Requires dedicated PPC register initialization. | No under portable Rust. |
| `0x80234A80` | `src/resource/bres.rs`, `nw4r_db_exception_printf` | Consume the caller's variadic argument descriptor/frame. The present explicit `args` form has no caller-frame source; closure needs caller-owned overflow/descriptor data passed through a stable ABI from every caller. | No evidence that all callers can supply it; do not synthesize. |
| `0x80236230` | `src/resource/bres.rs`, `nw4r_db_dbg_print_base_registerf` | Same descriptor gap for the `DbgPrintBase<char>` formatter. Add a caller-frame descriptor parameter and thread it from each call site before removing partial status. | No until every caller is audited and supplies it. |
| `0x802365E0` | `src/resource/bres.rs`, `nw4r_db_dbg_print_base_registf` | Same missing caller-owned varargs descriptor for the `DbgPrintBase<char>` registration formatter. | No until caller ABI is proven. |
| `0x80236FC0` | `src/resource/bres.rs`, `nw4r_db_dbg_print_base_registerf` (wide) | Same missing caller-owned descriptor, with wide-character formatting. | No until caller ABI is proven. |
| `0x80237370` | `src/resource/bres.rs`, `nw4r_db_dbg_print_base_registf` (wide) | Same missing caller-owned descriptor, with wide-character formatting. | No until caller ABI is proven. |
| `0x80107050` | `src/framework/text_writer.rs`, `text_writer_print` | Read variadic values beyond named registers from the caller's overflow area. Closure needs a frame/`va_list` view provided at each call site; preserve the existing format/argument parsing. | No until caller-frame plumbing exists. |
| `0x80107170` | `src/framework/text_writer.rs`, `text_writer_calc_rect` | Same `va_list` overflow-area gap for measurement. Pass and decode the caller's overflow area at all call sites. | No until caller-frame plumbing exists. |
| `0x80A0DB40` | `src/enemies/mini_goomba.rs`, `mini_goomba_set_speed_x_by_side_then_switch_state` | The indirect jump targets behind the dispatch at `0x80A0DB80` are not recoverable from shipped words. Closure would need a proven target table; copying visible arms cannot invent its entries. | No evidence-backed closure. |
| `0x80133E10` | `src/player/player.rs`, `d_ac_py_set_hang_action_wait` | The switch target table at `0x80133E58` is not recoverable from shipped words. Need a proven target map or caller evidence for every target. | No evidence-backed closure. |
| `0x80292C90` | `src/render/gx_band.rs`, `nw4r_ef_particle_manager_calc` | Complete the remaining paired-single/GQR0 keyframe/trace walk, preserving the scalar `f32` values and exact `psq` ordering. Existing notes say the cause remains open; closure requires resolving that walk against the listing and matching the remaining branch/data path in Rust. | Not yet; evidence gap remains. |
| `0x80299840` | `src/render/gx_band.rs`, `nw4r_ef_emitter_form_cube_emission` | Finish the sphere/grid emission path and paired-single construction. The source history reports the cloud half reconstructed and the still-open `ps` path; additionally verify the previously reported swapped cloud arms. If listing confirms only arm polarity, correct the branch in Rust and re-audit all remaining `psq` operands before promoting. | Potentially; arm correction is safe if confirmed, but full closure is not established. |
| `0x802A71D0` | `src/render/gx_band.rs`, `nw4r_ef_draw_smooth_stripe_strategy_draw_section_tube_b_spline` | Complete the remaining edge offsets sourced from `ps5[0]`/`ps6[0]`, preserving GQR0 scalar decode and exact interpolation/store order. The wave audit establishes weights and emitted vectors but leaves paired-single edge construction. | Not yet; needs a proven instruction-equivalent expression. |
| `0x80AEEA30` | `src/objects/lifts/rail_poly.rs`, `set_rail_poly_scale` | The `+0xE4` store reads the caller's otherwise-uninitialized `0x10(r1)` slot. Exact closure requires carrying that original frame word from the caller into the body at the existing call boundary. | No until caller frame contents are captured; zero/default is not justified. |
| `0x80086B20` | `src/game/stage.rs`, `bg_unit_tile_write_cell` | The wrapper around `0x802DCBFC` forwards only `r3`, while its call site supplies `r4`/`r5`. Preserve and forward all three PPC arguments at the Rust call site/signature. | Yes, once the wrapper call is corrected and verified. |
| `0x80176410` | `src/framework/homebutton.rs`, `homebutton_home_button_init_volume` | Finish the gauge conversion path's GQR0/`psq_l` scalar semantics, including exact `f32` conversion and subsequent stores. The source audit records the ten-slot walk and widget update, but paired-single image remains. | Potentially, if exact scalar decode and sequence are transcribed from the listing. |

## Deferred `d_basesNP` rows

| Address | Rust location | Known gap | Safe to close? |
|---|---|---|---|
| `0x806E2BF0` | `src/rel_hand/batch_03.rs` (96 bytes); call site also in `src/objects/lifts/lift_water_wheel.rs` | Reads state that no shipped code writes. To close, establish the valid caller-provided state and its initialization/lifetime, then model that read; absent such evidence, the observed data is undefined from the shipped program's point of view. | No; retain deferred. |
| `0x80697090` | `src/rel_fill/bases_05.rs` (248 bytes) | Reads state that no shipped code writes. Closure needs proof of a valid external writer or an initialized state source and exact lifetime. | No; retain deferred. |

## Reconciliation

The above is 23 partial + 2 deferred rows. The categories and address set match
`docs/COVERAGE_FINAL.md`. The inventory claims no further tabled rows are
missing. The work that could be safely closed without a new ABI facility is
limited to individually confirmed transcription/argument issues such as
`0x80086B20`; no source edits were allowed in this audit, so status changes
remain for the owning source worker.

