//! `daMiniGameWireMeshMgrObj_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Recolours the `uWm_mg_cursor_2d` pane for the panel's character colour.
///
/// The colour pair is selected from the player's character byte `+0x14D4`:
/// character `0` uses `0xFF1B00FF`/`0xFFAB00FF`, `1` uses `0x00FF15FF`/
/// `0x66FF00FF`, `2` uses `0x006CFFFF`/`0x00FFFFFF`, `3` uses
/// `0xFFC000FF`/`0xFFFF44FF`, and every other id keeps white
/// `0xFFFFFFFF`/`0xFFFFFFFF`. The pair is pushed through the layout at
/// `+0x58C` (slot `+0x5C`/`+0x60`) after the cursor picture is set with slot
/// `+0xA0` and the frame colour from `0x807CC408`.
///
/// # Original
/// - Ghidra: `FUN_806fd510` at `0x806FD510` (464 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fd510_FUN_806fd510.c`
///
/// # Arguments
/// * `manager` - mini-game panel manager; player id at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls four layout virtual slots, `0x800B4CA0` and the flush `0x8016CFD0` is
/// *not* called here; the caller owns the flush.
///
/// # Safety
/// The player id must resolve and the `+0x58C` pane must be initialised.
///
/// # Confidence
/// medium - every colour, slot and string is literal; the character-colour
/// mapping is `// inferred:` from the four-way test on `+0x14D4`.
pub unsafe fn fn_806fd510(manager: usize) {
    let player = abi_call1!(0x8005_F900, platform::read_u32(manager + 0x208)) as usize;
    if player == 0 {
        return;
    }

    let character = platform::read_i32(player + 0x14D4);
    let (inner, outer) = match character {
        0 => (0xFF1B_00FFu32, 0xFFAB_00FFu32),
        1 => (0x00FF_15FF, 0x66FF_00FF),
        2 => (0x006C_FFFF, 0x00FF_FFFF),
        3 => (0xFFC0_00FF, 0xFFFF_44FF),
        _ => (0xFFFF_FFFF, 0xFFFF_FFFF),
    };

    let mut pane_colour = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call1!(0x800B_4CA0, pane_colour.as_mut_ptr() as u32);
    pane_colour[2] = platform::read_u32(crate::platform::rel(0x807C_C408));

    let cursor = manager + 0x58C;
    let set_picture = ptr_at(ptr_at(cursor) + 0xA0);
    abi_call6!(
        set_picture,
        cursor as u32,
        crate::platform::rel(0x8080_32E7u32) + 1,
        0,
        pane_colour.as_ptr() as u32,
        0,
        0
    );

    let set_pair = ptr_at(ptr_at(cursor) + 0x5C);
    let mut inner_colour = crate::platform::GuestLocal::new( [inner]);
    let mut outer_colour = crate::platform::GuestLocal::new( [outer]);
    abi_call5!(
        set_pair,
        cursor as u32,
        inner_colour.as_mut_ptr() as u32,
        outer_colour.as_mut_ptr() as u32,
        0,
        3
    );

    let set_alpha = ptr_at(ptr_at(cursor) + 0x60);
    abi_call5!(
        set_alpha,
        cursor as u32,
        inner & 0xFF,
        outer & 0xFF,
        0,
        3
    );

    let flush = ptr_at(ptr_at(cursor) + 0x94);
    abi_call1!(flush, cursor as u32);
}

/// Steps the panel fade-out alpha down by `0x19` per frame.
///
/// The fade only runs when the manager has more than one panel, the
/// `+0x1D5`/`+0x1D6` completion flags are clear, and both the `+0x220` and
/// `+0x6A1` flags are set. The alpha at `+0x6A2` is decreased by `0x19`; once
/// it falls below `6` the four fade flags are cleared and the layout at
/// `+0x224` gets the final alpha through slot `+0x58`, followed by
/// `0x8016CFD0`.
///
/// # Original
/// - Ghidra: `FUN_806fd6e0` at `0x806FD6E0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fd6e0_FUN_806fd6e0.c`
///
/// # Arguments
/// * `manager` - mini-game panel manager.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6A2` and, at the end of the fade, `+0x6A1`, `+0x220` and
/// `+0x460`; calls one layout slot and the flush `0x8016CFD0`.
///
/// # Safety
/// `manager` must be live and the layout at `+0x224` initialised.
///
/// # Confidence
/// high - the guard, the `0x19` step, the `6` threshold and the final alpha
/// write are literal.
pub unsafe fn fn_806fd6e0(manager: usize) {
    if platform::read_i32(manager + 0x210) <= 1
        || platform::read_u8(manager + 0x1D5) != 0
        || platform::read_u8(manager + 0x1D6) != 0
        || platform::read_u8(manager + 0x220) == 0
        || platform::read_u8(manager + 0x6A1) == 0
    {
        return;
    }

    let alpha = platform::read_u8(manager + 0x6A2).wrapping_sub(0x19);
    platform::write_u8(manager + 0x6A2, alpha);
    if alpha < 6 {
        platform::write_u8(manager + 0x6A2, 0);
        platform::write_u8(manager + 0x6A1, 0);
        platform::write_u8(manager + 0x220, 0);
        platform::write_u8(manager + 0x460, 0);
    }

    let dispatch = ptr_at(ptr_at(manager + 0x224) + 0x58);
    abi_call6!(
        dispatch,
        (manager + 0x224) as u32,
        0xFF,
        0xFF,
        0xFF,
        platform::read_u8(manager + 0x6A2) as u32,
        3
    );
    abi_call1!(0x8016_CFD0, manager + 0x224);
}

