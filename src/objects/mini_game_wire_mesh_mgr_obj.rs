//! `daMiniGameWireMeshMgrObj_c`: 42 functions.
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

    crate::platform::in_frame(crate::platform::rel(0x806F_D820u32), || fn_806fd820(this));
    crate::platform::in_frame(crate::platform::rel(0x806F_D6E0u32), || fn_806fd6e0(this));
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
    crate::platform::in_frame(crate::platform::rel(0x806F_D3D0u32), || fn_806fd3d0(this));

    let resolved = abi_call1!(0x8005_F900, crate::game::layouts::DaMiniGameWireMeshMgrObj::at(this as usize).unk_208()) as usize;
    if resolved != 0 {
        abi_call1!(0x800B_4C70, platform::read_u32(resolved + 0x14D4));
        crate::platform::in_frame(crate::platform::rel(0x806F_D510u32), || fn_806fd510(this));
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
    crate::platform::in_frame(crate::platform::rel(0x806F_D440u32), || fn_806fd440(this, 1));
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
        crate::platform::in_frame(crate::platform::rel(0x806F_E210u32), || fn_806fe210(this, other_character as u32));
    }
}


/// Registers the five `daMiniGameWireMeshMgrObj_c` states.
///
/// All five descriptors use the state vtable `0x80803704` and the destructor
/// `0x806FF180`. The state strings are truncated to `Stat` in the export, so
/// only their addresses are recorded.
///
/// # Original
/// `FUN_806fed80`, `0x806FED80`, 1,012 bytes,
/// `work/ghidra/rel-d_basesNP/export/806fed80_FUN_806fed80.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds five state descriptors at `0x8082EF48..0x8082F048` and pushes five
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - the class string, five parameter blocks, vtable and destructor are
/// explicit even though the state suffixes are truncated.
pub unsafe fn fn_806fed80() {
    register_state_desc(
        crate::platform::rel(0x8082_EF48),
        crate::platform::rel(0x8080_361C),
        crate::platform::rel(0x8080_3704),
        crate::platform::rel(0x8080_3568),
        crate::platform::rel(0x806F_F180),
        crate::platform::rel(0x8082_EF38),
    );
    register_state_desc(
        crate::platform::rel(0x8082_EF88),
        crate::platform::rel(0x8080_364C),
        crate::platform::rel(0x8080_3704),
        crate::platform::rel(0x8080_358C),
        crate::platform::rel(0x806F_F180),
        crate::platform::rel(0x8082_EF78),
    );
    register_state_desc(
        crate::platform::rel(0x8082_EFC8),
        crate::platform::rel(0x8080_3678),
        crate::platform::rel(0x8080_3704),
        crate::platform::rel(0x8080_35B0),
        crate::platform::rel(0x806F_F180),
        crate::platform::rel(0x8082_EFB8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_F008),
        crate::platform::rel(0x8080_36A8),
        crate::platform::rel(0x8080_3704),
        crate::platform::rel(0x8080_35D4),
        crate::platform::rel(0x806F_F180),
        crate::platform::rel(0x8082_EFF8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_F048),
        crate::platform::rel(0x8080_36D8),
        crate::platform::rel(0x8080_3704),
        crate::platform::rel(0x8080_35F8),
        crate::platform::rel(0x806F_F180),
        crate::platform::rel(0x8082_F038),
    );
}

/// Destroys one registered `daMiniGameWireMeshMgrObj_c` state object.
///
/// # Original
/// `FUN_806ff180`, `0x806FF180`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ff180_FUN_806ff180.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn fn_806ff180(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates `0x708` bytes and constructs a scene/screen object.
///
/// # Original
/// `FUN_806FC9F0`, `0x806FC9F0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806fc9f0_FUN_806fc9f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0x708` bytes from `0x801628C0` and calls [`fn_806fcae0`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_806fc9f0() {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0x708) as usize;
    if object != 0 {
        // observed: Ghidra loses `this` through the 0x802DCD70 save helper.
        crate::platform::in_frame(crate::platform::rel(0x806F_CAE0u32), || fn_806fcae0(object));
    }
}

