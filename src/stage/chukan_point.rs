//! `daChukanPoint_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Selects the flag-pole actor's animation set from the interface tag.
///
/// Queries the tag `0x80829F18` through the `+0x394` interface; when present it
/// selects `0x80829F58`, otherwise `0x80829ED8`, and hands the choice to the
/// interface's virtual `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_806751f0` at `0x806751f0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806751f0_FUN_806751f0.c`
///
/// # Arguments
/// * `this` - live flag-pole actor.
/// * `_player` - second call-site argument; the export never reads it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the player-interface virtuals `+0x28`, `+0x14` and `+0x18`.
///
/// # Safety
/// The `+0x394` interface must be live.
///
/// # Confidence
/// medium - the tag addresses and branch direction are literal; the tag
/// meanings are inferred from the flag-pole names at the call sites.
pub unsafe fn fn_806751f0(this: usize, _player: usize) {
    let interface = platform::read_u32(this + 0x394) as usize;
    let target = abi_call1!(
        platform::read_u32(interface + 0x28) as usize,
        this + 0x394
    ) as usize;
    let target_vtable = platform::read_u32(target) as usize;
    let selected: u32 = if abi_call2!(
        platform::read_u32(target_vtable + 0x14) as usize,
        target,
        crate::platform::rel(0x8082_9F18u32)
    ) != 0
    {
        crate::platform::rel(0x8082_9F58)
    } else {
        crate::platform::rel(0x8082_9ED8)
    };
    let interface = platform::read_u32(this + 0x394) as usize;
    abi_call2!(
        platform::read_u32(interface + 0x18) as usize,
        this + 0x394,
        selected
    );
}

/// Begins the flag-capture animation for one player.
///
/// Reads the player slot byte from the player's `+0x6C` accessor, arms the
/// `+0x4D4` timer with `0x1E`, seeds the `+0x46C` clip from the player's
/// `+0x14D4` value, records the capture in the global player manager, spawns
/// the visual with `0x800B1100` and forwards the capture flags to `0x8008EF30`.
///
/// # Original
/// - Ghidra: `FUN_806752a0` at `0x806752a0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806752a0_FUN_806752a0.c`
///
/// # Arguments
/// * `this` - live flag-pole actor.
/// * `player` - player object with the slot accessor at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4D4`, `+0x46C` and the global player flag; calls
/// `0x80060090`/`0x80056CF0`/`0x800B1100`/`0x8008EF30`.
///
/// # Safety
/// Both actors and the global player manager must be live.
///
/// # Confidence
/// medium - every call and store is literal; the byte-to-float conversion is
/// Ghidra's `CONCAT44(0x43300000, ...)` widening.
pub unsafe fn fn_806752a0(this: usize, player: usize) {
    let vtable = platform::read_u32(player + 0x60) as usize;
    let slot_pointer = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
    // observed: the C reads the slot as a signed `char` and rejects negatives.
    let slot = platform::read_u8(slot_pointer) as i8 as i32;
    if slot < 0 {
        return;
    }

    crate::game::layouts::DaChukanPoint::at(this as usize).set_unk_4d4(0x1E);
    let handle = abi_call1!(0x8005_F900, slot as u32) as usize;
    let frame = platform::read_u32(handle + 0x14D4).wrapping_add(1) as f32;
    call_f32_u32x2(0x8016_6EF0, frame, (this + 0x46C) as u32, 0);

    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let other = call0_ret(0x8006_0090) as usize;
    if other != 0 && abi_call2!(0x8005_6CF0, other, 0xB6) == 0 {
        platform::write_u8(manager + 0x24, 1);
    }

    call_f32x2_u32x3(
        0x800B_1100,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        platform::read_u32(0x8042_9F30),
        platform::read_u8(0x8042_A1C8 + 0x120E) as u32,
        (slot as u32).wrapping_add(1) & 0xFFFF,
    );

    let flags = platform::read_u32(this + 4);
    abi_call5!(
        0x8008_EF30,
        platform::read_u32(0x8042_9F7C) + 8,
        flags & 1,
        (flags >> 0x10) & 0xFF,
        slot as u32,
        (flags >> 4) & 1
    );
}