/// Draws the player-cursor quad and its standby copy.
///
/// # Original
/// - Ghidra: `FUN_806FD820` at `0x806FD820` (912 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fd820_FUN_806fd820.c`
///
/// # Arguments
/// * `this` - cursor owner: gate words at `+0x210`/`+0x220`/`+0x1D5`/`+0x1D6`,
///   player lookup through `+0x208`, pane objects at `+0x224` and `+0x34C`,
///   standby flag at `+0x460`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Projects the player's `+0x50` pane into a screen point, selects one of four
/// colour pairs from the player index, writes the `+0xA0`/`+0x5C`/`+0x60`
/// pane calls on `this+0x224`, and the same trio plus the `+0x94` call on
/// `this+0x34C` the first time.
///
/// # Safety
/// `this` must be a live owner and the player object returned by `0x8005F900`
/// must be valid.
///
/// # Confidence
/// medium - the eight packed colour words are `li`/`oris` immediates and are
/// reproduced byte for byte, but their channel order is only implied by the
/// `& 0xFF` arguments; the `0x8016F130` output layout (`&r1+0x10`) is not
/// visible in this REL, so the first word and the height are taken from the
/// three-word output block.
pub unsafe fn fn_806fd820(this: usize) {
    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_210() <= 1
        || crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_220() == 0
        || crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d5() != 0
        || crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() != 0
    {
        return;
    }
    let player = abi_call1!(0x8005_F900, crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208()) as usize;
    if player == 0 {
        return;
    }

    let mut primary = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
    let mut secondary = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
    match platform::read_u32(player + 0x14D4) {
        0 => {
            *primary = 0xFFAB_00FF;
            *secondary = 0xFF1B_00FF;
        }
        1 => {
            *primary = 0x66FF_00FF;
            *secondary = 0x00FF_15FF;
        }
        2 => {
            *primary = 0x00FF_FFFF;
            *secondary = 0x006C_FFFF;
        }
        3 => {
            *primary = 0xFFFF_44FF;
            *secondary = 0xFFC0_00FF;
        }
        _ => {}
    }

    let projected = abi_call1!(0x8005_6E30, player) as usize;
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 15]);
    let project = ptr_at(ptr_at(projected) + 0x50);
    abi_call3!(project, projected, matrix.as_mut_ptr() as u32, 1);
    let mut screen = crate::platform::GuestLocal::new( [0u32; 3]);
    // unknown: 0x8016F130 converts the pane matrix into screen space; only the
    // first word and the second (height) are read by the callers.
    abi_call2!(
        0x8016_F130,
        matrix.as_mut_ptr() as u32,
        screen.as_mut_ptr() as u32
    );

    let index = platform::read_u32(player + 0x14D4);
    // unknown: out-of-range player indices keep whatever f31/f30 held; zero is
    // the only value the shipped callers can observe.
    let mut height_bias = 0.0f32;
    let mut fallback_bias = 0.0f32;
    if index > 1 {
        if index < 4 {
            height_bias = platform::read_f32(crate::platform::rel(0x807C_C418)); // 8.0
            fallback_bias = height_bias;
        }
    } else {
        height_bias = platform::read_f32(crate::platform::rel(0x807C_C410)); // 6.5
        fallback_bias = platform::read_f32(crate::platform::rel(0x807C_C414)); // 7.0
    }
    // observed: `*(player + 0x1090)` is re-read into the same register the
    // export reuses for the index, so it is a separate field.
    let state = platform::read_u32(player + 0x1090);
    if state == 3 {
        height_bias -= platform::read_f32(crate::platform::rel(0x807C_C41C)); // 2.0
    }
    let ground = f32::from_bits(screen[1]);
    let colour = if state == 0 || state == 3 {
        height_bias += ground;
        platform::read_f32(crate::platform::rel(0x807C_C420)) // 0.6
    } else {
        height_bias += fallback_bias;
        platform::read_f32(crate::platform::rel(0x807C_C424)) // 1.0
    };

    // observed: the `+0xA0` call takes a five-word block at `&local_84` and the
    // colour pair at `&local_78` (`block + 0xC`).
    let mut block = crate::platform::GuestLocal::new( [0u32; 5]);
    block[0] = screen[0];
    block[1] = height_bias.to_bits();
    block[2] = platform::read_u32(crate::platform::rel(0x807C_C40C)); // 5500.0
    block[3] = colour.to_bits();
    block[4] = colour.to_bits();

    let draw = this + 0x224;
    let place = ptr_at(ptr_at(draw) + 0xA0);
    abi_call6!(
        place,
        draw,
        crate::platform::rel(0x8080_330Cu32), // observed: "Wm_mg_cursor"
        0,
        block.as_mut_ptr() as u32,
        0,
        (block.as_ptr() as usize + 0xC) as u32
    );
    let tint = ptr_at(ptr_at(draw) + 0x5C);
    abi_call5!(
        tint,
        draw,
        ((primary.as_ptr() as *const u32)) as u32,
        ((secondary.as_ptr() as *const u32)) as u32,
        0,
        3
    );
    let channel = ptr_at(ptr_at(draw) + 0x60);
    abi_call5!(channel, draw, *primary & 0xFF, *secondary & 0xFF, 0, 3);

    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_460() == 0 {
        let standby = this + 0x34C;
        let place = ptr_at(ptr_at(standby) + 0xA0);
        abi_call6!(
            place,
            standby,
            crate::platform::rel(0x8080_3320u32), // observed: "Wm_mg_cursor_st"
            0,
            block.as_mut_ptr() as u32,
            0,
            (block.as_ptr() as usize + 0xC) as u32
        );
        let tint = ptr_at(ptr_at(standby) + 0x5C);
        abi_call5!(
            tint,
            standby,
            ((primary.as_ptr() as *const u32)) as u32,
            ((secondary.as_ptr() as *const u32)) as u32,
            0,
            3
        );
        let channel = ptr_at(ptr_at(standby) + 0x60);
        abi_call5!(channel, standby, *primary & 0xFF, *secondary & 0xFF, 0, 3);
        let commit = ptr_at(ptr_at(standby) + 0x94);
        abi_call1!(commit, standby);
        crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_460(1);
    }
}