/// Constructs the `0x708`-byte scene/screen object allocated by
/// [`fn_806fc9f0`].
///
/// Runs the actor base constructor, installs class vtable `0x80803408`, builds
/// a `0x18`-element table helper at `+0x74`, and an interface group at
/// `+0x194..+0x1A8` with the NW4R wrapper at `+0x1AC`. Three sub-objects at
/// `+0x224`, `+0x34C` and `+0x464` are constructed with `0x802D7AA0`; the first
/// and third receive tag `0x80310ED8`, and the second gets `0x80329A20`.
///
/// # Original
/// `FUN_806FCAE0`, `0x806FCAE0`, 324 bytes,
/// `work/ghidra/rel-d_basesNP/export/806fcae0_FUN_806fcae0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// Nothing; the object pointer arrives through the caller's `this` register and
/// is not returned.
///
/// # Side effects
/// Calls `0x8006C420`, `0x802DC9A0`, `0x8015FC90` and `0x802D7AA0`; writes
/// `+0x60`, `+0x74`, `+0x194..+0x1AC`, `+0x224`, `+0x338..+0x348`,
/// `+0x34C`, `+0x464`, `+0x578..+0x588`, `+0x58C`.
///
/// # Safety
/// `actor` must point to at least `0x708` writable bytes and all constructors
/// must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_806fcae0(actor: usize) {
    // observed: 0x802DCD70 is a save/restore helper that returns the object
    // pointer; it has no Rust-visible effect beyond supplying `actor`.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8080_3408));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x74,
        crate::platform::rel(0x806F_CC30u32),
        crate::platform::rel(0x806F_CC60u32),
        0x10,
        0x12
    );
    platform::write_u32(actor + 0x194, crate::platform::rel(0x8080_3488));
    platform::write_u32(actor + 0x198, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x19C, crate::platform::rel(0x8080_34B8));
    platform::write_u32(actor + 0x1A0, crate::platform::rel(0x8080_34D0));
    platform::write_u32(actor + 0x1A4, actor as u32);
    platform::write_u32(actor + 0x1A8, 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x1AC,
        actor + 0x198,
        actor + 0x19C,
        crate::platform::rel(0x8082_F048u32)
    );
    platform::write_u32(actor + 0x194, crate::platform::rel(0x8080_3458));
    // unknown: 0x802D7AA0 initialises a small tag/vector helper.
    abi_call1!(0x802D_7AA0, actor + 0x224);
    platform::write_u32(actor + 0x338, 0);
    platform::write_u32(actor + 0x33C, 0);
    platform::write_u8(actor + 0x340, 0);
    platform::write_u8(actor + 0x341, 0);
    platform::write_u32(actor + 0x344, 0);
    platform::write_u32(actor + 0x348, 0);
    platform::write_u32(actor + 0x224, 0x8031_0ED8);
    abi_call1!(0x802D_7AA0, actor + 0x34C);
    platform::write_u32(actor + 0x34C, 0x8032_9A20);
    abi_call1!(0x802D_7AA0, actor + 0x464);
    platform::write_u32(actor + 0x578, 0);
    platform::write_u32(actor + 0x57C, 0);
    platform::write_u8(actor + 0x580, 0);
    platform::write_u8(actor + 0x581, 0);
    platform::write_u32(actor + 0x584, 0);
    platform::write_u32(actor + 0x588, 0);
    platform::write_u32(actor + 0x464, 0x8031_0ED8);
    abi_call1!(0x802D_7AA0, actor + 0x58C);
    platform::write_u32(actor + 0x58C, 0x8032_9A20);
    // observed: 0x802DCDBC is a compiler save/restore thunk; omitted.
}

/// Loads `g3d/mouse_hole.brres` and its single pane.
///
/// # Original
/// `FUN_806FF4C0`, `0x806FF4C0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ff4c0_FUN_806ff4c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - mouse-hole actor; accessor `+0x394`, resource `+0x3B0`, model
///   `+0x3B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `mouse_hole` from `g3d/mouse_hole.brres`, binds it with priority
/// `0x20` and finalises it.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and the bind sequence are explicit.
pub unsafe fn fn_806ff4c0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_383Cu32),
        crate::platform::rel(0x8080_3824u32)
    );
    platform::write_u32(actor + 0x3B0, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3B0, crate::platform::rel(0x8080_383Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3B4,
        model_binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);
    abi_call1!(0x8006_90E0, actor + 0x394);
}

