//! `dWmKameckDemoCamera_c`: the camera of the Kameck cutscene, 10 functions.
//!
//! Start at [`destroy_kameck_route_entries_80c50b10`] (its first function). The fields are typed by the
//! [`DWmKameckDemoCamera`] view of guest memory
//! (`layouts/worldmap/dWmKameckDemoCamera_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;
use crate::game::layouts::Rec80c51430Owner;
use crate::game::layouts::WmWordCell;
use super::engine::*;
use crate::game::layouts::{DWmKameckDemoCamera, Rec80c512f0Slot, Rec80c51520Slot, Rec80c516e0Slot, WmKameckDemoCameraUnk8};

/// Data table at `0x80C6_C1A8`, indexed by `populate_route_row_80c51520`.
const TBL_80C6C1A8: usize = 0x80C6_C1A8;

/// Data table at `0x80C7_1128`, indexed by `build_kameck_route_entries_80c51460`.
const TBL_80C71128: usize = 0x80C7_1128;


/// Destroys the two effect-slot pairs and optionally releases the object.
///
/// The object's vtable word becomes `0x80C6C474`. For each of the two entries,
/// the word at `+0x0C` is released with `0x80106200(object, 1)` and the word at
/// `+0x14` is destroyed through its own vtable slot `+0x08` with argument 1.
/// A positive `free_it` releases the object itself with `0x802B9280`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c50b10`, address `0x80C50B10`, size 196 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c50b10_FUN_80c50b10.c`.
///
/// # Arguments
/// * `this` - sub-object to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One vtable write, two release calls, two virtual destructor calls and one
/// optional allocation release.
///
/// # Safety
/// `this` must be null or a live object; every non-null child must be a valid
/// object.
///
/// # Confidence
/// high - the two-entry loop, both release calls and the return are literal.
pub unsafe fn destroy_kameck_route_entries_80c50b10(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::write_u32(this, crate::platform::rel(0x80C6_C474));
        for index in 0..2 {
            let owner = WmWordCell::at(this + DWmKameckDemoCamera::OFFSET_UNK_C + index * 4).value() as usize;
            if owner != 0 {
                platform::call2(0x8010_6200, owner as u32, 1);
            }
            let child = WmWordCell::at(this + DWmKameckDemoCamera::OFFSET_UNK_14 + index * 4).value() as usize;
            if child != 0 {
                vcall2(child, 0x08, child as u32, 1);
            }
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Aim/travel update for one of four launcher slots.
///
/// The slot object's current transform is written to the actor position, the
/// travel vector is measured against the previous position, and a random gate
/// decides whether that travel is handed to `0x800F6410` as a velocity. The
/// slot object's own progress value is returned unchanged.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51310`, address `0x80C51310`, size 284 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51310_FUN_80c51310.c`.
///
/// # Arguments
/// * `owner` - container with the actor pointer at `+0x08` and four slot
///   object pointers at `+0x14..+0x20`.
/// * `index` - slot index (the export scales it by four).
///
/// # Returns
/// The `0x80103B40(slot)` progress value, returned unchanged.
///
/// # Side effects
/// `0x80103C80` overwrites the actor position at `+0xAC/+0xB0/+0xB4`;
/// `0x801C1650` updates the two local vectors; when
/// `0x80C592A0 < 0x802BE470()`, the difference vector is written at
/// `+0x44/+0x48/+0x4C` and passed to `0x800F6410(actor, actor + 0x44)`.
///
/// # Safety
/// `owner + 0x14 + index*4` must hold a valid slot object and the actor must
/// be live.
///
/// # Confidence
/// medium - the control flow and stores are literal; the two vector helpers'
/// exact semantics are not proven, so their addresses are kept raw.
pub unsafe fn update_demo_camera_route_80c51310(owner: usize, index: i32) -> u32 {
    let camera = DWmKameckDemoCamera::at(owner);
    let slot = WmWordCell::at((owner as isize + index as isize * 4 + 0x14) as usize).value();
    let progress = platform::call1(D_WM_ROUTE_MANAGER_CALCULATE, slot);

    let actor = camera.unk_8() as usize;
    let actor_obj = WmKameckDemoCameraUnk8::at(actor);
    let mut previous = crate::platform::GuestLocal::new( [
        actor_obj.unk_ac(),
        actor_obj.unk_b0(),
        actor_obj.unk_b4(),
    ]);

    let mut transformed = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(
        0x8010_3C80,
        transformed.as_mut_ptr() as u32,
        slot,
    );
    actor_obj.set_unk_ac(transformed[0]);
    actor_obj.set_unk_b0(transformed[1]);
    actor_obj.set_unk_b4(transformed[2]);

    let actor = camera.unk_8() as usize;
    let actor_obj2 = WmKameckDemoCameraUnk8::at(actor);
    let mut current = crate::platform::GuestLocal::new( [
        actor_obj2.unk_ac(),
        actor_obj2.unk_b0(),
        actor_obj2.unk_b4(),
    ]);
    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let squared = call_f32_2(
        0x801C_1650,
        previous.as_mut_ptr() as u32,
        current.as_mut_ptr() as u32,
    );

    let threshold = platform::read_f32(crate::platform::rel(0x80C5_92A0)) as f64;
    let sqrt = crate::platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32);
    let sample = sqrt(squared) as f64;
    if threshold < sample {
        camera.set_unk_44(current[0] - previous[0]);
        camera.set_unk_48(current[1] - previous[1]);
        camera.set_unk_4c(current[2] - previous[2]);
        platform::call2(0x800F_6410, actor as u32, (owner + 0x44) as u32);
    }

    progress
}

/// Builds the two Kameck route entries and their `0x38`-byte elements.
///
/// On first use the two static path pointers at `0x80C71128`/`0x80C7112C` are
/// filled from `0x80C6C148`/`0x80C6C15C` and guarded by `0x80C71130`. The
/// helper then fills both slots: `0x80C51520` consumes the path pointer and
/// [`create_route_element_80c516e0`] consumes the corresponding `+0x0C`/`+0x10` row handle.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51460`, address `0x80C51460`, size 188 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51460_FUN_80c51460.c`.
///
/// # Arguments
/// * `this` - route owner with the two row handles at `+0x0C` and `+0x10`.
///
/// # Side effects
/// One-time static initialization and, per slot, one path setup and one
/// element construction.
///
/// # Safety
/// `this` must cover `+0x10`; the static path words must be readable.
///
/// # Confidence
/// medium - the guard, both pointers and the loop are literal; the first
/// callee is kept as a by-address call because it is not translated.
pub unsafe fn build_kameck_route_entries_80c51460(this: usize) {
    if platform::read_u8(crate::platform::rel(0x80C7_1130)) == 0 {
        // observed: PTR_s_kameckRoute1 / PTR_s_kameckRoute2 at these words.
        platform::write_u32(crate::platform::rel(0x80C7_1128), platform::read_u32(crate::platform::rel(0x80C6_C148)));
        platform::write_u32(crate::platform::rel(0x80C7_112C), platform::read_u32(crate::platform::rel(0x80C6_C15C)));
        platform::write_u8(crate::platform::rel(0x80C7_1130), 1);
    }

    let mut index = 0usize;
    while index < 2 {
        let path = platform::read_u32(crate::platform::rel(TBL_80C71128) + index * 4);
        platform::call3(crate::platform::rel(0x80C5_1520), this as u32, index as u32, path);
        platform::in_frame(crate::platform::rel(0x80C5_16E0u32), || create_route_element_80c516e0(
            this,
            index as u32,
            WmWordCell::at(this + DWmKameckDemoCamera::OFFSET_UNK_C + index * 4).value(),
        ));
        index += 1;
    }
}

/// Constructs one `0x38`-byte Kameck route element and publishes its handle.
///
/// `0x802B9210(0x38)` allocates the element. The constructor `0x80103AC0`
/// produces the handle stored at `slot + 0x14`. A nine-word descriptor is then
/// built from the route constants at `0x80C6C194..0x80C6C1A4`, the runtime
/// vector at `0x80377DC8` and the caller's `value`, and passed to
/// `0x80103D40`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c516e0`, address `0x80C516E0`, size 204 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c516e0_FUN_80c516e0.c`.
///
/// # Arguments
/// * `this` - route owner; the slot is `this + 4 * index + 0x14`.
/// * `index` - element index.
/// * `value` - first word of the descriptor (the path handle).
///
/// # Side effects
/// Allocates `0x38` bytes and performs the descriptor call.
///
/// # Safety
/// `this + 4 * index + 0x14` must be writable.
///
/// # Confidence
/// medium - all stores and the descriptor layout are literal; the export
/// prints `0x80103AC0` without arguments, so the allocator block is not
/// forwarded here.
pub unsafe fn create_route_element_80c516e0(this: usize, index: u32, value: u32) {
    let allocation = platform::call1(0x802B_9210, 0x38);
    let handle = if allocation != 0 {
        platform::call1(0x8010_3AC0, allocation)
    } else {
        0
    };

    let slot = this + index as usize * 4;
    Rec80c516e0Slot::at(slot).set_unk_14(handle);

    let mut descriptor = crate::platform::GuestLocal::new( [0u32; 9]);
    descriptor[0] = value;
    descriptor[1] = platform::read_u32(crate::platform::rel(0x80C6_C194));
    descriptor[2] = platform::read_u32(crate::platform::rel(0x80C6_C198));
    descriptor[3] = platform::read_u32(crate::platform::rel(0x80C6_C19C));
    // observed 0x80C51738..0x80C51774: word 4 is `fctiwz` of the float at
    // 0x80C6C1A4 (50.0), not its bit pattern.
    descriptor[4] = platform::read_f32(crate::platform::rel(0x80C6_C1A4)) as i32 as u32;
    descriptor[5] = platform::read_u32(crate::platform::rel(0x80C6_C1A0));
    descriptor[6] = platform::read_u32(0x8037_7DC8);
    descriptor[7] = platform::read_u32(0x8037_7DCC);
    descriptor[8] = platform::read_u32(0x8037_7DD0);
    platform::call2(
        0x8010_3D40,
        handle,
        descriptor.as_mut_ptr() as u32,
    );
}

/// Countdown that latches its first value and returns `1` when it expires.
///
/// A `-1` halfword at `+0x2C` is replaced by `initial`. A positive value is
/// decremented and reports `0`; zero or negative reports `1` and resets the
/// halfword to `-1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c517b0`, address `0x80C517B0`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c517b0_FUN_80c517b0.c`.
///
/// # Arguments
/// * `this` - object with the `+0x2C` countdown.
/// * `initial` - first value, used only when the field is `-1`.
///
/// # Returns
/// `1` when the countdown has expired, otherwise `0`.
///
/// # Side effects
/// Updates the `+0x2C` halfword.
///
/// # Safety
/// `this + 0x2C` must be readable and writable.
///
/// # Confidence
/// high - the three branches and the sentinel are literal.
pub unsafe fn tick_countdown_80c517b0(this: usize, initial: u16) -> u32 {
    let camera = DWmKameckDemoCamera::at(this);
    if camera.unk_2c() == 0xFFFF {
        camera.set_unk_2c(initial);
    }
    let remaining = camera.unk_2c() as i16;
    if remaining > 0 {
        camera.set_unk_2c((remaining - 1) as u16);
        0
    } else {
        camera.set_unk_2c(0xFFFF);
        1
    }
}

/// Cancels the `+0x5C` timer when one is active.
///
/// A non-negative `+0x5C` word is passed to `0x801055D0` together with the
/// global at `0x8042A27C`, and the field is reset to `-1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c517f0`, address `0x80C517F0`, size 72 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c517f0_FUN_80c517f0.c`.
///
/// # Arguments
/// * `this` - object with the `+0x5C` timer.
///
/// # Side effects
/// One cancel call and one store.
///
/// # Safety
/// `this + 0x5C` must be readable and writable.
///
/// # Confidence
/// medium - the guard and store are literal; the exported call prints the
/// timer word but not the global argument, which is supplied from `0x8042A27C`.
pub unsafe fn cancel_timer_sound_80c517f0(this: usize) {
    let camera = DWmKameckDemoCamera::at(this);
    if camera.unk_5c() >= 0 {
        platform::call2(
            D_WM_SE_MANAGER_END_SOUND,
            platform::read_u32(0x8042_A27C),
            camera.unk_5c() as u32,
        );
        camera.set_unk_5c(-1);
    }
}

/// Populates one animated Kameck route row from a scene list selected by name.
///
/// The body looks `route_name` up on the current scene (global `0x8042A18C`),
/// counts the list nodes, and only acts when at least three nodes exist. It
/// allocates one `0x18`-byte object with `0x802B9210`, builds the route
/// animation with `0x80105FD0` (row scale from the float table `0x80C6C1A8`,
/// the point count minus two, and the word at `0x80C6C390`), and stores the
/// handle in the row slot at `owner + index * 4 + 0x0C`.
///
/// It then walks the same list a second time. Each node payload is read with
/// `0x801006E0`; the first node seeds the animation with `0x80106D10`, every
/// following node becomes an intermediate key through `0x80106280`, the last
/// node terminates the track with `0x80106D30`, and `0x801062B0` finalizes
/// the animation.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51520`, address `0x80C51520`, size 444 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51520_FUN_80c51520.c`.
///
/// # Arguments
/// * `owner` - route owner; the row handle lands at `owner + index * 4 + 0x0C`
///   (`+0x0C` for index 0 and `+0x10` for index 1, matching
///   [`build_kameck_route_entries_80c51460`]).
/// * `index` - row index; also selects the float at
///   `0x80C6C1A8 + index * 4`.
/// * `route_name` - name handle for the scene lookup `0x80100530`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates `0x18` bytes, creates one animation object, performs two scene
/// lookups, and calls `0x801006E0`, `0x80106D10`, `0x80106280`, `0x80106D30`
/// and `0x801062B0` once per list node.
///
/// # Safety
/// The scene global and `route_name` must be valid, the list nodes must be
/// readable at `+0x08` and `+0x60`, and `owner` must cover `+0x10`.
///
/// # Confidence
/// medium - the two loops, every store and every call address are literal.
/// The export's `undefined8 uVar7` is the value left in `r3:r4` by the
/// `__savegprlr_27` prologue thunk `0x802DCD74`, so it is really the incoming
/// `(owner, index)` pair; the recovery is confirmed by the `+0x0C` row slot
/// agreeing with [`build_kameck_route_entries_80c51460`]. The roles of `0x80105FD0` and of the four
/// animation-key callees are inferred from their position in the loop.
pub unsafe fn populate_route_row_80c51520(owner: usize, index: u32, route_name: u32) {
    // observed: 0x8042A18C holds the current scene object (the same global is
    // read by game::bases::place_anchor_at_spawn_point_8075ab00).
    let scene = platform::read_u32(0x8042_A18C);

    // Count the nodes of the list selected by `route_name`.
    let mut node = platform::call3(0x8010_0530, scene, route_name, 0) as usize;
    let mut count: i32 = 0;
    while node != 0 {
        count += 1;
        node = follow_relative(node, 0x60);
    }

    if count > 2 {
        // observed: 0x802B9210 is the default-heap `operator new(size)`.
        let memory = platform::call1(0x802B_9210, 0x18);

        // inferred: 0x80105FD0 builds the route animation from the per-row
        // scale, the fresh 0x18-byte block, the number of intermediate
        // points and the descriptor word at 0x80C6C390.
        let animation = if memory != 0 {
            call_f64_3(
                0x8010_5FD0,
                platform::read_f32(crate::platform::rel(TBL_80C6C1A8) + index as usize * 4) as f64,
                memory,
                (count - 2) as u32,
                platform::read_u32(crate::platform::rel(0x80C6_C390)),
            )
        } else {
            0
        };

        // The route row owns one handle per index; +0x0C is index 0 and +0x10
        // is index 1 (see build_kameck_route_entries_80c51460).
        let slot = owner + index as usize * 4;
        Rec80c51520Slot::at(slot).set_unk_c(animation);

        // Start the key track from the first node of the same list.
        let first = platform::call3(0x8010_0530, scene, route_name, 0) as usize;
        let mut scratch = crate::platform::GuestLocal::new( [0u32; 10]);
        platform::call3(
            DA_WM_MAP_GET_NODE_POS,
            scene,
            follow_relative(first, 0x08) as u32,
            scratch.as_mut_ptr() as u32,
        );
        platform::call2(
            0x8010_6D10,
            Rec80c51520Slot::at(slot).unk_c(),
            scratch.as_mut_ptr() as u32,
        );

        // Every further node appends one key; the final node terminates it.
        let mut node = follow_relative(first, 0x60);
        let mut frame: i32 = 0;
        while node != 0 {
            platform::call3(
                DA_WM_MAP_GET_NODE_POS,
                scene,
                follow_relative(node, 0x08) as u32,
                scratch.as_mut_ptr() as u32,
            );
            if follow_relative(node, 0x60) == 0 {
                platform::call2(
                    0x8010_6D30,
                    Rec80c51520Slot::at(slot).unk_c(),
                    scratch.as_mut_ptr() as u32,
                );
            } else {
                platform::call3(
                    0x8010_6280,
                    Rec80c51520Slot::at(slot).unk_c(),
                    frame as u32,
                    scratch.as_mut_ptr() as u32,
                );
                frame += 1;
            }
            node = follow_relative(node, 0x60);
        }

        platform::call1(0x8010_62B0, Rec80c51520Slot::at(slot).unk_c());
    }
}

/// Tail-branches to the Kameck route builder [`build_kameck_route_entries_80c51460`].
///
/// The REL exports this address as a four-byte thunk, so it is kept as its own
/// symbol even though the body is a single branch. Ghidra inlined the whole
/// target into the export, which is why the C evidence repeats the two-row
/// loop.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `thunk_FUN_80c51460`, address `0x80C51450`, size 4 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51450_thunk_FUN_80c51460.c`.
///
/// # Arguments
/// * `this` - route owner forwarded unchanged to [`build_kameck_route_entries_80c51460`].
///
/// # Side effects
/// Identical to [`build_kameck_route_entries_80c51460`].
///
/// # Safety
/// Same requirements as [`build_kameck_route_entries_80c51460`].
///
/// # Confidence
/// high - the four-byte body can only be a branch to the following function.
pub unsafe fn forward_80c51450(this: usize) {
    build_kameck_route_entries_80c51460(this);
}

/// Reloads one `+0x14` slot word and tail-calls `main.dol`'s `0x80103DB0` with
/// it and the sentinel `-1`.
///
/// `// observed:` the raw REL text is exactly five instructions: `rlwinm
/// r0,r4,2,0,29`, `li r4,-1`, `add r3,r3,r0`, `lwz r3,0x14(r3)` and
/// `b 0x80103DB0`. The first scales the index by four, the third adds it to the
/// incoming object pointer, and the fourth loads the word at
/// `this + 4*index + 0x14`. The second overwrites the index register with
/// `-1`, so the callee receives `(slot_word, -1)`.
///
/// `// inferred:` the `+0x0C`/`+0x14` word pairs are two-slot arrays of heap
/// objects: the destructor [`destroy_kameck_route_entries_80c50b10`] releases both slots, the second
/// through vtable slot `+8`. The unlisted state-enter routine at `0x80C50BE0`
/// is the only caller: it invokes this body with index `0` and then writes
/// `+0x24 = 13`, `+0x2C = -1` and `+0x30 = 0.0f` on the same object.
///
/// # Original
/// - Ghidra: `FUN_80c512f0` at `0x80C512F0` (20 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c512f0_FUN_80c512f0.c`
///
/// # Arguments
/// * `this` - owner of the two-slot `+0x14` array.
/// * `index` - slot number; the only call site uses `0`.
///
/// # Returns
/// The callee's `r3`, forwarded unchanged. The only call site ignores it and
/// overwrites `r3` immediately.
///
/// # Side effects
/// Whatever `0x80103DB0` does with the slot word and the `-1` flag; the thunk
/// itself writes no memory.
///
/// # Safety
/// `this + 4*index + 0x14` must be readable, and the callee's own preconditions
/// must hold for the loaded word.
///
/// # Confidence
/// medium - the five instructions and the `-1` argument are literal in the raw
/// text, but `0x80103DB0` is one of the two `main.dol` addresses inside the gap
/// between `FUN_80103d90` and `FUN_80103e20` that have no recovered body, so
/// the meaning of both arguments is inferred from its call site only.
pub unsafe fn copy_last_route_transform_record_of_slot_80c512f0(this: usize, index: u32) -> u32 {
    // observed: rlwinm r0,r4,2,0,29 ; add r3,r3,r0
    let slot = this + index as usize * 4;
    // observed: lwz r3,0x14(r3)
    let word = Rec80c512f0Slot::at(slot).unk_14();
    // observed: li r4,-1 ; b 0x80103DB0
    platform::call2(0x8010_3DB0, word, 0xFFFF_FFFF)
}

/// Samples a route object at `t = 0.0f` into a caller-supplied three-float
/// vector.
///
/// `// observed:` six instructions: `rlwinm r0,r5,2,0,29`, `lis r5,0x80C6`,
/// `add r4,r4,r0`, `lfs f1,-0x6D60(r5)`, `lwz r4,0xC(r4)` and
/// `b 0x80106B40`. The `lis`/`lfs` pair is a relocated load of the constant at
/// [`ROUTE_SAMPLE_START`] (`0.0f`); the index scales the second argument and
/// the `lwz` picks the route word at `owner + 4*index + 0x0C`. `r3` (the output
/// vector) is never written by this body: the caller at `0x80C50C8C` sets it
/// to its own stack buffer just before the branch, and `r5` ends up holding
/// only the literal-pool base of the float load.
///
/// The tail target `0x80106B40` is the `main.dol` route sampler. Its export
/// takes `(double t, undefined4 out, int *route)`, reads `route[2]` as a
/// segment count and `*route` as the segment table, and forwards to `0x80106620`,
/// which writes three floats to `out`. The second call site of that helper, in
/// `d_basesNP` at `0x8076FEB4`, sets `f1`, `r3 = &local_18` and
/// `r4 = DAT_808327E0` before the branch; that proves the PowerPC EABI mapping
/// is `f1`/`r3`/`r4` - a single-precision first argument does not consume an
/// integer register - and that the route pointer is `r4`, not the `r5` that
/// this body reuses as its float base.
///
/// # Original
/// - Ghidra: `FUN_80c51430` at `0x80C51430` (24 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c51430_FUN_80c51430.c`
///
/// # Arguments
/// * `out` - `r3`, the three-float destination; inherited from the caller.
/// * `owner` - `r4`, object whose `+0x0C` slot array holds the route objects.
/// * `index` - `r5`, slot number; the only call site uses `0`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Side effects
/// Writes three floats to `out`, exactly as `0x80106B40`/`0x80106620` do.
///
/// # Safety
/// `out..out+12` must be writable, the route word must address a structure
/// whose `+0x00` word and `+0x08` count are readable, and its segment table
/// must be in range.
///
/// # Confidence
/// high - all six instructions decode from the raw text, the constant is a
/// relocation-backed load, and the callee's `(f1, r3, r4)` argument order is
/// proven by a second, Ghidra-decompiled call site in `d_basesNP`.
pub unsafe fn sample_route_start_point_80c51430(out: usize, owner: usize, index: u32) -> u32 {
    // observed: rlwinm r0,r5,2,0,29 ; add r4,r4,r0 ; lwz r4,0xC(r4)
    let route = WmWordCell::at(owner + Rec80c51430Owner::OFFSET_UNK_C + index as usize * 4).value();
    // observed: lis r5,0x80C6 ; lfs f1,-0x6D60(r5)
    let t = platform::read_f32(crate::platform::rel(ROUTE_SAMPLE_START)) as f64;
    // observed: b 0x80106B40 - (f1 = t, r3 = out, r4 = route)
    call_f64_2(D_WM_SPLINE_CALC_CURRENT_POINT, t, out as u32, route)
}