/// Runs the four-state `MSG`-driven tutorial gate.
///
/// # Original
/// - Ghidra: `FUN_806fe480` at `0x806FE480` (892 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fe480_FUN_806fe480.c`
///
/// # Arguments
/// * `this` - gate owner: state `+0x21C`, countdown `+0x214`, flag bytes
///   `+0x1D5`/`+0x1D6`, eighteen `0x10`-byte records at `+0x70`, holder
///   `+0x194`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Arms up to ten message slots, walks the eighteen records through
/// `0x806FBEB0`/`0x806FBDA0`, posts `0x5F0`/`0x5F1`/`0x5FE` through
/// `0x80195380` and finally posts `0x8082F008` through virtual `+0x18`.
///
/// # Safety
/// `this` must be a live owner; `[0x8042A488]`, `[0x8042A4A8]` and the eighteen
/// records' `+0x80` pointers must be valid.
///
/// # Confidence
/// high - the `addic.` countdown, the unsigned `(x - 7) > 2` record test and the
/// two-clock (CTR = 2) nine-byte scan of state 2 are all literal.
pub unsafe fn fn_806fe480(this: usize) {
    abi_call1!(crate::platform::rel(0x806F_D7A0), this);

    match crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_21c() as i32 {
        0 => {
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() - 1);
            let mut trigger = false;
            if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() != 0
                && abi_call2!(0x8019_6600, platform::read_u32(0x8042_A488), 0x5EE) == 0
                && crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() != 0
                && abi_call2!(0x8019_6600, platform::read_u32(0x8042_A488), 0x5EF) == 0
            {
                trigger = true;
            } else if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d5() != 0
                && abi_call2!(0x8019_6600, platform::read_u32(0x8042_A488), 0x5EC) == 0
            {
                trigger = true;
            }
            if trigger {
                if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() == 0 {
                    abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 7);
                    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_6a0(1);
                    let mut index = 0usize;
                    while index < 0x12 {
                        let record = this + index * 0x10;
                        // observed: `addi r0,r3,-7` / `cmplwi r0,2` / `ble`, so
                        // the test is the unsigned `(row - 7) > 2`.
                        if platform::read_u8(record + 0x7D) != 0
                            && platform::read_u32(record + 0x78).wrapping_sub(7) > 2
                        {
                            abi_call1!(crate::platform::rel(0x806F_BEB0), platform::read_u32(record + 0x80));
                        }
                        index += 1;
                    }
                }
                let mut slot = 0;
                while slot < 4 {
                    let actor = abi_call1!(0x8005_F900, slot);
                    if actor != 0 {
                        abi_call2!(0x8005_6C70, actor, 0x5F);
                        let method = ptr_at(ptr_at(actor as usize + 0x60) + 0x3A0);
                        abi_call1!(method, actor);
                    }
                    slot += 1;
                }
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0x1E);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((1) as u32);
            }
        }
        1 => {
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() - 1);
            let mut trigger = false;
            if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() != 0
                && abi_call2!(0x8019_6600, platform::read_u32(0x8042_A488), 0x75F) == 0
            {
                trigger = true;
            } else if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d5() != 0
                && abi_call2!(0x8019_6600, platform::read_u32(0x8042_A488), 0x760) == 0
            {
                trigger = true;
            }
            if trigger {
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5F0, 1);
                if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d5() != 0 {
                    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5FE, 1);
                }
                let mut index = 0usize;
                while index < 0x12 {
                    let record = this + index * 0x10;
                    if platform::read_u8(record + 0x7D) == 0 {
                        abi_call1!(crate::platform::rel(0x806F_BDA0), platform::read_u32(record + 0x80));
                    }
                    index += 1;
                }
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((2) as u32);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0);
            }
        }
        2 => {
            let remaining = crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() - 1;
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(remaining);
            if remaining < 1 {
                // observed: `mtspr CTR,2` + `bdnz`, so two passes over nine
                // bytes at stride 0x10 starting `+0x7D` and `+0x7D + 0x90`.
                let mut filled = 0u32;
                let mut block = 0usize;
                while block < 2 {
                    let base = this + block * 0x90;
                    let mut lane = 0usize;
                    while lane < 9 {
                        if platform::read_u8(base + 0x7D + lane * 0x10) != 0 {
                            filled += 1;
                        }
                        lane += 1;
                    }
                    block += 1;
                }
                if filled == 0x12 {
                    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5F1, 1);
                    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((3) as u32);
                    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0x46);
                }
            }
        }
        3 => {
            let remaining = crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() - 1;
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(remaining);
            if remaining < 1 {
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0);
                vmethod1(this + 0x194, 0x18, crate::platform::rel(0x8082_F008));
            }
        }
        _ => {}
    }
}