/// Returns the manager's current player selector.
///
/// # Original
/// - Ghidra: `FUN_806fcf80` at `0x806FCF80` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fcf80_FUN_806fcf80.c`
///
/// # Arguments
/// * `manager` - mini-game panel manager (`0x8082F078`).
///
/// # Returns
/// The word at `manager + 0x1D0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `manager` must be readable at `+0x1D0`.
///
/// # Confidence
/// high - a single load.
pub unsafe fn fn_806fcf80(manager: usize) -> u32 {
    platform::read_u32(manager + 0x1D0)
}

/// Publishes one player's panel record into the manager slot array.
///
/// Slot `index` occupies `0x10` bytes at `manager + 0x74 + index * 0x10`; the
/// function stores the index at `+0x74`, the variant at `+0x78`, the panel
/// pointer at `+0x80`, and accumulates the two counters at `+0x70` and
/// `+0x700`. Variants `7` and `8` are counted as a pair; reaching eight of
/// them sets the `+0x704` completion flag.
///
/// # Original
/// - Ghidra: `FUN_806fcf90` at `0x806FCF90` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fcf90_FUN_806fcf90.c`
///
/// # Arguments
/// * `manager` - mini-game panel manager.
/// * `panel` - panel object stored at `+0x80` (skipped when `0`).
/// * `index` - player id; also the slot index.
/// * `variant` - variant word stored at `+0x78`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one `0x10`-byte record and increments three counters.
///
/// # Safety
/// `manager` must be live and `index` in `0..0x13`.
///
/// # Confidence
/// high - every store and the two counter updates are literal.
pub unsafe fn fn_806fcf90(manager: usize, panel: usize, index: u32, variant: u32) {
    let slot = manager + index as usize * 0x10;
    platform::write_u32(slot + 0x74, index);
    platform::write_u32(slot + 0x78, variant);
    if panel != 0 {
        platform::write_u32(slot + 0x80, panel as u32);
    }

    if (7..9).contains(&platform::read_u32(slot + 0x78)) {
        platform::write_u32(manager + 0x70, platform::read_u32(manager + 0x70) + 1);
        if platform::read_u32(slot + 0x78) == 8 {
            platform::write_u8(manager + 0x704, 1);
        }
    }
    platform::write_u32(manager + 0x700, platform::read_u32(manager + 0x700) + 1);
}