/// Runs the flag-capture sequence when a player touches the flag pole.
///
/// Checks the player state (`+0x38C` must be `1` or `2`) and whether the actor
/// already owns the `0x80829ED8`/`0x80829F58` tags. It then spawns the capture
/// (`0x80675620`), updates the actor (`0x806752A0`), plays
/// `Wm_ob_flagget`, sets the global captured flag, and refreshes the animation
/// selection with [`fn_806751f0`].
///
/// # Original
/// - Ghidra: `FUN_806753b0` at `0x806753b0` (616 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806753b0_FUN_806753b0.c`
///
/// # Arguments
/// * `event` - event wrapper whose `+0x04` word is the flag-pole actor.
/// * `other` - event wrapper whose `+0x04` word is the touching player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns the `Wm_ob_flagget` effect, plays sound `0xAC`, sets the global
/// `0x80429DD0 + 0x90124` flag and calls five helper routines.
///
/// # Safety
/// Both wrappers and their `+0x04` actors must be live; the vtable slots used
/// here must be valid.
///
/// # Confidence
/// medium - the guards, tags and stores are literal; two arguments dropped by
/// Ghidra (`0x8005F900`) are restored from the surrounding slot byte.
pub unsafe fn fn_806753b0(event: usize, other: usize) {
    let player = platform::read_u32(other + 4) as usize;
    let state = platform::read_u8(player + 0x38C);
    if state.wrapping_sub(1) >= 2 {
        return;
    }

    let actor = platform::read_u32(event + 4) as usize;

    let mut allowed = true;
    let interface = platform::read_u32(actor + 0x394) as usize;
    let target = abi_call1!(
        platform::read_u32(interface + 0x28) as usize,
        actor + 0x394
    ) as usize;
    let target_vtable = platform::read_u32(target) as usize;
    if abi_call2!(
        platform::read_u32(target_vtable + 0x14) as usize,
        target,
        crate::platform::rel(0x8082_9ED8u32)
    ) == 0
    {
        let interface = platform::read_u32(actor + 0x394) as usize;
        let target = abi_call1!(
            platform::read_u32(interface + 0x28) as usize,
            actor + 0x394
        ) as usize;
        let target_vtable = platform::read_u32(target) as usize;
        if abi_call2!(
            platform::read_u32(target_vtable + 0x14) as usize,
            target,
            crate::platform::rel(0x8082_9F58u32)
        ) == 0
        {
            allowed = false;
        }
    }
    if allowed {
        return;
    }

    let vtable = platform::read_u32(player + 0x60) as usize;
    let slot_pointer = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
    let player_slot = platform::read_u8(slot_pointer);
    if player_slot == 0xFF {
        return;
    }
    let vtable = platform::read_u32(player + 0x60) as usize;
    if abi_call1!(platform::read_u32(vtable + 0xE0) as usize, player) != 0 {
        return;
    }
    let actor_vtable = platform::read_u32(actor + 0x60) as usize;
    let actor_slot = abi_call1!(
        platform::read_u32(actor_vtable + 0x6C) as usize,
        actor
    ) as usize;
    if platform::read_u8(actor_slot) != 0xFF {
        return;
    }

    if platform::read_u8(player + 0x38C) == 1 {
        if abi_call2!(0x8005_6CF0, player, 0x45) != 0 {
            return;
        }
        abi_call2!(crate::platform::rel(0x8067_5620), actor, player);
    } else if platform::read_u8(player + 0x38C) == 2 {
        let rider = abi_call1!(0x8014_E9B0, player) as usize;
        if rider != 0 {
            let rider_vtable = platform::read_u32(rider + 0x60) as usize;
            if abi_call1!(platform::read_u32(rider_vtable + 0xE0) as usize, rider) != 0 {
                return;
            }
        }
        let vtable = platform::read_u32(player + 0x60) as usize;
        let slot_pointer =
            abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
        if platform::read_u8(slot_pointer) < 4 {
            // inferred: Ghidra prints `func_0x8005f900()` without the slot
            // argument that the neighbouring callers pass.
            let captured = abi_call1!(0x8005_F900, platform::read_u8(slot_pointer) as u32);
            abi_call2!(crate::platform::rel(0x8067_5620), actor, captured);
        }
    }

    if player_slot < 4 {
        abi_call6!(
            0x800D_8B00,
            platform::read_u32(0x8042_A008),
            (player_slot as i8 as i32) as u32,
            6,
            2,
            0,
            0
        );
    }
    fn_806752a0(actor, player);
    let vtable = platform::read_u32(player + 0x60) as usize;
    abi_call1!(platform::read_u32(vtable + 0x41C) as usize, player);
    platform::write_u8(actor + 0x38D, player_slot);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_B0D4u32),
        0,
        actor + 0x4C8,
        0,
        0
    );
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0xAC, 1);
    let global = platform::read_u32(0x8042_9DD0) as usize;
    platform::write_u8(global + 0x90124, 1);
    fn_806751f0(actor, player);
}