/// Runs one step of the six-state timer/sequence machine.
///
/// State 0 waits for the `0x8042A440` object's `+0x10` virtual to return 1 and
/// arms a 150-frame timer; state 1 counts it down; state 2 gates on
/// `0x800B4B40`, plays the cannon sequence and posts messages; state 3 waits for
/// the timer or `0x806FDC50` and picks sound id 1498/1499; state 4 reads the
/// `+0x208` object; state 5 posts `0x8082EF88` and parks in state 6.
///
/// # Original
/// - Ghidra: `FUN_806fdd50` at `0x806FDD50` (536 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fdd50_FUN_806fdd50.c`
///
/// # Arguments
/// * `this` - actor: state `+0x21C`, timer `+0x214`, flag byte `+0x704`,
///   pointer `+0x208`, message group `+0x194`, count word `+0x210`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the state/timer words and calls `0x800B4A40`, `0x800B4B70`,
/// `0x800B4B40`, `0x800B4A70`, `0x800B4AA0`, `0x8019BED0`, `0x80195380`
/// (three times), `0x806FDCA0`, `0x806FDC50`, `0x800B4BA0`, `0x8005F900`,
/// `0x800B4C30`, plus the `+0x18` virtual on `+0x194`.
///
/// # Safety
/// `this` must be a live actor and the SDA singletons initialised.
///
/// # Confidence
/// high - the state numbers are literal stores and the fused timer/predicate
/// test is reproduced as the two branch conditions it compiles to.
pub unsafe fn fn_806fdd50(this: usize) {
    match crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_21c() as i32 {
        0 => {
            let timer = crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() - 1;
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(timer);
            if timer < 1 {
                let answer = vmethod0(platform::read_u32(0x8042_A440) as usize, 0x10);
                if answer == 1 {
                    platform::call0(0x800B_4A40);
                    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(150);
                    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((1) as u32);
                }
            }
        }
        1 => {
            let timer = crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() - 1;
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(timer);
            if timer < 1 {
                platform::call0(0x800B_4B70);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((2) as u32);
            }
        }
        2 => {
            if call0_ret(0x800B_4B40) == 0 {
                if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_704() != 0 {
                    platform::call0(0x800B_4AA0);
                } else {
                    platform::call0(0x800B_4A70);
                }
                abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 2);
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 1500, 1);
                abi_call2!(crate::platform::rel(0x806F_DCA0), this, 45);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(540);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((3) as u32);
            }
        }
        3 => {
            let timer = crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() - 1;
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(timer);
            let flag = abi_call1!(crate::platform::rel(0x806F_DC50), this);
            if timer < 1 || flag != 0 {
                let id = if flag != 0 { 1498 } else { 1499 };
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), id, 1);
                platform::call0(0x800B_4BA0);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((4) as u32);
            }
        }
        4 => {
            if call0_ret(0x800B_4B40) == 0 {
                if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_210() > 1 {
                    let found = abi_call1!(0x8005_F900, crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208());
                    if found != 0 {
                        abi_call1!(
                            0x800B_4C30,
                            platform::read_u32(found as usize + 0x14D4)
                        );
                    }
                }
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((5) as u32);
            }
        }
        5 => {
            vmethod1(this + 0x194, 0x18, crate::platform::rel(0x8082_EF88));
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((6) as u32);
        }
        _ => {}
    }
}

/// Counts a per-owner timer down and reports a confirm edge while either pad
/// button `0x100` or `0x800` is held.
///
/// Decrements `+0x218`, then reads the pad word at
/// `[[0x80429F50]+4]+0x1C`. When either bit `0x100` or `0x800` is set and the
/// counter has reached zero, the counter is clamped to `0` and the function
/// returns `1`; every other path returns `0`.
///
/// # Original
/// - Ghidra: `FUN_806fdc50` at `0x806FDC50` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fdc50_FUN_806fdc50.c`
///
/// # Arguments
/// * `this` - the owner; countdown `+0x218`.
///
/// # Returns
/// `1` on the confirm edge, `0` otherwise.
///
/// # Safety
/// `this` must be live and the two global cells must hold valid pointers.
///
/// # Confidence
/// high - the decrement, the `rlwinm`/`rlwimi` bit pair and the clamp are
/// literal; the pad cell layout comes from the two loads.
pub unsafe fn fn_806fdc50(this: usize) -> u32 {
    let remaining = (crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_218() as i32) - 1;
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_218((remaining) as u32);
    let manager = platform::read_u32(0x8042_9F50) as usize;
    let pad = platform::read_u32(platform::read_u32(manager + 4) as usize + 0x1C);
    if (pad & 0x900) != 0 && remaining < 1 {
        crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_218((0) as u32);
        return 1;
    }
    0
}