/// Resolves a player's panel slot and plays the match effect.
///
/// The target slot is `manager + player * 0x10`. The function counts the
/// round (`+0x1D8`) and the target variant (`+0x1DC`/`+0x1E0`/`+0x1E4`), then
/// scans the 19 slots at `+0x74` for a free or matching record. When none is
/// found it plays cue `0x5ED` for variants `7`/`8` (plus the `4`/`5` sequence
/// cues when the miss counters line up) or cue `0x5EB` otherwise, and reports
/// failure. When a slot is found both records are marked used, both panels are
/// notified through [`fn_806fbdc0`], and the match cue `0x5EE`/`0x5EF`/`0x5EC`
/// is played; `+0x1D5` is set when the panel counter reaches `0x12`.
///
/// # Original
/// - Ghidra: `FUN_806fcff0` at `0x806FCFF0` (788 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fcff0_FUN_806fcff0.c`
///
/// # Arguments
/// * `manager` - mini-game panel manager (`0x8082F078`).
/// * `player` - player id; the slot index is `player & 0xF`.
///
/// # Returns
/// `1` when a panel pair matched, `0` when the search failed.
///
/// # Side effects
/// Increments five counters, writes the `+0x7C` used flags, plays one of five
/// sound cues and may set `+0x1D5`/`+0x1D6`.
///
/// # Safety
/// `manager` must be live, `player` in `0..0x13`, and the sound/sequence
/// managers initialised.
///
/// # Confidence
/// medium - every branch, counter and cue is literal; the export loses both
/// arguments to the `0x802DCD74` save helper (it prints them as a 64-bit
/// return), so the `(manager, player)` order is `// inferred:` from the call
/// site in [`fn_806fba90`] and the `manager + player * 0x10` addressing.
pub unsafe fn fn_806fcff0(manager: usize, player: usize) -> u32 {
    let slot = manager + (player & 0xF) * 0x10;
    platform::write_u32(manager + 0x1D8, platform::read_u32(manager + 0x1D8) + 1);

    let kind = platform::read_i32(slot + 0x78);
    if kind == 7 {
        platform::write_u32(manager + 0x1E0, platform::read_u32(manager + 0x1E0) + 1);
    } else if kind == 8 {
        platform::write_u32(manager + 0x1E4, platform::read_u32(manager + 0x1E4) + 1);
    } else {
        platform::write_u32(manager + 0x1DC, platform::read_u32(manager + 0x1DC) + 1);
    }

    let mut candidate = manager;
    let mut remaining = 0x13i32;
    while platform::read_i32(candidate + 0x74) == -1
        || platform::read_i32(candidate + 0x74) == platform::read_i32(slot + 0x74)
        || platform::read_u8(candidate + 0x7C) != 0
        || platform::read_u8(candidate + 0x7D) == 0
        || platform::read_i32(slot + 0x78) != platform::read_i32(candidate + 0x78)
    {
        candidate += 0x10;
        remaining -= 1;
        if remaining == 0 {
            let owner = platform::read_u32(slot + 0x80) as usize;
            let kind = platform::read_i32(slot + 0x78);
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, (owner + 0xAC) as u32);

            if kind == 7 || kind == 8 {
                abi_call4!(
                    0x8019_8C30,
                    platform::read_u32(0x8042_9D60),
                    0x5ED,
                    sample.as_ptr() as u32,
                    0
                );
                crate::platform::in_frame(crate::platform::rel(0x806F_BF90u32), || fn_806fbf90(owner, kind as u32));

                let misses7 = platform::read_u32(manager + 0x1E0);
                let misses8 = platform::read_u32(manager + 0x1E4);
                if (misses7 == 0 && misses8 == 1) || (misses7 == 1 && misses8 == 0) {
                    abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 4);
                } else if misses7 == 1 && misses8 == 1 {
                    abi_call2!(0x8019_BED0, platform::read_u32(0x8042_A4A8), 5);
                }
            } else {
                abi_call4!(
                    0x8019_8C30,
                    platform::read_u32(0x8042_9D60),
                    0x5EB,
                    sample.as_ptr() as u32,
                    0
                );
            }

            if 0x12 - platform::read_i32(manager + 0x70)
                <= platform::read_i32(manager + 0x1DC)
            {
                platform::write_u8(manager + 0x1D5, 1);
            }
            return 0;
        }
    }

    platform::write_u8(candidate + 0x7C, 1);
    platform::write_u8(slot + 0x7C, 1);
    crate::platform::in_frame(crate::platform::rel(0x806F_BDC0u32), || fn_806fbdc0(platform::read_u32(candidate + 0x80) as usize));
    crate::platform::in_frame(crate::platform::rel(0x806F_BDC0u32), || fn_806fbdc0(platform::read_u32(slot + 0x80) as usize));

    let kind = platform::read_i32(slot + 0x78);
    let candidate_kind = platform::read_i32(candidate + 0x78);
    let owner = platform::read_u32(slot + 0x80) as usize;
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, (owner + 0xAC) as u32);

    if kind == 7 && candidate_kind == 7 {
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x5EE,
            sample.as_ptr() as u32,
            0
        );
        platform::write_u8(manager + 0x1D6, 1);
    } else if kind == 8 && candidate_kind == 8 {
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x5EF,
            sample.as_ptr() as u32,
            0
        );
        platform::write_u8(manager + 0x1D6, 1);
    } else {
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x5EC,
            sample.as_ptr() as u32,
            0
        );
        fn_806fd310(manager, kind as u32);
    }

    if 0x12 - platform::read_i32(manager + 0x70) <= platform::read_i32(manager + 0x1DC) {
        platform::write_u8(manager + 0x1D5, 1);
    }
    1
}

/// Counts one resolved match against the manager's per-variant statistics.
///
/// Increments the total at `+0x1E8` and then exactly one of the six counters at
/// `+0x1EC`, `+0x1F0`, `+0x1F4`, `0x1FC`, `0x200` or `0x204`, selected by the
/// variant argument. Variants `6` and `4` are tested before `1` and `3`, so the
/// branch order of the export is preserved.
///
/// # Original
/// - Ghidra: `FUN_806fd310` at `0x806FD310` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fd310_FUN_806fd310.c`
///
/// # Arguments
/// * `manager` - mini-game panel manager.
/// * `variant` - resolved variant (`0`..`6`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Increments the total and one variant counter.
///
/// # Safety
/// `manager` must be writable at `+0x1E8..+0x204`.
///
/// # Confidence
/// high - every counter and comparison is literal.
pub unsafe fn fn_806fd310(manager: usize, variant: u32) {
    platform::write_u32(manager + 0x1E8, platform::read_u32(manager + 0x1E8) + 1);
    match variant {
        0 => platform::write_u32(manager + 0x1EC, platform::read_u32(manager + 0x1EC) + 1),
        2 => platform::write_u32(manager + 0x1F0, platform::read_u32(manager + 0x1F0) + 1),
        5 => platform::write_u32(manager + 0x1F4, platform::read_u32(manager + 0x1F4) + 1),
        6 => platform::write_u32(manager + 0x204, platform::read_u32(manager + 0x204) + 1),
        4 => platform::write_u32(manager + 0x1FC, platform::read_u32(manager + 0x1FC) + 1),
        1 => platform::write_u32(manager + 0x200, platform::read_u32(manager + 0x200) + 1),
        3 => platform::write_u32(manager + 0x1F8, platform::read_u32(manager + 0x1F8) + 1),
        _ => {}
    }
}