/// Switches the touched player onto the flag-pole capture pose.
///
/// Runs only while the low byte of the player's `+0x1090` word is clear. It sets
/// the player's controller slot to `1` (`0x80145AC0`), refreshes the player
/// (`0x801474D0`), reads the player's slot id through the `+0x60` vtable slot
/// `+0x6C`, and forwards `(manager, slot, 0, 0, 0)` to `0x800D8D30` with the
/// manager word at `0x8042A008`.
///
/// # Original
/// - Ghidra: `FUN_80675620` at `0x80675620` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675620_FUN_80675620.c`
///
/// # Arguments
/// * `_actor` - flag-pole actor; unused by the export.
/// * `player` - captured player; capture flag `+0x1090`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the player's controller slot, runs the player refresh and emits the
/// `0x800D8D30` event for the player slot.
///
/// # Safety
/// `player` must be live and `player + 0x60` must hold a valid vtable.
///
/// # Confidence
/// medium - every call and the guard are literal; the role of `+0x1090` and of
/// `0x800D8D30` is `// inferred:` from the flag-capture caller
/// [`fn_806753b0`].
pub unsafe fn fn_80675620(_actor: usize, player: usize) {
    if (platform::read_u32(player + 0x1090) & 0xFF) != 0 {
        return;
    }
    abi_call2!(0x8014_5AC0, player, 1);
    abi_call1!(0x8014_74D0, player);
    let vtable = platform::read_u32(player + 0x60) as usize;
    let slot_pointer = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
    // observed: the export dereferences the accessor result as a signed `char`.
    let slot = platform::read_u8(slot_pointer) as i8 as i32;
    abi_call5!(
        0x800D_8D30,
        platform::read_u32(0x8042_A008),
        slot as u32,
        0,
        0,
        0
    );
}

/// Binds one named clip into the flag-pole actor's first animation block.
///
/// Looks the clip up with `0x8023A0B0` on the `+0x3EC` archive, installs it into
/// the `+0x430` material block over the `+0x3F0` model with `0x801651F0`, and
/// attaches the pair with the `f32` time argument through `0x80169F80`.
///
/// # Original
/// - Ghidra: `FUN_806756B0` at `0x806756B0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806756b0_FUN_806756b0.c`
///
/// # Arguments
/// * `this` - flag-pole actor; archive `+0x3EC`, model `+0x3F0`, block `+0x430`.
/// * `time` - frame time handed to `0x80169F80` (`f1` in the export).
/// * `name` - clip-name pointer resolved by `0x8023A0B0`.
/// * `flag` - fourth argument of `0x801651F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the clip and rewrites the `+0x430` binding.
///
/// # Safety
/// The archive, model and block must be live NW4R objects.
///
/// # Confidence
/// high - the four call arguments and the two object fields are literal.
pub unsafe fn fn_806756b0(this: usize, time: f32, name: usize, flag: u32) {
    let clip = abi_call2!(0x8023_A0B0, this + 0x3EC, name);
    let mut binding = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        this + 0x430,
        this + 0x3F0,
        binding.as_mut_ptr() as u32,
        flag
    );
    call_f32_u32x2(0x8016_9F80, time, (this + 0x3F0) as u32, (this + 0x430) as u32);
}