/// Stores a new value in the owner's `+0x218` countdown.
///
/// # Original
/// - Ghidra: `FUN_806fdca0` at `0x806FDCA0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fdca0_FUN_806fdca0.c`
///
/// # Arguments
/// * `this` - the owner; countdown `+0x218`.
/// * `value` - the new countdown.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 0x218` must be writable.
///
/// # Confidence
/// high - a single store and `blr`.
pub unsafe fn fn_806fdca0(this: usize, value: u32) {
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_218(value);
}

/// Clears the owner's `+0x1D4` latch, notifies `0x80429C94` and sets the
/// `+0x1D` byte of `0x80429FD8`.
///
/// # Original
/// - Ghidra: `FUN_806fdcb0` at `0x806FDCB0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fdcb0_FUN_806fdcb0.c`
///
/// # Arguments
/// * `this` - the owner; latch `+0x1D4`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live and both global cells must hold valid pointers.
///
/// # Confidence
/// high - the store, the call and the global write are literal.
pub unsafe fn fn_806fdcb0(this: usize) {
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_1d4(0);
    abi_call1!(0x8005_C930, platform::read_u32(0x8042_9C94));
    let target = platform::read_u32(0x8042_9FD8) as usize;
    platform::write_u8(target + 0x1D, 1);
}

/// Lerps the shared `0x80429DD0 + 0x90110` value, then runs the four
/// `0x806FD*` passes and the per-player sound loop.
///
/// # Original
/// - Ghidra: `FUN_806fe020` at `0x806FE020` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fe020_FUN_806fe020.c`
///
/// # Arguments
/// * `this` - owner of the `+0x194` callback and the `+0x1D5`/`+0x1D6` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the shared value back, calls four local passes, may fire one
/// `0x8082EFC8` virtual and emits `0x5E9` for each player with flag `0x49`.
///
/// # Safety
/// The shared context and the player objects must be live.
///
/// # Confidence
/// high - the `1.0`/`0.5`/`0.02` lerp arguments, the `0x18` vtable slot and
/// the `0x49`/`0x5E9` ids are literal. The fourth Ghidra float argument is not
/// a real register input; the value is the in/out buffer at `+0x90110`.
pub unsafe fn fn_806fe020(this: usize) {
    let context = platform::read_u32(0x8042_9DD0) as usize;
    let mut current = crate::platform::GuestLocal::new( platform::read_f32(context + 0x90110));
    call_f32x3_u32(
        0x8015_F140,
        1.0,
        0.5,
        0.02,
        (current.as_mut_ptr() as *mut f32) as u32,
    );
    platform::write_f32(context + 0x90110, *current);

    fn_806fd820(this);
    fn_806fd6e0(this);
    abi_call1!(crate::platform::rel(0x806F_D7A0), this);
    abi_call1!(crate::platform::rel(0x806F_E310), this);
    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d5() != 0 || crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() != 0 {
        vmethod1(this + 0x194, 0x18, crate::platform::rel(0x8082_EFC8));
    }

    let sound = platform::read_u32(0x8042_9D60);
    for index in 0..4u32 {
        let actor = abi_call1!(0x8005_F900, index) as usize;
        if actor != 0 && abi_call2!(0x8005_6CF0, actor, 0x49) != 0 {
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            abi_call4!(0x8019_8C30, sound, 0x5E9, position.as_ptr() as u32, 0);
        }
    }
}

/// Runs the four-state gate that clears the players and posts the sound cues.
///
/// # Original
/// - Ghidra: `FUN_806fe860` at `0x806FE860` (436 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fe860_FUN_806fe860.c`
///
/// # Arguments
/// * `this` - gate owner: state `+0x21C`, countdown `+0x214`, flag byte
///   `+0x1D5`, test word `+0x1E8` and the `+0x1EC` counter block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State `0` resets up to four players through `0x8005F900`/`0x80056C70`/
/// `0x80052170`, clears `+0x1EC` through `0x800B4AD0` and posts cue
/// `0x5F2`/`0x5F3` plus mode `8`/`9`; state `1` counts down and posts
/// `0x5DA`/`0x5DB` before `0x800B4BD0`; state `2` waits on `0x800B4B40` and
/// then calls `0x80102260(3, 0, 0, 4)`.
///
/// # Safety
/// `this` must be live and writable; `[0x8042A488]` and `[0x8042A4A8]` must be
/// initialised.
///
/// # Confidence
/// high - the state dispatch, both countdowns and every cue number are literal.
/// The `(-x | x) < 0` idiom in the export is the sign bit of `x`, i.e. a
/// non-zero test on [`fn_806fdc50`]'s result, which the raw `neg`/`or`/
/// `rlwinm` triple confirms.
pub unsafe fn fn_806fe860(this: usize) {
    // observed: the freeze of `FUN_806fd7a0` drops its `this` argument.
    abi_call1!(crate::platform::rel(0x806F_D7A0), this);

    match crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_21c() as i32 {
        0 => {
            if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d5() != 0 {
                let mut slot = 0u32;
                while slot < 4 {
                    let player = abi_call1!(0x8005_F900, slot);
                    if player != 0 {
                        abi_call2!(0x8005_6C70, player, 0x24);
                        abi_call2!(0x8005_2170, player, 0xAE);
                    }
                    slot += 1;
                }
            }
            abi_call1!(0x800B_4AD0, this + 0x1EC);
            if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1e8() < 1 {
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5F3, 1);
                abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 9);
            } else {
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5F2, 1);
                abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 8);
            }
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((1) as u32);
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0x12C);
        }
        1 => {
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() - 1);
            let hit = fn_806fdc50(this);
            if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_214() < 1 || hit != 0 {
                if hit != 0 {
                    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5DA, 1);
                } else {
                    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5DB, 1);
                }
                platform::call0(0x800B_4BD0);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((2) as u32);
            }
        }
        2 => {
            if call0_ret(0x800B_4B40) == 0 {
                abi_call4!(0x8010_2260, 3, 0, 0, 4);
                crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c((3) as u32);
            }
        }
        _ => {}
    }
}

