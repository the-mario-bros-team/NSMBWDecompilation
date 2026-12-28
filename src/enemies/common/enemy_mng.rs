//! `dEnemyMng_c`: 12 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800A7890
// ---------------------------------------------------------------------------

/// Returns the `+0x27FC` field of the actor record for one id, or `0`.
///
/// The first argument (`r3`) is never read: the body only forwards `r4`
/// (`param_2`) to `0x8005F900` and tests the result before the single load.
///
/// # Original
/// - Ghidra: `FUN_800a7890` at `0x800A7890` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7890_FUN_800a7890.c`
/// - observed: `mr r3,r4; bl 0x8005f900; cmpi cr0,3,r3,0;
///   bc 12,2,0x800A78B4; lwz r3,0x27fc(r3); b 0x800A78B8;
///   0x800A78B4: li r3,0`
/// - observed: the only other instructions are the `stwu r1,-16` /
///   `mfspr`/`mtSpr` frame pair and the `blr` at `0x800A78C4`.
///
/// # Arguments
/// - `_first`: `r3`, unused by the original.
/// - `index`: `r4`, the actor id handed to `0x8005F900`.
///
/// # Returns
/// The word at `record + 0x27FC`, or `0` when the id does not resolve.
///
/// # Safety
/// A non-zero result of `0x8005F900` must be a readable 0x2800-byte actor.
///
/// # Confidence
/// high - five instructions plus the frame, every operand literal.
pub unsafe fn d_enemy_mng_get_no_get_item_timer(_first: usize, index: u32) -> u32 {
    let record = platform::call1(FN_8005F900_A224, index);
    if record == 0 {
        0
    } else {
        read_u32(record as usize + 0x27FC)
    }
}

// ---------------------------------------------------------------------------
// 0x800A74C0
// ---------------------------------------------------------------------------