/// Binds one named pane into the flag-pole actor's second animation block.
///
/// Resolves the pane with `0x8023A270`, caches it at `+0x498`, installs it into
/// the `+0x49C` block over the `+0x3F0` model with `0x80167800`, and attaches
/// the pair with the constant at `0x807C924C` through `0x80169F80`.
///
/// # Original
/// - Ghidra: `FUN_80675720` at `0x80675720` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675720_FUN_80675720.c`
///
/// # Arguments
/// * `this` - flag-pole actor; archive `+0x3EC`, model `+0x3F0`, block `+0x49C`.
/// * `name` - pane-name pointer; the export never reads it, but every caller
///   passes the same name it gives [`fn_806756b0`], so it is `// inferred:` to
///   be the dropped argument of `0x8023A270`.
/// * `flag` - fifth argument of `0x80167800`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the pane word at `+0x498` and rewrites the `+0x49C` binding.
///
/// # Safety
/// The archive, model and block must be live NW4R objects.
///
/// # Confidence
/// medium - every field, constant and call is literal; only the dropped `name`
/// argument and the `+0x498` cache role are inferred.
pub unsafe fn fn_80675720(this: usize, name: usize, flag: u32) {
    // observed: the export prints `func_0x8023a270(param_1 + 0x3ec)` with one
    // argument although the neighbouring 0x8023A0B0 call takes the name.
    let pane = abi_call2!(0x8023_A270, this + 0x3EC, name);
    crate::game::layouts::DaChukanPoint::at(this as usize).set_unk_498(pane);
    let mut binding = crate::platform::GuestLocal::new( [pane]);
    abi_call5!(
        0x8016_7800,
        this + 0x49C,
        this + 0x3F0,
        binding.as_mut_ptr() as u32,
        0,
        flag
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_924C)),
        (this + 0x3F0) as u32,
        (this + 0x49C) as u32,
    );
}

/// Enters the flag-pole's plain eight-frame swing pose.
///
/// # Original
/// - Ghidra: `FUN_80675790` at `0x80675790` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675790_FUN_80675790.c`
///
/// # Arguments
/// * `this` - flag-pole actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806756b0`] and [`fn_80675720`] with the unnamed clip `0x807EAE68`.
///
/// # Safety
/// The actor's archive, model and animation blocks must be live.
///
/// # Confidence
/// high - the two calls are literal; `4503601774854152.0 - DAT_807C9270` is
/// Ghidra's signed-int-to-float bias for the literal `8.0`.
pub unsafe fn fn_80675790(this: usize) {
    fn_806756b0(this, 8.0, crate::platform::rel(0x807E_AE68), 0);
    fn_80675720(this, crate::platform::rel(0x807E_AE68), 0);
}