/// Pushes the current panel coordinates to the `Wm_mg_panelperfect` layout when
/// the object is armed.
///
/// # Original
/// - Ghidra: `FUN_806fd7a0` at `0x806F_D7A0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fd7a0_FUN_806fd7a0.c`
///
/// # Arguments
/// * `this` - panel manager; arm flag `+0x6A0`, layout object at `+0x464`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x6A0` is non-zero, samples `0x800B_30C0`/`0x800B_30E0`, builds a
/// three-float block (two probes plus the float at `0x807C_C40C`, `5500.0`),
/// and dispatches layout slot `+0xA0` with the string `0x8080_32F8`
/// (`Wm_mg_panelperfect`).
///
/// # Safety
/// `this` must be live and, when armed, `+0x464` must hold a vtable with a
/// valid `+0xA0` slot.
///
/// # Confidence
/// high - the guard byte, both probes, the constant, the string and the six
/// call arguments are literal; the probe results are typed with
/// [`call_f32_0`] because the export casts them through `double`.
pub unsafe fn fn_806fd7a0(this: usize) {
    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_6a0() == 0 {
        return;
    }

    let mut params = crate::platform::GuestLocal::new( [0.0f32; 3]);
    params[0] = call_f32_0(0x800B_30C0);
    params[1] = call_f32_0(0x800B_30E0);
    params[2] = platform::read_f32(crate::platform::rel(0x807C_C40C));

    let dispatch = ptr_at(ptr_at(this + 0x464) + 0xA0);
    abi_call6!(
        dispatch,
        (this + 0x464) as u32,
        crate::platform::rel(0x8080_32F8u32),
        0,
        params.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Selects the controller player for the panel manager and refreshes its
/// cursor colour.
///
/// Runs only when the manager has more than one panel (`+0x210 > 1`) and neither
/// completion byte `+0x1D5`/`+0x1D6` is set.
///
/// # Original
/// - Ghidra: `FUN_806fe210` at `0x806F_E210` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fe210_FUN_806fe210.c`
///
/// # Arguments
/// * `this` - panel manager; panel count `+0x210`, player id `+0x208`.
/// * `player` - player id to store and resolve.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x208`, calls [`fn_806fd3d0`], and when `0x8005_F900` resolves the
/// id, releases `player + 0x14D4` through `0x800B_4C70` and calls
/// [`fn_806fd510`].
///
/// # Safety
/// `this` must be live, and a stored non-zero player id must resolve through
/// `0x8005_F900`.
///
/// # Confidence
/// high - the three guards, the `+0x208` store and both helper calls are
/// literal; both helpers are already translated in this module.
pub unsafe fn fn_806fe210(this: usize, player: u32) {
    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_210() <= 1
        || crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d5() != 0
        || crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() != 0
    {
        return;
    }

    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_208(player);
    fn_806fd3d0(this);

    let resolved = abi_call1!(0x8005_F900, crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208()) as usize;
    if resolved != 0 {
        abi_call1!(0x800B_4C70, platform::read_u32(resolved + 0x14D4));
        fn_806fd510(this);
    }
}

/// Returns the signed character byte exposed by the first resolvable player's
/// vtable slot `+0x6C`, scanning ids from `start` through `3`.
///
/// # Original
/// - Ghidra: `FUN_806fe290` at `0x806F_E290` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fe290_FUN_806fe290.c`
///
/// # Arguments
/// * `_unused` - incoming `r3`; the body never reads it.
/// * `start` - first player id to try.
///
/// # Returns
/// The sign-extended character byte, or `-1` when no id in `start..=3`
/// resolves.
///
/// # Safety
/// A resolved player must have a valid class vtable at `+0x60` and slot `+0x6C`
/// must return a readable character pointer.
///
/// # Confidence
/// high - the `<= 3` loop bound, the `0x8005_F900` lookup, the `+0x60`/`+0x6C`
/// dispatch and the `lbz`+`extsb` pair are literal.
pub unsafe fn fn_806fe290(_unused: u32, start: i32) -> i32 {
    let mut index = start;
    loop {
        if index > 3 {
            return -1;
        }
        let player = abi_call1!(0x8005_F900, index as u32) as usize;
        if player != 0 {
            let text = actor_method0(player, 0x6C) as usize;
            // observed: `lbz` followed by `extsb`, i.e. a signed character.
            return platform::read_u8(text) as i8 as i32;
        }
        index += 1;
    }
}

/// Clears the panel reset state and restarts its countdown.
///
/// # Original
/// - Ghidra: `FUN_806fe810` at `0x806F_E810` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fe810_FUN_806fe810.c`
///
/// # Arguments
/// * `this` - panel manager; latch `+0x1D4`, state `+0x21C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x1D4` and `+0x21C`, calls the untranslated
/// `0x806F_DBB0(this)`, then sets the countdown through [`fn_806fdca0`] to
/// `0x2D`.
///
/// # Safety
/// `this` must be live; `0x806F_DBB0` must be a valid REL entry point.
///
/// # Confidence
/// high - both stores, both calls and the `0x2D` countdown are literal; the
/// first callee has no Rust body yet, so it is called through `abi_call1!`.
pub unsafe fn fn_806fe810(this: usize) {
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_1d4(0);
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c(0);
    // observed: r3 still holds `this` at this `bl`; 0x806F_DBB0 is not yet
    // translated in src/game/bases.rs.
    abi_call1!(crate::platform::rel(0x806F_DBB0), this);
    fn_806fdca0(this, 0x2D);
}

/// Bumps the per-row counter byte in the audio row table.
///
/// Obtains the row handle through `0x800E0380([0x8042A040], -1)` and, when
/// `+0x1E8` is positive, walks the seven rows. The bound of each row is the
/// word at `+0x01EC + row*4`; for every column in `0..bound` the byte at
/// `handle + row + 9` is incremented (`extsb` of the low byte plus one, so
/// `0xFF` wraps to `0`) and handed to `0x800CE330(handle, row, value)`.
///
/// # Original
/// - Ghidra: `FUN_806fdbb0` at `0x806FDBB0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806fdbb0_FUN_806fdbb0.c`
///
/// # Arguments
/// * `this` - row owner: enable word `+0x1E8`, per-row bounds `+0x1EC..+0x207`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven bounds are read and `0x800CE330` is called once per column slot.
///
/// # Safety
/// `[0x8042A040]` must be an initialised sound object and the `+0x1E8` block
/// readable.
///
/// # Confidence
/// high - the two loop bounds, the `+0x1EC + row*4` reload and the `extsb`
/// (`X31_954`) are literal; the meaning of `0x800CE330` is `// unknown:`.
pub unsafe fn fn_806fdbb0(this: usize) {
    let handle = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1e8() <= 0 {
        return;
    }
    for row in 0..7usize {
        let bound = platform::read_i32(this + 0x1EC + row * 4);
        let mut column = 0i32;
        while column < bound {
            let next = platform::read_u8(handle as usize + row + 9).wrapping_add(1);
            abi_call3!(
                0x800C_E330,
                handle,
                row as u32,
                (next as i8) as i32 as u32
            );
            column += 1;
        }
    }
}

/// Restarts the mini-game round: resets the shared fade value and starts the
/// panel fade-out.
///
/// Clears the shared `[0x80429DD0] + 0x90110` float (the value `0.0` read from
/// `0x807CC408`) and sets the flag byte at `+0x90114` to `0xB`, posts sound
/// `0x5DD` with `1` through `0x80195380`, sets the `+0x1D4` latch, resets the
/// player state `[0x80429C94]` with `0x8005CA50(.., 0)`, raises event `3` on
/// `[0x8042A4A8]` and starts the panel fade with `fn_806fd440(this, 1)`.
///
/// # Original
/// - Ghidra: `FUN_806fdf80` at `0x806FDF80` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806fdf80_FUN_806fdf80.c`
///
/// # Arguments
/// * `this` - panel manager; latch `+0x1D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two shared-context stores, one sound cue, two global event calls and the
/// fade start.
///
/// # Safety
/// The shared context, sound object and player state globals must be live and
/// `this` must satisfy [`fn_806fd440`].
///
/// # Confidence
/// high - the `0xB` byte, the `0x5DD` cue, the `3` event id and the `1` fade
/// mode are literal; `0x90110` is the float lerped by [`fn_806fe020`] and
/// `0x807CC408` reads as `0.0`.
pub unsafe fn fn_806fdf80(this: usize) {
    let context = platform::read_u32(0x8042_9DD0) as usize;
    platform::write_u8(context + 0x90114, 0x0B);
    platform::write_f32(context + 0x90110, platform::read_f32(crate::platform::rel(0x807C_C408)));

    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x5DD, 1);
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_1d4(1);
    abi_call2!(0x8005_CA50, platform::read_u32(0x8042_9C94), 0);
    abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 3);
    fn_806fd440(this, 1);
}