/// Creates a bubble (actor `0xDD`), for a player or an item, at a three-float
/// position.
///
/// The position is copied into a stack triple. When `kind` is zero the first
/// two components come from `0.0f` constants (`0x8042C3C0`/`0x8042C3BC`);
/// otherwise the caller's `point` supplies them. In both cases the third
/// component ends as the constant `8000.0f` (`0x8042C3C8`): the `else` branch
/// stores `point[2]` at `0x800A7500` and the common path overwrites it at
/// `0x800A7504`, so the caller's z is dead.
///
/// The selector word handed to the spawner is
/// `((kind & 0xF) << 4) | (mode & 0xF)`: `rlwinm r4,r5,4,24,27` at
/// `0x800A7508` then `rlwimi r4,r6,0,28,31` at `0x800A7510`.
///
/// # Original
/// - Ghidra: `FUN_800a74c0` at `0x800A74C0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a74c0_FUN_800a74c0.c`
/// - observed: `FUN_80064610(0xdd,param_4 & 0xf | (param_3 & 0xf) << 4,
///   &local_18,0,0)` plus the two-branch copy.
/// - extent: `stwu r1,-0x20` at `0x800A74C0` through `bclr` at `0x800A7534` =
///   120 bytes, exactly the `functions.tsv` size.
/// - correction: the export's `local_14 = local_18` hides the second `lfs` of
///   `0x800A74D8`; both words are `0.0f`, so the value is unchanged, but both
///   loads are kept here.
///
/// # Arguments
/// - `_context`: first register (`r3`), never read by the body.
/// - `point`: address of the caller's three-float position.
/// - `kind`: selects the fallback position (`0`) or the caller's `point`.
/// - `mode`: low nibble of the spawner selector.
///
/// # Side effects
/// One `0x80064610` spawn call (the stack triple is the third argument).
///
/// # Safety
/// `point` must be readable for twelve bytes when `kind != 0`.
///
/// # Confidence
/// high - the branch split, the two selector shifts, the fixed `8000.0f` and the
/// five call arguments are all literal.
pub unsafe fn d_enemy_mng_create_revival_ballon(_context: u32, point: usize, kind: u32, mode: u32) {
    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut local = crate::platform::GuestLocal::at_frame(8, [0.0f32; 3]);
    if kind == 0 {
        local[0] = read_f32(W224B_F_ZERO_6CC0);
        local[1] = read_f32(W224B_F_ZERO_6CC0);
    } else {
        local[0] = read_f32(point);
        local[1] = read_f32(point + 4);
    }
    local[2] = read_f32(W224B_F_8000);
    platform::call5(
        STAGE_EFFECT_SPAWN,
        0xDD,
        ((kind & 0xF) << 4) | (mode & 0xF),
        local.as_mut_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800A7550
// ---------------------------------------------------------------------------

/// Tail-calls `0x800A7560` after sign-extending its fifth argument.
///
/// The whole body is `extsb r7,r7` (`0x800A7550`) followed by
/// `b 0x800A7560` (`0x800A7554`), so the byte-valued fifth parameter reaches
/// the worker as a full-width signed word and the worker's own return value is
/// handed back unchanged.
///
/// # Original
/// - Ghidra: `FUN_800a7550` at `0x800A7550` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7550_FUN_800a7550.c`
/// - observed: `FUN_800a7560();` (Ghidra models the jump as a call and drops
///   the `extsb`).
/// - extent: two instructions, `0x800A7550..0x800A7558`; there is **no**
///   `blr`, the extent is a tail jump and `0x800A7558`/`0x800A755C` are
///   `0x00000000` padding, so 8 bytes matches the `functions.tsv` size.
/// - correction: the export omits the `extsb r7,r7`; it is reproduced here
///   because `0x800A7560` tests that argument for `-1` and falls back to `15`.
///
/// # Arguments
/// - `a`..`d`: `r3`-`r6`, forwarded unchanged.
/// - `mode`: `r7`, narrowed to a signed byte before forwarding.
/// - `style`: `r8`, forwarded unchanged.
///
/// # Returns
/// Whatever `0x800A7560` leaves in `r3`.
///
/// # Side effects
/// All of `0x800A7560`'s.
///
/// # Safety
/// `0x800A7560` must be callable with this argument list.
///
/// # Confidence
/// high - two instructions, both decoded literally.
pub unsafe fn d_enemy_mng_sanbo_eat_create_yoshi_egg(a: u32, b: u32, c: u32, d: u32, mode: u32, style: u32) -> u32 {
    platform::call6(
        W224B_FN_800A7560,
        a,
        b,
        c,
        d,
        (mode as u8 as i8) as i32 as u32,
        style,
    )
}

// ---------------------------------------------------------------------------
// 0x800A7860
// ---------------------------------------------------------------------------

/// Runs the player-side update when the player-slot lookup succeeds.
///
/// `0x8005F900` is called with the second argument (`mr r3,r4` at
/// `0x800A7868`); only when it returns a non-zero player object is
/// `0x801474B0` called, with that object still in `r3`.
///
/// # Original
/// - Ghidra: `FUN_800a7860` at `0x800A7860` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7860_FUN_800a7860.c`
/// - observed: `iVar1 = FUN_8005f900(param_2); if (iVar1 != 0) {
///   FUN_801474b0(); }`.
/// - extent: `stwu r1,-0x10` at `0x800A7860` through `bclr` at `0x800A788C` =
///   44 bytes; the `functions.tsv` size is 48, the extra four bytes being the
///   `0x00000000` padding before `0x800A7890`.
///
/// # Arguments
/// - `_context`: first register (`r3`), overwritten by `mr r3,r4`.
/// - `slot`: player index passed to `0x8005F900`.
///
/// # Side effects
/// One lookup and, on success, one `0x801474B0` update.
///
/// # Safety
/// The referenced player must be live; `0x801474B0` expects a player object in
/// `r3`.
///
/// # Confidence
/// high - both calls and the guard are literal.
pub unsafe fn d_enemy_mng_set_no_get_item_timer(_context: u32, slot: u32) {
    let player = platform::call1(W224B_PLAYER_AT, slot);
    if player != 0 {
        platform::call1(W224B_FN_801474B0, player);
    }
}

// ---------------------------------------------------------------------------
// 0x800A7540
// ---------------------------------------------------------------------------

/// Queues one screen entry, defaulting the variant word to zero.
///
/// The raw words are `extsb r7,r7` (`0x7CE70774`), `li r8,0` (`0x39000000`)
/// and `b 0x800A7560` (`0x48000018`): the caller's fifth argument is narrowed
/// to a signed byte and a sixth argument of `0` is supplied, then the body
/// tail-branches into [`d_enemy_mng_common_create_yoshi_egg`]. Nothing is saved and nothing returns, so
/// the thunk is a one-call wrapper and not a separate queue step.
///
/// # Original
/// - Ghidra: `FUN_800a7540` at `0x800A7540` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7540_FUN_800a7540.c`
/// - observed: `FUN_800a7560();` with no arguments - the export loses the three
///   setup instructions, which is why the raw words were read from the image.
/// - extent: no prologue; the unconditional `b` at `0x800A7548` ends the body
///   at `0x800A754C`, exactly the `functions.tsv` size of 12 (the four bytes at
///   `0x800A754C` are padding before the 8-byte `0x800A7550` twin).
///
/// # Arguments
/// - `owner`: display owner (the `r13-0x5770` global at the one call site).
/// - `position`: three-float source vector.
/// - `player`: player index, low nibble of the owner record's `+4` word.
/// - `mirror`: mirror flag, selects the `4.0f`/`0.0f` x offset.
/// - `route`: signed route/category byte (`+0x38D` at the one call site).
///
/// # Side effects
/// Those of [`d_enemy_mng_common_create_yoshi_egg`]: one queued effect and one position-mapped copy.
///
/// # Safety
/// `position` must point at three readable floats and `owner` must be the live
/// display owner; see [`d_enemy_mng_common_create_yoshi_egg`].
///
/// # Confidence
/// high - the three instruction words were read from `work/dol/main.elf` and
/// the argument layout matches the one existing caller
/// (`0x80150540`, which passes owner, vector, player, mirror, route in
/// `r3..r7`).
pub unsafe fn d_enemy_mng_create_yoshi_egg(
    owner: u32,
    position: *const f32,
    player: u32,
    mirror: u32,
    route: i32,
) {
    crate::platform::in_frame(0x800A_7560, || d_enemy_mng_common_create_yoshi_egg(owner, position, player, mirror, (route as i8) as i32, 0));
}

// ---------------------------------------------------------------------------
// 0x800A7560
// ---------------------------------------------------------------------------

/// Builds the queue record for one screen entry and submits it twice.
///
/// The sequence is literal:
///
/// 1. the caller's fifth argument is sign-extended from its low byte and a
///    `-1` is replaced by `15` (the `extsb`/`cmpi`/`li r30,15` triple);
/// 2. the three-float source is copied into a stack vector whose x is biased by
///    the two-entry mirror table (`4.0f` for an odd mirror, `0.0f` otherwise);
/// 3. the stack pair at `r1+8` is filled by `0x8006A4B0` (scene wrap plus
///    scale) and posted to the effect manager as id `0x25D`;
/// 4. the packed parameter word `variant << 16 | category << 20 |
///    table[player] | mirror << 4 | 0x1000` is handed to `0x80064610` with the
///    *unwrapped* vector, id `0x14A`.
///
/// The two consumers therefore see different vectors: the effect poster gets
/// the mapped pair, the stage-effect submitter the raw triple.
///
/// # Original
/// - Ghidra: `FUN_800a7560` at `0x800A7560` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7560_FUN_800a7560.c`
/// - observed: `if (param_5 == -1) { param_5 = '\x0f'; }`,
///   `local_30 = *extraout_r4 + *(float *)(unaff_r2 + -0x6cb0 + (param_4 & 1) * 4);`,
///   `local_2c = extraout_r4[1];`, `local_28 = extraout_r4[2];`,
///   `FUN_8006a4b0(auStack_38,&local_30);`,
///   `FUN_80198c30(uVar1,0x25d,auStack_38,0);` and the five-term
///   `FUN_80064610(0x14a, ...)` argument.
/// - correction: the export prints the source vector as `extraout_r4` (the
///   argument it dropped after `0x802DCD74`); the raw listing shows it is `r4`
///   throughout (`lfs r3,0x0(r4)` / `lfs r1,0x8(r4)` / `lfs r2,0x4(r4)` at
///   `0x800A759C..0x800A75AC`).
/// - extent: `stwu` at `0x800A7560` through `bclr 20,0` at `0x800A7638` = 220
///   bytes, exactly the `functions.tsv` size; the four bytes at `0x800A763C`
///   are padding before the next entry at `0x800A7640`.
///
/// # Arguments
/// - `owner`: display owner, stored as `r13-0x5770` by the one call site.
/// - `position`: three-float source vector.
/// - `player`: index into the `0x802F0888` per-player word table.
/// - `mirror`: only bit 0 is used, for both the float offset and the `<< 4`
///   term.
/// - `route`: route/category byte; `-1` means `15`.
/// - `variant`: shifted into bits 16..31 of the parameter word.
///
/// # Side effects
/// Writes an 8-byte pair to the stack, calls `0x8006A4B0`, posts effect `0x25D`
/// through `0x80198C30` and effect `0x14A` through `0x80064610`.
///
/// # Safety
/// `position` must point at three readable floats; `owner` must be a live
/// display owner whose effect table accepts id `0x25D`.
///
/// # Confidence
/// high - every instruction of the 220-byte body was read from
/// `work/dol/main.elf`; the `r2` constants were read from the image
/// (`4.0f`/`0.0f` pair, `0x802F0888[0..3] = 0/3/1/2`) and the one caller
/// (`0x80150540`) confirms the five live arguments.
pub unsafe fn d_enemy_mng_common_create_yoshi_egg(
    owner: u32,
    position: *const f32,
    player: u32,
    mirror: u32,
    route: i32,
    variant: i32,
) {
    // observed: `extsb r0,r7` / `cmpi cr0,0,r0,-1` / `li r30,15`
    // (`0x800A7574..0x800A7590`).
    let signed_route = (route as i8) as i32;
    let category = if signed_route == -1 { 15 } else { signed_route };

    let mut mapped = crate::platform::GuestLocal::new([0u8; 8]);
    // observed: `r1 + 0x10`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut vector = crate::platform::GuestLocal::at_frame(0x10, [0.0f32; 3]);
    // observed: `rlwinm r0,r6,2,29,29` / `lfsx f0,r5,r0` / `fadds f0,f3,f0`
    // (`0x800A7594..0x800A75B0`).
    vector[0] = platform::read_f32(position as usize) + read_f32(W224_F_MIRROR_OFFSET_C + ((mirror & 1) as usize) * 4);
    vector[1] = platform::read_f32(position as usize + (1) * 4);
    vector[2] = platform::read_f32(position as usize + (2) * 4);

    // observed: `addi r3,r1,8` / `addi r4,r1,16` / `bl 0x8006A4B0`
    // (`0x800A75A0`/`0x800A75B8`/`0x800A75C8`).
    let manager = read_u32(W23_G_EFFECT_MANAGER);
    platform::call2(
        FN_8006A4B0_C,
        mapped.as_mut_ptr() as u32,
        vector.as_ptr() as u32,
    );
    // observed: `lwz r31,0xffffa6e0(r13)` (0x80429D60) then
    // `FUN_80198c30(r31, 0x25d, r1+8, 0)` (`0x800A75BC..0x800A75DC`).
    call4(
        FN_80198C30_C,
        manager,
        0x25D,
        mapped.as_ptr() as u32,
        0,
    );

    // observed: `lis/addi 0x802F0888`, `rlwinm r4,r27,2,0,29`, `lwzx`,
    // `rlwinm r6,r5,20,0,11`, `rlwinm r7,r29,16,0,15`,
    // `rlwinm r0,r28,4,0,27`, `ori r0,r0,0x1000` and the three `or`s at
    // `0x800A75E0..0x800A761C`.
    let table = read_u32(W224_PLAYER_SOUND_TABLE_C + ((player << 2) & 0xFFFF_FFFC) as usize);
    let word = (((variant as u32) << 16) & 0xFFFF_0000)
        | (((category as u32) << 20) & 0xFFF0_0000)
        | table
        | ((mirror << 4) & 0xFFFF_FFF0)
        | 0x1000;
    call5(
        FN_80064610_C,
        0x14A,
        word,
        vector.as_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800A7690
// ---------------------------------------------------------------------------

/// Submits a three-float position as kind `0x237`.
///
/// The stack block is `{position[0], position[1], 480.0f}`: the first two
/// components are copied straight out of the caller's pair and the third is the
/// `r2 - 0x6CA8` constant. The whole block is then handed to `0x80064610` as
/// `(0x237, 1, &block, 0, 0)`. The incoming `this` register is unused: `r3` is
/// overwritten with the literal `0x237` before the call.
///
/// # Original
/// - Ghidra: `FUN_800a7690` at `0x800A7690` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7690_FUN_800a7690.c`
/// - observed: `local_10 = *(undefined4 *)(unaff_r2 + -0x6ca8);`,
///   `local_14 = param_2[1];`, `local_18 = *param_2;` and
///   `FUN_80064610(0x237,1,&local_18,0,0);`.
/// - extent: `stwu r1,-0x20` at `0x800A7690` through `bclr` at `0x800A76D8` =
///   76 bytes, exactly the `functions.tsv` size.
/// - observed constants: `0x8042C3D8 = 480.0f` (`0x43F00000`).
///
/// # Arguments
/// - `_this`: value in `r3` at entry; dead, the kind literal replaces it.
/// - `position`: two readable `f32` components (`x`, `y`).
///
/// # Side effects
/// One `0x80064610` submission; nothing is written back to the caller.
///
/// # Safety
/// `position` must be readable for eight bytes and the `0x80064610` chain must
/// accept this kind.
///
/// # Confidence
/// high - the stack layout, the three stores and all five arguments are
/// literal.
pub unsafe fn d_enemy_mng_demo_ivy_create(_this: u32, position: usize) {
    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut block = crate::platform::GuestLocal::<[f32; 3]>::at_frame(8, [
        read_f32(position),
        read_f32(position + 4),
        read_f32(W224D_F_480),
    ]);
    platform::call5(
        FN_80064610_D,
        0x237,
        1,
        block.as_mut_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800A7BF0
// ---------------------------------------------------------------------------

/// Clears the `+0x154` state word.
///
/// # Original
/// - Ghidra: `FUN_800a7bf0` at `0x800A7BF0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7bf0_FUN_800a7bf0.c`
/// - observed: `*(undefined4 *)(param_1 + 0x154) = 0;`.
/// - extent: `li r0,0` / `stw r0,0x154(r3)` / `bclr` = 12 bytes with no
///   prologue, exactly the `functions.tsv` size.
///
/// # Arguments
/// - `this`: object whose `+0x154` word is cleared (the counter that
///   `0x800A7C00` increments and clamps at `8`).
///
/// # Safety
/// `this + 0x154` must be a writable word.
///
/// # Confidence
/// high - one store.
pub unsafe fn d_enemy_mng_clr_quake_combo_count(this: usize) {
    write_u32(this + 0x154, 0);
}

// ---------------------------------------------------------------------------
// 0x800A77A0
// ---------------------------------------------------------------------------

/// Submits one effect per unit in a batch.
///
/// For every unit `0..count` the body builds one spawn word from
/// `words[i]`, the per-unit mask table at `0x802F08A8`, the caller's
/// `layer << 16` byte, the caller's `flags`, the constant `0x800`, and a
/// per-unit-or-single-unit switch: a batch of exactly one unit uses
/// `bit << 31`, any other batch uses the second table at `0x802F0898`. The
/// word goes to the stage-effect spawner `0x80064610` as
/// `(0x3C, word, arg, 0, tail)`.
///
/// # Original
/// - Ghidra: `FUN_800a77a0` at `0x800A77A0` (192 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a77a0_FUN_800a77a0.c`
/// - observed: `FUN_802dcd60()` / `FUN_802dcdac()` are the `_savegpr_22` /
///   `_restgpr_22` compiler stubs (`stwu`/`addi r11`/`bl` then the mirrored
///   restore), so they have no Rust counterpart and are elided here.
/// - observed: `uVar1 = param_6 << 0x1f; if (param_5 != 1) uVar1 = *puVar3;`
///   and the word
///   `*param_3 | *puVar4 | (int)param_7 << 0x10 | param_4 | 0x800 | uVar1`.
/// - observed: the literal `li r3,0x3c` / `li r6,0` / `mr r5,r4` /
///   `mr r7,r10` argument setup for `FUN_80064610`, and the
///   `cmp cr0,r26,r24` / `bc 12,0` signed `i < count` loop.
/// - correction: Ghidra prints `extraout_r4` as the third spawn argument; the
///   disassembly shows `mr r5,r22`, i.e. the caller's second argument,
///   unchanged.
///
/// # Arguments
/// - `_unused`: incoming `r3`, never read by the body.
/// - `arg`: third argument of the spawn call (the caller's `r4`).
/// - `words`: address of the per-unit word array.
/// - `flags`: low word OR-ed into every spawn word.
/// - `count`: number of units (`i32`, signed bound).
/// - `bit`: `0`/`1`; shifted to bit 31 for a single-unit batch.
/// - `layer`: signed byte placed at bits `16..24`.
/// - `tail`: last argument of the spawn call (the caller's `r10`).
///
/// # Side effects
/// One spawn call per unit.
///
/// # Safety
/// `words + 4 * count` and both mask tables must be readable; the four masks
/// of each table must exist for `count > 4`.
///
/// # Confidence
/// high - the whole body is one loop with a literal word assembly and one call.
pub unsafe fn d_enemy_mng_multi_item_set(
    _unused: u32,
    arg: u32,
    words: usize,
    flags: u32,
    count: i32,
    bit: i32,
    layer: i8,
    tail: u32,
) {
    let layer_bits = (layer as i32 as u32) << 16;
    let single_bit = (bit as u32) << 31;
    let mut i = 0i32;
    while i < count {
        let offset = (i as usize) * 4;
        let mut word = read_u32(words + offset)
            | read_u32(W224_EFFECT_MASK_E + offset)
            | layer_bits
            | flags
            | 0x800;
        word |= if count == 1 {
            single_bit
        } else {
            read_u32(W224_EFFECT_SINGLE_MASK_E + offset)
        };
        platform::call5(STAGE_EFFECT_SPAWN, 0x3C, word, arg, 0, tail);
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800A78D0
// ---------------------------------------------------------------------------

/// Scans the 32-slot id table and rejects a conflicting slot.
///
/// The record is two parallel arrays of 32 words: the slot values at
/// `+0x00..+0x7C` and the slot keys at `+0x80..+0xFC`. For every slot the
/// original tests three things in this order: the value is non-zero, the key
/// equals `param_2`, and the value differs from `param_3 + 1`. Exactly that
/// combination returns `0`; when no slot matches, the function falls out of
/// the eight `bdnz` iterations and returns `1`.
///
/// The conditional loads are the reason the key is only read after the value
/// test: `lwz r0,0x80(r3)` sits behind the `bc 12,2` of the zero test in every
/// one of the four unrolled arms.
///
/// # Original
/// - Ghidra: `FUN_800a78d0` at `0x800A78D0` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a78d0_FUN_800a78d0.c`
/// - observed: `param_3 = param_3 + 1;`, `iVar1 = 8;`, the four-arm block
///   `if (((*param_1 != 0) && (param_2 == param_1[0x20])) &&
///   (param_3 != *param_1))`, `param_1 = param_1 + 4;`, `iVar1 = iVar1 + -1;`,
///   `if (iVar1 == 0) return 1;` and `return 0;`.
/// - extent: no prologue; `li r0,8` at `0x800A78D0` through `bclr 20,0` at
///   `0x800A7990` = 196 bytes, exactly the `functions.tsv` size.
/// - correction: the export's `break` on the second arm is not an early loop
///   exit: the raw listing reaches the same `bclr 20,0` (`li r3,0` at
///   `0x800A7928`) that the other three arms use. The `addi r7,r7,3` at
///   `0x800A7984` increments a counter nothing reads and is not modelled.
///
/// # Arguments
/// - `this`: base of the 32-slot record (0x100 bytes).
/// - `key`: value matched against the key array at `+0x80`.
/// - `index`: the caller's slot index; the original compares `index + 1`.
///
/// # Returns
/// `1` when no slot conflicts, `0` on the first conflict.
///
/// # Safety
/// `this` must point at a readable 0x100-byte record.
///
/// # Confidence
/// high - the eight-iteration `bdnz`, the four unrolled arms and the
/// `index + 1` compare are all literal.
pub unsafe fn d_enemy_mng_search_magkiller_line_check(this: usize, key: u32, index: u32) -> u32 {
    let wanted = index.wrapping_add(1);
    for group in 0..8usize {
        let base = this + group * 0x10;
        for arm in 0..4usize {
            let value = read_u32(base + arm * 4);
            if value != 0 && key == read_u32(base + 0x80 + arm * 4) && wanted != value {
                return 0;
            }
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800A7C00
// ---------------------------------------------------------------------------

/// Advances the owner's event-slot counter and fires the player notification on
/// the eighth slot.
///
/// The counter at `+0x154` is pre-incremented and stored before the compare, so
/// the notification sees the new value. `0x800CE8C0` is the player-stat
/// notification helper and receives the record behind `r13-0x56D0`. The tail
/// clamps the counter at `8`, which matters only if a caller had already pushed
/// it past the limit.
///
/// # Original
/// - Ghidra: `FUN_800a7c00` at `0x800A7C00` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7c00_FUN_800a7c00.c`
/// - observed: `iVar1 = *(int *)(param_1 + 0x154) + 1;`,
///   `*(int *)(param_1 + 0x154) = iVar1;`, `if (iVar1 == 8)`,
///   `FUN_800ce8c0(*(undefined4 *)(unaff_r13 + -0x56d0));`,
///   `if (8 < *(int *)(param_1 + 0x154))` and
///   `*(undefined4 *)(param_1 + 0x154) = 8;`.
/// - extent: `stwu r1,-0x10` at `0x800A7C00` through `bclr 20,0` at
///   `0x800A7C54` = 88 bytes, exactly the `functions.tsv` size.
///
/// # Arguments
/// - `this`: owner record; `+0x154` is the `s32` event slot.
///
/// # Side effects
/// One counter update, at most one clamp and one player-stat notification.
///
/// # Safety
/// `this` must be writable at `+0x154` and `r13-0x56D0` must hold a live
/// player-stat record.
///
/// # Confidence
/// high - the pre-increment, the literal `8` at both compares and the
/// `r13-0x56D0` load are literal.
pub unsafe fn d_enemy_mng_inc_quake_combo_count(this: usize) {
    let next = read_i32(this + 0x154).wrapping_add(1);
    write_u32(this + 0x154, next as u32);
    if next == 8 {
        platform::call1(W223C_PLAYER_NOTIFY, read_u32(W48_G_PLAYER_STATS));
    }
    if read_i32(this + 0x154) > 8 {
        write_u32(this + 0x154, 8);
    }
}

// ---------------------------------------------------------------------------
// 0x800A7C60
// ---------------------------------------------------------------------------

/// Seeds the event-id table once, then queues event `0x19D + slot` with a
/// position record.
///
/// The nine ids are written into `0x80357FD0..0x80357FF0` only while the
/// `r13-0x576C` guard byte is zero; the guard is set as part of the same block.
/// The submission is skipped entirely for `slot >= 7`, which is why only the
/// first seven of the nine ids are reachable through this entry point.
///
/// The source block is not read directly: `0x8006A4B0` builds the 16-byte
/// record at `r1+8` from the caller's pointer, and that record is the third
/// argument of `0x80197F00`.
///
/// # Original
/// - Ghidra: `FUN_800a7c60` at `0x800A7C60` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7c60_FUN_800a7c60.c`
/// - observed: `if (*(char *)(unaff_r13 + -0x576c) == '\0')`, the nine stores
///   `DAT_80357fd0 = 0x19d;` .. `DAT_80357ff0 = 0x1a3;`,
///   `*(undefined1 *)(unaff_r13 + -0x576c) = 1;`, `if (param_2 < 7)`,
///   `uVar1 = *(undefined4 *)(unaff_r13 + -0x5924);`,
///   `FUN_8006a4b0(auStack_18,param_3);` and
///   `FUN_80197f00(uVar1,(&DAT_80357fd0)[param_2],auStack_18,0);`.
/// - extent: `stwu r1,-0x20` at `0x800A7C60` through `bclr 20,0` at
///   `0x800A7D20` = 196 bytes, exactly the `functions.tsv` size.
/// - correction: `param_1` (`r3`) is never read. The guard load at
///   `0x800A7C78` is `lbz`, so the byte is unsigned; the export's `char` is
///   only its signed spelling.
///
/// # Arguments
/// - `_this`: unused; the original never reads `r3`.
/// - `slot`: event slot, `0..=6` for a submission.
/// - `position`: pointer to the three-float source block read by `0x8006A4B0`.
///
/// # Side effects
/// A one-time nine-word table seed and, for `slot < 7`, one record build plus
/// one event submission.
///
/// # Safety
/// `position` must be readable through the fields `0x8006A4B0` samples and
/// `r13-0x5924` must hold a live event manager.
///
/// # Confidence
/// high - the guard byte, the nine literal ids, the `< 7` bound and the two
/// call argument lists are literal.
pub unsafe fn d_enemy_mng_breakdown_se(_this: usize, slot: u32, position: u32) {
    if read_u8(W224_EVENT_IDS_READY_F) == 0 {
        write_u32(W224_EVENT_IDS_F, 0x19D);
        crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).set_word_4(0x19E);
        crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).set_word_8(0x19F);
        crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).set_word_c(0x1A0);
        crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).set_word_10(0x1A1);
        crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).set_word_14(0x1A2);
        crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).set_word_18(0x1A3);
        crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).set_word_1c(0x1A3);
        crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).set_word_20(0x1A3);
        write_u8(W224_EVENT_IDS_READY_F, 1);
    }
    if slot < 7 {
        let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
        platform::call2(FN_8006A4B0_F, record.as_mut_ptr() as u32, position);
        platform::call4(
            FN_80197F00_F,
            read_u32(W69_G_EVENT_MANAGER),
            crate::game::layouts::AgTblW224EventIdsF::at(W224_EVENT_IDS_F).item_0(slot as usize),
            record.as_mut_ptr() as u32,
            0,
        );
    }
}