/// Advances the swing pose and hands the normalised time to both clip blocks.
///
/// Reads the current progress with `0x801680C0`, clamps the actor's `+0x4D8`
/// scale against the limit at `0x807C9278` with `0x8015F470`, then writes the
/// clamped value into `+0x430` (`0x801680E0`) and `+0x49C` (`0x80167B40`), and
/// advances both interface objects (`+0x1C` and `+0x14`).
///
/// # Original
/// - Ghidra: `FUN_80675820` at `0x80675820` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675820_FUN_80675820.c`
///
/// # Arguments
/// * `this` - flag-pole actor; scale `+0x4D8`, blocks `+0x430`/`+0x49C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the progress of both blocks and advances the two interfaces.
///
/// # Safety
/// Both blocks and the `+0x3F0` model must be live.
///
/// # Confidence
/// medium - the call chain is literal; the clamp direction and the `0x807C9278`
/// limit role are `// inferred:` from the two-argument float call.
pub unsafe fn fn_80675820(this: usize) {
    let progress = call_f32_1(0x8016_80C0, (this + 0x430) as u32);
    let mut clamped = crate::platform::GuestLocal::new( [progress]);
    call_f32x2_u32(
        0x8015_F470,
        crate::game::layouts::DaChukanPoint::at(this as usize).unk_4d8(),
        platform::read_f32(crate::platform::rel(0x807C_9278)),
        clamped.as_mut_ptr() as u32,
    );
    call_f32_u32(0x8016_80E0, clamped[0], (this + 0x430) as u32);
    call_f32_u32x2(0x8016_7B40, clamped[0], (this + 0x49C) as u32, 0);
    vmethod0(this + 0x3F0, 0x1C);
    vmethod0(this + 0x49C, 0x14);
}

/// Enters the four-frame swing pose used by the `swing` clip.
///
/// # Original
/// - Ghidra: `FUN_806758B0` at `0x806758B0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806758b0_FUN_806758b0.c`
///
/// # Arguments
/// * `this` - flag-pole actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806756b0`] with the `swing` name and time `4.0`, calls
/// [`fn_80675720`] with the same name and flag `1`, and resets both blocks to the
/// constant at `0x807C9248`.
///
/// # Safety
/// The actor's archive, model and animation blocks must be live.
///
/// # Confidence
/// high - both names, both constants and the flag are literal; the time is
/// `4503601774854148.0 - DAT_807C9270` = `4.0`.
pub unsafe fn fn_806758b0(this: usize) {
    fn_806756b0(this, 4.0, crate::platform::rel(0x807E_AE70), 1);
    fn_80675720(this, crate::platform::rel(0x807E_AE70), 1);
    let reset = platform::read_f32(crate::platform::rel(0x807C_9248));
    call_f32_u32(0x8016_80E0, reset, (this + 0x430) as u32);
    call_f32_u32x2(0x8016_7B40, reset, (this + 0x49C) as u32, 0);
}

/// Enters the `wait_sea` pose for thirty frames.
///
/// # Original
/// - Ghidra: `FUN_80675A60` at `0x80675A60` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675a60_FUN_80675a60.c`
///
/// # Arguments
/// * `this` - flag-pole actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806756b0`] and [`fn_80675720`] with `wait_sea` and flag `0`.
///
/// # Safety
/// The actor's archive, model and animation blocks must be live.
///
/// # Confidence
/// high - the two calls are literal; the time is
/// `4503601774854174.0 - DAT_807C9270` = `30.0`.
pub unsafe fn fn_80675a60(this: usize) {
    fn_806756b0(this, 30.0, crate::platform::rel(0x807E_AE78), 0);
    fn_80675720(this, crate::platform::rel(0x807E_AE78), 0);
}

/// Holds the current pose by copying the `+0x4D8` scale into both blocks.
///
/// # Original
/// - Ghidra: `FUN_80675AF0` at `0x80675AF0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675af0_FUN_80675af0.c`
///
/// # Arguments
/// * `this` - flag-pole actor; scale `+0x4D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the scale into `+0x430` and `+0x49C` and advances both interfaces.
///
/// # Safety
/// Both blocks and the `+0x3F0` model must be live.
///
/// # Confidence
/// high - the field reads, the two writes and the two virtual calls are literal.
pub unsafe fn fn_80675af0(this: usize) {
    let scale = crate::game::layouts::DaChukanPoint::at(this as usize).unk_4d8();
    call_f32_u32(0x8016_80E0, scale, (this + 0x430) as u32);
    call_f32_u32x2(0x8016_7B40, scale, (this + 0x49C) as u32, 0);
    vmethod0(this + 0x3F0, 0x1C);
    vmethod0(this + 0x49C, 0x14);
}