/// Advances the active player id to the next resolvable player.
///
/// Runs only when the manager has more than one panel (`+0x210 > 1`) and
/// neither completion byte `+0x1D5`/`+0x1D6` is set. The stored id `+0x208` is
/// first re-synchronised with the previous id `+0x20C` when they differ, then
/// the id is incremented, wrapped back to `0` past `3`, and retried through
/// `0x8005F900` until a player object resolves; the accepted id is written to
/// `+0x20C`.
///
/// # Original
/// - Ghidra: `FUN_806fe170` at `0x806FE170` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806fe170_FUN_806fe170.c`
///
/// # Arguments
/// * `this` - panel manager; id `+0x208`, previous id `+0x20C`, panel count
///   `+0x210`, flags `+0x1D5`/`+0x1D6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x208`/`+0x20C` and probes `0x8005F900` up to four times per wrap.
///
/// # Safety
/// `this` must be live; the loop terminates because at least one of the four
/// player slots is expected to resolve.
///
/// # Confidence
/// high - the two gates, the `> 3` wrap, the `0x8005F900` retry loop and both
/// stores are literal.
pub unsafe fn fn_806fe170(this: usize) {
    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_210() <= 1
        || crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d5() != 0
        || crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() != 0
    {
        return;
    }

    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_20c() != (crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208() as i32) {
        crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_208((crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_20c()) as u32);
    }

    loop {
        let next = (crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208() as i32) + 1;
        crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_208((next) as u32);
        if next > 3 {
            crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_208((0) as u32);
        }
        if abi_call1!(0x8005_F900, crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208()) != 0 {
            break;
        }
    }
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_20c(crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208() as i32);
}