/// Clears the two cursor-command slots on the owning player.
///
/// # Original
/// - Ghidra: `FUN_806fd3d0` at `0x806FD3D0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fd3d0_FUN_806fd3d0.c`
///
/// # Arguments
/// * `manager` - mini-game panel manager; the player id is at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005F900(player)` and, when it returns an object, its vtable slot
/// `+0x434` twice with commands `0x45` and `0x46`.
///
/// # Safety
/// The player id must be valid and the player's vtable must contain slot
/// `+0x434`.
///
/// # Confidence
/// high - the lookup, the two calls and both command ids are literal.
pub unsafe fn fn_806fd3d0(manager: usize) {
    let player = abi_call1!(0x8005_F900, platform::read_u32(manager + 0x208)) as usize;
    if player != 0 {
        let dispatch = ptr_at(ptr_at(player + 0x60) + 0x434);
        abi_call3!(dispatch, player as u32, 0x45, 0);
        abi_call3!(dispatch, player as u32, 0x46, 0);
    }
}

/// Starts or finishes the panel fade-out sequence.
///
/// The sequence only runs when the manager has more than one panel
/// (`+0x210 > 1`) and neither completion flag `+0x1D5`/`+0x1D6` is set.
/// A `mode` of `0` arms the fade by setting `+0x6A1`; any other mode sets
/// `+0x220`, writes the alpha `0xFF` to `+0x6A2`, pushes a white colour through
/// the layout's slot `+0x58`, flushes it with `0x8016CFD0`, clears the player's
/// cursor slots through [`fn_806fd3d0`] and, when the player object exists,
/// releases its `+0x14D4` handle and recolours the cursor through
/// [`fn_806fd510`].
///
/// # Original
/// - Ghidra: `FUN_806fd440` at `0x806FD440` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fd440_FUN_806fd440.c`
///
/// # Arguments
/// * `manager` - mini-game panel manager.
/// * `mode` - `0` arms the fade, anything else starts it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the fade flags/alpha, calls one virtual slot, `0x8016CFD0`,
/// `0x800B4C70` and the two helpers above.
///
/// # Safety
/// `manager` must be live, the layout at `+0x224` initialised, and the player
/// id at `+0x208` valid when mode is non-zero.
///
/// # Confidence
/// medium - every store and call is literal; the fade-staging meaning of
/// `+0x6A1`/`+0x6A2` is `// inferred:` from [`fn_806fd6e0`], which consumes the
/// same two bytes.
pub unsafe fn fn_806fd440(manager: usize, mode: u32) {
    if platform::read_i32(manager + 0x210) <= 1
        || platform::read_u8(manager + 0x1D5) != 0
        || platform::read_u8(manager + 0x1D6) != 0
    {
        return;
    }

    if mode == 0 {
        platform::write_u8(manager + 0x6A1, 1);
        return;
    }

    platform::write_u8(manager + 0x220, 1);
    platform::write_u8(manager + 0x6A2, 0xFF);

    let dispatch = ptr_at(ptr_at(manager + 0x224) + 0x58);
    abi_call6!(
        dispatch,
        (manager + 0x224) as u32,
        0xFF,
        0xFF,
        0xFF,
        0xFF,
        3
    );
    abi_call1!(0x8016_CFD0, manager + 0x224);
    crate::platform::in_frame(crate::platform::rel(0x806F_D3D0u32), || fn_806fd3d0(manager));

    let player = abi_call1!(0x8005_F900, platform::read_u32(manager + 0x208)) as usize;
    if player != 0 {
        // unknown: 0x800B4C70 releases the player's cursor handle.
        abi_call1!(0x800B_4C70, platform::read_u32(player + 0x14D4));
        crate::platform::in_frame(crate::platform::rel(0x806F_D510u32), || fn_806fd510(manager));
    }
}