/// Enters the `swing_sea` pose, reusing the plain `swing` name for the second
/// block.
///
/// # Original
/// - Ghidra: `FUN_80675B60` at `0x80675B60` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675b60_FUN_80675b60.c`
///
/// # Arguments
/// * `this` - flag-pole actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806756b0`] with `swing_sea` and time `4.0`, then
/// [`fn_80675720`] with `swing` and flag `1`, and resets both blocks to
/// `0x807C9248`.
///
/// # Safety
/// The actor's archive, model and animation blocks must be live.
///
/// # Confidence
/// high - the two different names, the time and the flag are literal; the second
/// name really is `swing`, not `swing_sea`, in the export.
pub unsafe fn fn_80675b60(this: usize) {
    fn_806756b0(this, 4.0, crate::platform::rel(0x807E_AE84), 1);
    fn_80675720(this, crate::platform::rel(0x807E_AE70), 1);
    let reset = platform::read_f32(crate::platform::rel(0x807C_9248));
    call_f32_u32(0x8016_80E0, reset, (this + 0x430) as u32);
    call_f32_u32x2(0x8016_7B40, reset, (this + 0x49C) as u32, 0);
}

/// Ends the sea pose once the block has finished and the collision area is free.
///
/// Unregisters the `+0x148` collision area, advances both animation interfaces,
/// and when `0x80169020` reports the first block finished and `0x8008C4B0`
/// reports the area free, raises the `0x80829F18` descriptor on the `+0x394`
/// interface and runs its `+0x1C` slot.
///
/// # Original
/// - Ghidra: `FUN_80675C10` at `0x80675C10` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675c10_FUN_80675c10.c`
///
/// # Arguments
/// * `this` - flag-pole actor; collision area `+0x148`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Unregisters the collision area, advances two interfaces and may raise the
/// `0x80829F18` state descriptor.
///
/// # Safety
/// The collision area and the `+0x394` interface must be live.
///
/// # Confidence
/// high - the guard pair and both virtual calls are literal; the state tag is
/// the same one wave 57 recorded in [`fn_806751f0`].
pub unsafe fn fn_80675c10(this: usize) {
    abi_call1!(0x8008_C380, this + 0x148);
    vmethod0(this + 0x3F0, 0x1C);
    vmethod0(this + 0x49C, 0x14);
    if abi_call1!(0x8016_9020, this + 0x430) != 0
        && abi_call2!(0x8008_C4B0, this + 0x148, 1) as u16 == 0
    {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_9F18));
        vmethod0(this + 0x394, 0x1C);
    }
}