/// Stops the mini-game round and arms the next countdown.
///
/// Clears the `+0x1D4` latch and the `+0x21C` state word. When `+0x1D6` is
/// clear the `+0x214` countdown is armed with `0x3C` (`60`); otherwise event
/// `6` is raised on `[0x8042A4A8]` and the countdown is armed with `0x96`
/// (`150`). With more than one panel (`+0x210 > 1`) `0x800B4C00` runs, then the
/// player state `[0x80429C94]` is reset through `0x8005C930` and its `+0x94`
/// word is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_806fe3f0` at `0x806FE3F0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806fe3f0_FUN_806fe3f0.c`
///
/// # Arguments
/// * `this` - panel manager; latch `+0x1D4`, countdown `+0x214`, state
///   `+0x21C`, panel count `+0x210`, flag `+0x1D6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two countdown values, one event, one player-state reset and one state write.
///
/// # Safety
/// `this` must be live and the two global cells must hold valid pointers.
///
/// # Confidence
/// high - the two `li` countdowns (`0x3C`/`0x96`), the `6` event id, the `> 1`
/// panel gate and the `+0x94 = 1` store are literal; `0x800B4C00` is emitted
/// with `call0` because the export shows no argument registers set up for it.
pub unsafe fn fn_806fe3f0(this: usize) {
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_1d4(0);
    crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_21c(0);

    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_1d6() == 0 {
        crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0x3C);
    } else {
        abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 6);
        crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).set_unk_214(0x96);
    }

    if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_210() > 1 {
        platform::call0(0x800B_4C00);
    }

    abi_call1!(0x8005_C930, platform::read_u32(0x8042_9C94));
    let state = platform::read_u32(0x8042_9C94) as usize;
    platform::write_u32(state + 0x94, 1);
}

/// Selects the matching character's player panel when four slots are scanned.
///
/// # Original
/// - Ghidra: `FUN_806fe310` at `0x806F_E310` (212 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fe310_FUN_806fe310.c`
///
/// # Arguments
/// * `this` - panel manager; current player `+0x208`, enable `+0x220`, lock
///   `+0x6A1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For every slot `0..4`, resolves the player with `0x8005_F900`, tests tag
/// `0x23` through `0x8005_6CF0`, and when the character byte equals `+0x208`
/// (with the two gates clear) re-reads the character through `0x8005_4220` and
/// hands it to [`fn_806fe210`].
///
/// # Safety
/// Resolved players must expose a class vtable at `+0x60` whose slot `+0x6C`
/// returns a readable character byte.
///
/// # Confidence
/// high - the four-slot loop, tag `0x23`, both gates, the `lbz`+`extsb` pair and
/// the `+0x60`/`+0x6C` dispatches are literal; `0x8005_4220` is `// unknown:`.
pub unsafe fn fn_806fe310(this: usize) {
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player == 0 {
            continue;
        }
        if abi_call2!(0x8005_6CF0, player, 0x23) == 0 {
            continue;
        }
        let text = actor_method0(player, 0x6C) as usize;
        // observed: `lbz` + `extsb`, i.e. a signed character.
        let character = platform::read_u8(text) as i8 as i32;
        if (crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208() as i32) != character {
            continue;
        }
        if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_220() == 0 {
            continue;
        }
        if crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_6a1() != 0 {
            continue;
        }
        // unknown: 0x8005_4220 maps a player handle to its actor view.
        let other = abi_call1!(0x8005_4220, player) as usize;
        let other_text = actor_method0(other, 0x6C) as usize;
        let other_character = platform::read_u8(other_text) as i8 as i32;
        fn_806fe210(this, other_character as u32);
    }
}