/// Resets the player-cursor state and returns `1`.
///
/// Clears the byte cells `+0x1D4..+0x1D6` and `+0x6A0`, the word cells
/// `+0x1D8`, `+0x1E0`, `+0x1E4`, `+0x1DC`, `+0x1E8`, then burns
/// `rand_mod(1000)` draws, stores `rand_mod(6)` at `+0x1D0`, stores the active
/// player count at `+0x210`, stores `rand_mod(count)` at `+0x208`, resolves it
/// through `0x806FE290` into `+0x208`/`+0x20C`, and clears the remaining
/// counters.
///
/// # Original
/// - Ghidra: `FUN_806fcdf0` at `0x806FCDF0` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fcdf0_FUN_806fcdf0.c`
///
/// # Arguments
/// * `this` - cursor object: state bytes at `+0x1D4`, counters at `+0x1EC`.
///
/// # Returns
/// Always `1` (the `li r3,1` at `0x806FCE98` is never clobbered).
///
/// # Side effects
/// Six `rand_mod` draws (plus the warm-up loop), two player-count/probe calls
/// and the field clears listed above.
///
/// # Safety
/// `this` must be a live cursor; `[0x80354E60]` must be initialised because
/// `0x8005FEF0` and `0x806FE290` walk the player table.
///
/// # Confidence
/// medium - every store and call is literal (including the interim store of the
/// raw draw at `+0x208`); the return type and the `rand(1000)` loop's purpose
/// are inferred, so they stay commented.
pub unsafe fn fn_806fcdf0(this: usize) -> u32 {
    platform::write_u8(this + 0x1D4, 0);
    platform::write_u8(this + 0x1D5, 0);
    platform::write_u8(this + 0x1D6, 0);
    platform::write_u32(this + 0x1D8, 0);
    platform::write_u32(this + 0x1E0, 0);
    platform::write_u32(this + 0x1E4, 0);
    platform::write_u32(this + 0x1DC, 0);
    platform::write_u32(this + 0x1E8, 0);
    platform::write_u8(this + 0x6A0, 0);

    // unknown: the warm-up loop burns `rand_mod(1000)` draws for an unrecorded
    // reason; the count itself comes from the same generator.
    let warmup = abi_call1!(0x800B_2ED0, 1000u32);
    let mut draw = 0u32;
    while draw < warmup {
        abi_call1!(0x800B_2ED0, 1000u32);
        draw += 1;
    }

    platform::write_u32(this + 0x1D0, abi_call1!(0x800B_2ED0, 6u32));
    let count = call0_ret(0x8005_FEF0);
    platform::write_u32(this + 0x210, count);
    let index = abi_call1!(0x800B_2ED0, count);
    // observed: the raw draw is stored before the probe; the probe receives
    // `this`, so the interim value is observable.
    platform::write_u32(this + 0x208, index);
    let resolved = abi_call2!(crate::platform::rel(0x806F_E290), this, index);
    platform::write_u32(this + 0x208, resolved);
    platform::write_u32(this + 0x20C, resolved);

    platform::write_u8(this + 0x220, 0);
    platform::write_u8(this + 0x460, 0);
    platform::write_u8(this + 0x6A1, 0);
    platform::write_u8(this + 0x6A2, 0xFF);
    platform::write_u32(this + 0x214, 0);
    platform::write_u32(this + 0x218, 0);
    platform::write_u32(this + 0x21C, 7);
    platform::write_u32(this + 0x700, 0);
    platform::write_u32(this + 0x70, 0);
    platform::write_u8(this + 0x704, 0);
    platform::write_u32(this + 0x1EC, 0);
    platform::write_u32(this + 0x1F0, 0);
    platform::write_u32(this + 0x1F4, 0);
    platform::write_u32(this + 0x1F8, 0);
    platform::write_u32(this + 0x1FC, 0);
    platform::write_u32(this + 0x200, 0);
    platform::write_u32(this + 0x204, 0);
    1
}