/// Rebuilds one animation frame index for the four-player "player count"
/// display.
///
/// # Original
/// - Ghidra: `FUN_80675090` at `0x80675090` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675090_FUN_80675090.c`
///
/// # Arguments
/// * `this` - object with the `+0x4` flag word, the `+0xAC`/`+0xB0` position
///   pair and the `+0x3F0`/`+0x46C` animation blocks.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds `+0x38D` to `0xFF`, then either copies `0x8008F070`'s result into it
/// or derives it from `0x800B0FD0` clamped to `0..3`. When `+0x38D <= 3` it
/// reads the player's `+0x14D4` count, converts `count + 1` to a float and
/// calls `0x800B1100` with `+0x38D + 1`. Finally it feeds that float through
/// `0x80166EF0` on `+0x46C` after `0x80169F80(0.0, +0x3F0, +0x46C)`.
///
/// # Safety
/// `this` must be live; the globals `0x8042A1C8`, `0x80429F7C` and
/// `0x80429F30` must be initialised.
///
/// # Confidence
/// high - the `0xFF` seed, the `(value - 1) & 0xFFFF < 4` clamp, the
/// `2^52` integer-to-float conversion and the call shapes were all read from
/// the raw words; the `extsb` before `0x8005F900` is kept.
pub unsafe fn fn_80675090(this: usize) {
    crate::game::layouts::DActor::at(this as usize).set_owner_player((0xFF as u8) as i8);

    let scene = platform::read_u32(0x8042_A1C8) as usize;
    let slot = platform::read_u8(scene + 0x120E) as u32;
    let base = platform::read_u32(0x8042_9F7C) as usize + 8;
    let flag = platform::read_u32(this + 4) & 1;

    if abi_call4!(
        0x8008_F000,
        base,
        flag,
        platform::read_u8(scene + 0x120C),
        platform::read_u8(scene + 0x120D)
    ) != 0
    {
        crate::game::layouts::DActor::at(this as usize).set_owner_player((abi_call2!(0x8008_F070, base, flag) as u8) as i8);
    } else {
        // observed: 0x800B0FD0 returns a 16-bit lane id in r3.
        let lane = (call_f32x2_u32x2(
            0x800B_0FD0,
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            platform::read_u32(0x8042_9F30),
            slot,
        ) as u16)
            .wrapping_sub(1);
        if lane < 4 {
            crate::game::layouts::DActor::at(this as usize).set_owner_player((lane as u8) as i8);
        }
    }

    let mut frame = platform::read_f32(crate::platform::rel(0x807C_924C));
    if (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) <= 3 {
        // observed: `extsb r3,r0` sign-extends the lane byte before the lookup.
        let lane = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as u32;
        let player = abi_call1!(0x8005_F900, lane) as usize;
        let count = platform::read_u32(player + 0x14D4);
        frame = count.wrapping_add(1) as f32;
        call_f32x2_u32x3(
            0x800B_1100,
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            platform::read_u32(0x8042_9F30),
            slot,
            lane.wrapping_add(1) & 0xFFFF,
        );
    }

    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_924C)),
        (this + 0x3F0) as u32,
        (this + 0x46C) as u32,
    );
    call_f32_u32x2(0x8016_6EF0, frame, (this + 0x46C) as u32, 0);
}

/// Ends the flag-pole sea pose once the clip finished and the area is free.
///
/// Unregisters the `+0x148` collision area, advances the `+0x3F0` and `+0x49C`
/// interfaces, and when the `+0x430` clip has passed frame `60.0` restarts it at
/// the `+0x4D8` scale. Finally, when `0x80169020` reports the clip finished and
/// `0x8008C4B0` reports the area free, it raises the `0x80829E98` descriptor on
/// the `+0x394` interface and runs its `+0x1C` slot.
///
/// # Original
/// - Ghidra: `FUN_80675960` at `0x80675960` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675960_FUN_80675960.c`
///
/// # Arguments
/// * `this` - flag-pole actor; collision area `+0x148`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Unregisters the collision area, advances three interfaces, may restart both
/// animation blocks, and may raise the `0x80829E98` descriptor (the empty
/// string, read from the REL).
///
/// # Safety
/// The collision area, the three animation blocks and the `+0x394` interface
/// must be live.
///
/// # Confidence
/// high - the `60.0` window, the four calls and the guard pair are literal and
/// match [`fn_80675c10`], which uses the same tail with `0x80829F18`.
pub unsafe fn fn_80675960(this: usize) {
    abi_call1!(0x8008_C380, this + 0x148);
    vmethod0(this + 0x3F0, 0x1C);
    vmethod0(this + 0x49C, 0x14);

    let frame = call_f32_1(0x8016_8080, (this + 0x430) as u32);
    if platform::read_f32(crate::platform::rel(0x807C_927C)) < frame {
        abi_call1!(0x8016_80C0, this + 0x430);
        let scale = crate::game::layouts::DaChukanPoint::at(this as usize).unk_4d8();
        call_f32_u32(0x8016_80E0, scale, (this + 0x430) as u32);
        call_f32_u32x2(0x8016_7B40, scale, (this + 0x49C) as u32, 0);
    }

    if abi_call1!(0x8016_9020, this + 0x430) != 0
        && abi_call2!(0x8008_C4B0, this + 0x148, 1) as u16 == 0
    {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_9E98));
        vmethod0(this + 0x394, 0x1C);
    }
}
