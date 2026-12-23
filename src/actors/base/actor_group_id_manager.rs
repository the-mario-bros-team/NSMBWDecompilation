//! `dActorGroupIdMng_c`: 1 function.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorGroupIdMngCBlock, DActorGroupIdMngCNode, DActorGroupIdMngCRecord};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x800661C0 - find a matching record, else create one
// ---------------------------------------------------------------------------

/// Walks the record list and returns as soon as a record matches; when the walk
/// runs off the end, creates the record with [`hash_d824959_f_6_ac811_a5`].
///
/// The four match keys are the block's `u16` at `+0x02`, the block's `u16` at
/// `+0x04`, the `id` word and the `mode` byte. In the freshly created node those
/// live at `+0x0E`, `+0x10`, `+0x1C` and `+0x20`, i.e. at `+0x02`/`+0x04` of
/// the copied block at `+0x0C` - which is why the node's `+0x08` payload
/// pointer is the node itself.
///
/// The export declares four parameters because the fifth, `extra`, is only
/// forwarded: the tail branch at `0x80066210` reuses the caller's `r7`. The
/// only call site in the image (`0x80068304`) sets all five registers, so the
/// fifth parameter is real.
///
/// # Original
/// - Ghidra: `FUN_800661c0` at `0x800661C0` (84 bytes)
/// - Symbol: `dActorGroupIdMng_c::process(sMapActorData*, int, unsigned char, int)`
/// - Evidence: `work/ghidra/main-gb/export/800661c0_FUN_800661c0.c`
/// - observed: the body ends on `b 0x80066120` at `0x80066210`, exactly 84
///   bytes in. The `blr` at `0x80066214` is unreachable and is not part of the
///   function; the next entry starts at `0x80066220`.
///
/// # Arguments
/// Same as [`hash_d824959_f_6_ac811_a5`]: `owner` is forwarded but never read, `block` is the
/// parameter block to compare and copy, `id`/`mode`/`extra` are the remaining
/// keys and payload.
///
/// # Returns
/// Nothing. Both exits (match found, record created) return no value.
///
/// # Side effects
/// Reads the whole list; may allocate and push one node.
///
/// # Safety
/// `block` must be readable for `0x1C` bytes and the list must be well formed.
///
/// # Confidence
/// high - the walk, the four unsigned compares and the tail call are literal.
/// The `u16` keys are only known as offsets.
pub unsafe fn d_actor_group_id_mng_process(owner: u32, block: usize, id: u32, mode: u32, extra: u32) {
    let mut node = platform::read_u32(RECORD_LIST_80429D38_F) as usize;
    loop {
        if node == 0 {
            hash_d824959_f_6_ac811_a5(owner, block, id, mode, extra);
            return;
        }
        let record = DActorGroupIdMngCNode::at(node).unk_8() as usize;
        node = DActorGroupIdMngCNode::at(node).unk_4() as usize;
        if DActorGroupIdMngCBlock::at(block).unk_2() == DActorGroupIdMngCRecord::at(record).unk_e()
            && DActorGroupIdMngCBlock::at(block).unk_4() == DActorGroupIdMngCRecord::at(record).unk_10()
            && id == DActorGroupIdMngCRecord::at(record).unk_1c()
            && mode == DActorGroupIdMngCRecord::at(record).unk_20() as u32
        {
            return;
        }
    }
}