/// Releases a wire-mesh object through its own pair of helpers.
///
/// Same shape as [`fn_80681480`] but with a different callee pair: it calls
/// `0x800642B0(this, 0)` when `this` is non-null and `0x80162920(this, 0)` when
/// `count` is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806ff3f0` at `0x806FF3F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff3f0_FUN_806ff3f0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `count` - release size; the second helper runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Up to two release calls on the wire-mesh allocator.
///
/// # Safety
/// `this` must be null or a live wire-mesh object.
///
/// # Confidence
/// high - the guard, both calls and the `li r4,0` are literal; the wire-mesh
/// role is inferred from the callee pair used by the wave-11 analysis.
pub unsafe fn fn_806ff3f0(this: usize, count: i32) -> usize {
    if this != 0 {
        // unknown: 0x800642B0(this, 0) is the first release step.
        abi_call2!(0x8006_42B0, this, 0);
        if count > 0 {
            // unknown: 0x80162920(this, 0) is the mesh allocator's free entry.
            abi_call2!(0x8016_2920, this, 0);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Wave 137: class-B pool close-out (0x80600AD0..0x806FF700)
// ---------------------------------------------------------------------------

/// Destroys the `+0x18` sub-object and optionally releases the container.
///
/// Same teardown as [`fn_806357e0`]: for any non-null object the interface at
/// `+0x18` is destroyed through `0x8015F9F0(this+0x18, 0)`, and the storage is
/// released through `0x802B9280` only when `free` is positive.
///
/// # Original
/// - Ghidra: `FUN_806fcca0` at `0x806FCCA0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fcca0_FUN_806fcca0.c`
///
/// # Arguments
/// * `this` - object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object whose `+0x18` sub-object was built.
///
/// # Confidence
/// high - word-for-word the merged [`fn_806357e0`] plus one dead `beq` at
/// `0x806FCCC4` (the compiler's duplicated `this == 0` test), which is not
/// modelled because `cr0` still holds the first test's result there.
pub unsafe fn fn_806fcca0(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: `addic. r3,r3,24` at 0x806FCCC8 folds the sub-object into
        // the same null test; the guard is kept as the twin writes it.
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Releases a state object without running its name destructor.
///
/// # Original
/// - Ghidra: `FUN_806fcc60` at `0x806FCC60` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fcc60_FUN_806fcc60.c`
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the calling allocator.
///
/// # Confidence
/// high - the two guards and the single call are literal, and the release
/// helper receives entry `r3` (the only `r3` write is `or r31,r3,r3`).
pub unsafe fn fn_806fcc60(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        // observed: byte-for-byte twin of `fn_80651350`; only the `bl`
        // displacement differs (`0x4BBBC5FD` here, `0x4BC67F0D` there).
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Second release-only wrapper of the `0x806FCC60` shape.
///
/// # Original
/// - Ghidra: `FUN_806fcd70` at `0x806FCD70` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fcd70_FUN_806fcd70.c`
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the calling allocator.
///
/// # Confidence
/// high - identical to [`fn_806fcc60`] except the `bl` displacement
/// (`0x4BBBC4ED`), so it is a sibling table entry, not a relocated copy.
pub unsafe fn fn_806fcd70(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Third release-only wrapper of the `0x806FCC60` shape.
///
/// # Original
/// - Ghidra: `FUN_806fcdb0` at `0x806FCDB0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fcdb0_FUN_806fcdb0.c`
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the calling allocator.
///
/// # Confidence
/// high - identical to [`fn_806fcc60`] except the `bl` displacement
/// (`0x4BBBC4AD`).
pub unsafe fn fn_806fcdb0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Tears down the `+0x3C0` sub-object and reports success.
///
/// # Original
/// - Ghidra: `FUN_806ff700` at `0x806FF700` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff700_FUN_806ff700.c`
///
/// # Arguments
/// * `this` - actor owning the sub-object at `+0x3C0`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x8007F950(this+0x3C0)` (the same reset helper used at `+0x5AC` by
/// [`fn_806e7f20`] and [`fn_806e9250`]).
///
/// # Safety
/// `this` must be a live object with a constructed `+0x3C0` sub-object.
///
/// # Confidence
/// high - the receiver arithmetic, the single call and the literal `li r3,1`
/// are the whole body.
pub unsafe fn fn_806ff700(this: usize) -> u32 {
    // unknown: 0x8007F950 resets one sub-object; the same helper is called on
    // other offsets elsewhere in this module.
    abi_call1!(0x8007_F950, this + 0x3C0);
    1
}

/// Constructs one `0x166`-register object in place and stores it in the global
/// manager slot.
///
/// # Original
/// - Ghidra: `FUN_806fca20` at `0x806F_CA20` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fca20_FUN_806fca20.c`
///
/// # Arguments
/// * `this` - zeroed object supplied by the caller.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor `0x8006_4110` (r3 holds `this` at the `bl`),
/// installs vtable `0x8080_3330` at `+0x60`, and stores
/// `0x8016_2B00(0x166, this, 0, 0)` in `0x8082_F078`.
///
/// # Safety
/// `this` must be a writable zeroed object and the base constructor and
/// registrar must be initialised.
///
/// # Confidence
/// high - the vtable literal, the register size `0x166`, the global address and
/// the four register arguments are all explicit; the body is the same idiom as
/// [`fn_806f8ad0`].
pub unsafe fn fn_806fca20(this: usize) -> usize {
    // observed: the raw words still hold `this` in r3 at the `bl 0x8006_4110`.
    abi_call1!(0x8006_4110, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8080_3330));
    platform::write_u32(
        crate::platform::rel(0x8082_F078),
        abi_call4!(0x8016_2B00, 0x166, this as u32, 0, 0),
    );
    this
}

/// Links one object into the list at `this + 0x0C` unless the object rejects
/// itself.
///
/// # Original
/// - Ghidra: `FUN_806febb0` at `0x806F_EBB0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806febb0_FUN_806febb0.c`
///
/// # Arguments
/// * `this` - list owner; link word at `+0x0C`.
/// * `object` - candidate object whose vtable slot `+0x0C` is queried first.
///
/// # Returns
/// `this + 4` on success, or `0` when the object's slot `+0x0C` returns
/// non-zero.
///
/// # Side effects
/// One virtual call; on success writes the candidate pointer to `this + 0x0C`.
///
/// # Safety
/// Both pointers must be live and `object`'s vtable must contain a valid `+0x0C`
/// slot.
///
/// # Confidence
/// high - the vtable-at-zero slot `+0x0C`, the `+0x0C` store and both return
/// values are explicit in the raw words.
pub unsafe fn fn_806febb0(this: usize, object: usize) -> usize {
    if vmethod0(object, 0x0C) != 0 {
        return 0;
    }
    platform::write_u32(this + 0x0C, object as u32);
    this + 4
}

/// Advances the two-phase alternating timer used by the `+0x394` object.
///
/// Phase `0` counts `+0x394` down; when it reaches zero the timer reloads
/// `+0x398` with `0x78` and switches to phase `1`. Phase `1` counts `+0x398`
/// down and, at zero, reloads `+0x394` with `0x78` and switches back to phase
/// `0`.
///
/// # Original
/// - Ghidra: `FUN_806ff390` at `0x806F_F390` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ff390_FUN_806ff390.c`
///
/// # Arguments
/// * `this` - owner; phase `+0x39C`, counters `+0x394`/`+0x398`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements one counter and may rewrite both counters and the phase.
///
/// # Safety
/// `this + 0x394..+0x3A0` must be writable.
///
/// # Confidence
/// high - every load, `addic.`/`bgtlr` early exit, the `0x78` reload and both
/// phase ids are literal; any other phase value returns immediately.
pub unsafe fn fn_806ff390(this: usize) {
    let phase = platform::read_i32(this + 0x39C);
    if phase == 0 {
        let remaining = platform::read_i32(this + 0x394) - 1;
        platform::write_u32(this + 0x394, remaining as u32);
        if remaining > 0 {
            return;
        }
        platform::write_u32(this + 0x398, 0x78);
        platform::write_u32(this + 0x39C, 1);
        return;
    }
    if phase != 1 {
        return;
    }
    let remaining = platform::read_i32(this + 0x398) - 1;
    platform::write_u32(this + 0x398, remaining as u32);
    if remaining > 0 {
        return;
    }
    platform::write_u32(this + 0x394, 0x78);
    platform::write_u32(this + 0x39C, 0);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806fed20` at `0x806FED20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fed20_FUN_806fed20.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806fed20` at `0x806FED20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fed20_FUN_806fed20.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806fed20(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806fed50` at `0x806FED50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fed50_FUN_806fed50.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806fed50` at `0x806FED50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fed50_FUN_806fed50.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806fed50(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0xC)
}
