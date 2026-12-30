//! Host allocation metadata for a fixed address range.

use crate::interrupts::InterruptMask;
use crate::os_state::read_count;
use crate::ram_alarm_cancel::{arithmetic, plain, reserve_span, run_interrupt, stack_frame, word};
use crate::ram_init::{HEAP_LIST_INIT, HEAP_LIST_INIT_BLR};
use crate::ram_thread_wake::{
    effective_address, is_running_thread, ram_store, Store, THREAD_BYTES,
};
use crate::CURRENT_THREAD;
use guest_cpu::{Cpu, MSR_EE};
use guest_mem::snap::{Snap, Snapshot};
use guest_mem::Mem;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// Resolves the SDA word used by a verified `OSSetCurrentHeap` leaf.
pub(super) fn current_heap_slot(mem: &Mem, entry: u32, sda: u32) -> Option<u32> {
    if entry & 3 != 0 {
        return None;
    }
    let code = mem.ram(entry, 16)?;
    let [first, second, third, ret] = code.as_chunks::<4>().0 else {
        return None;
    };
    let [first, second, third, ret] = [*first, *second, *third, *ret].map(u32::from_be_bytes);
    let displacement = second & 0xffff;
    let old = (first >> 21) & 31;
    let new = (third >> 21) & 31;
    // lwz scratch,d(r13); stw r3,d(r13); mr r3,scratch
    let keep_old = matches!(old, 0 | 4..=12)
        && first == (0x800d_0000 | old << 21 | displacement)
        && second == (0x906d_0000 | displacement)
        && third == (0x7c03_0378 | old << 21 | old << 11);
    // mr scratch,r3; lwz r3,d(r13); stw scratch,d(r13)
    let keep_new = matches!(new, 0 | 4..=12)
        && first == (0x7c60_1b78 | new << 16)
        && second == (0x806d_0000 | displacement)
        && third == (0x900d_0000 | new << 21 | displacement);
    if ret != 0x4e80_0020 || !(keep_old || keep_new) {
        return None;
    }
    let slot = sda.wrapping_add_signed(displacement as i16 as i32);
    if slot & 3 != 0 {
        return None;
    }
    let code = code.as_ptr_range();
    let word = mem.ram(slot, 4)?.as_ptr_range();
    if code.start.addr() < word.end.addr() && word.start.addr() < code.end.addr() {
        return None;
    }
    Some(slot)
}

/// Changes the current guest heap handle and returns the previous guest word.
pub(super) fn set_current_guest_heap(
    mem: &mut Mem,
    entry: u32,
    sda: u32,
    handle: u32,
) -> Option<u32> {
    let slot = current_heap_slot(mem, entry, sda)?;
    let previous = mem.read_u32(slot).ok()?;
    mem.write_u32(slot, handle).ok()?;
    Some(previous)
}

/// Reads the raw size word of an expandable-heap block through the current
/// `MEMGetSizeForMBlockExpHeap` leaf.
pub(super) fn exp_heap_block_size(mem: &Mem, entry: u32, block: u32) -> Option<u32> {
    const CODE: [u8; 8] = [
        0x80, 0x63, 0xff, 0xf4, // lwz r3,-12(r3)
        0x4e, 0x80, 0x00, 0x20, // blr
    ];
    if entry & 3 != 0 || mem.ram(entry, CODE.len())? != CODE {
        return None;
    }
    let word = mem.ram(block.wrapping_sub(12), 4)?;
    Some(u32::from_be_bytes(word.try_into().unwrap()))
}

#[rustfmt::skip]
const UNIT_HEAP_FREE_CODE: [u32; 28] = [
    0x9421_fff0, 0x7c08_02a6, 0x2c04_0000, 0x9001_0014, // frame, LR and null comparison
    0x93e1_000c, 0x7c9f_2378, 0x93c1_0008, 0x7c7e_1b78, // save r31/r30
    0x4182_0038, 0x8003_0038, 0x5400_077b, 0x4182_000c, // skip null and unlocked paths
    0x3863_0020, 0x4800_0001, // addi r3,r3,0x20; bl lock
    0x801e_003c, 0x901f_0000, 0x801e_0038, 0x93fe_003c, // link then publish head
    0x5400_077b, 0x4182_000c, 0x387e_0020, 0x4800_0001, // test flag and bl unlock
    0x8001_0014, 0x7c08_03a6, 0x83c1_0008, 0x83e1_000c, // independent restores after loading LR
    0x3821_0010, 0x4e80_0020, // pop frame; blr
];

pub(super) const UNIT_HEAP_FREE_BLR: u32 = (UNIT_HEAP_FREE_CODE.len() as u32 - 1) * 4;

/// Upper bound used to leave hardware polls to PowerPC during exact lockstep.
pub(super) const UNIT_HEAP_FREE_MAX_CYCLES: u64 = UNIT_HEAP_FREE_CODE.len() as u64;

/// Resolves the stack frame and old head for a null or unlocked unit-heap free.
/// The caller supplies the live allocation. The lane checks the RAM and block
/// boundaries it relies on before any write.
pub(super) fn unit_heap_free_inputs(mem: &Mem, entry: u32, gprs: &[u32; 32]) -> Option<(u32, u32)> {
    let (sp, heap, node) = (gprs[1], gprs[3], gprs[4]);
    if (entry | sp) & 3 != 0 {
        return None;
    }
    let code = mem.ram(entry, UNIT_HEAP_FREE_CODE.len() * 4)?;
    let mut words = [0; UNIT_HEAP_FREE_CODE.len()];
    for (word, bytes) in words.iter_mut().zip(code.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    // The two relative calls never run on the supported path. Their target
    // displacements vary by build. After lwz r0, the epilogue restores commute.
    words[13] &= 0xfc00_0003;
    words[21] &= 0xfc00_0003;
    words[23..26].sort_unstable();
    if words != UNIT_HEAP_FREE_CODE {
        return None;
    }
    let frame = sp.checked_sub(0x10)?;
    let stack = mem.ram(frame, 0x18)?;
    if ram_overlap(code, stack) {
        return None;
    }
    if node == 0 {
        return Some((frame, 0));
    }
    let heap = UnitHeapRam::unlocked(mem, heap)?;
    if !heap.contains_raw(node)
        || heap.head == node
        || (heap.head != 0 && !heap.contains_raw(heap.head))
    {
        return None;
    }
    let link = mem.ram(node, 4)?;
    if ram_overlap(heap.descriptor, code)
        || ram_overlap(heap.descriptor, stack)
        || ram_overlap(link, code)
        || ram_overlap(link, stack)
    {
        return None;
    }
    Some((frame, heap.head))
}

const MAX_UNIT_FREE_NODES: usize = 1024;

struct UnitHeapRam<'a> {
    descriptor: &'a [u8],
    arena: &'a [u8],
    bounds: Range<u32>,
    stride: u32,
    flags: u32,
    head: u32,
}

impl<'a> UnitHeapRam<'a> {
    fn unlocked(mem: &'a Mem, heap: u32) -> Option<Self> {
        if heap == 0 || heap & 3 != 0 {
            return None;
        }
        let descriptor = mem.ram(heap, 0x44)?;
        let word = |at| u32::from_be_bytes(descriptor[at..at + 4].try_into().unwrap());
        let flags = word(0x38);
        if word(0) != u32::from_be_bytes(*b"UNTH") || flags & 4 != 0 {
            return None;
        }
        let (start, end, stride) = (word(0x18), word(0x1c), word(0x40));
        let size = end.checked_sub(start)?;
        if stride < 4 || (stride | start) & 3 != 0 || !size.is_multiple_of(stride) {
            return None;
        }
        let arena = mem.ram(start, size as usize)?;
        if ram_overlap(arena, descriptor) {
            return None;
        }
        Some(Self {
            descriptor,
            arena,
            bounds: start..end,
            stride,
            flags,
            head: word(0x3c),
        })
    }

    fn contains_raw(&self, pointer: u32) -> bool {
        self.bounds.contains(&pointer) && (pointer - self.bounds.start).is_multiple_of(self.stride)
    }

    fn checked_next(&self, mem: &Mem) -> Option<u32> {
        let mut next = 0;
        self.walk_free_list(mem, |node, link| {
            if node == self.head {
                next = link;
            }
        })?;
        Some(next)
    }

    fn walk_free_list(&self, mem: &Mem, mut visit: impl FnMut(u32, u32)) -> Option<u32> {
        let stride = self.stride as usize;
        let mut node = self.head;
        let mut visited = BTreeSet::new();
        for _ in 0..(self.arena.len() / stride).min(MAX_UNIT_FREE_NODES) {
            if node == 0 {
                break;
            }
            let block = mem.ram(node, stride)?;
            let offset = block
                .as_ptr()
                .addr()
                .checked_sub(self.arena.as_ptr().addr())?;
            if offset.checked_add(stride)? > self.arena.len()
                || !offset.is_multiple_of(stride)
                || node & 3 != 0
                || !visited.insert(offset)
            {
                return None;
            }
            let next = u32::from_be_bytes(block[..4].try_into().unwrap());
            visit(node, next);
            node = next;
        }
        (node == 0).then_some(visited.len() as u32)
    }
}

fn ram_overlap(left: &[u8], right: &[u8]) -> bool {
    let left = left.as_ptr_range();
    let right = right.as_ptr_range();
    left.start.addr() < right.end.addr() && right.start.addr() < left.end.addr()
}

/// Mirrors the frame stores and publishes the freed unit after writing its link.
pub(super) fn free_unit_heap(mem: &mut Mem, entry: u32, gprs: &[u32; 32], lr: u32) -> Option<u32> {
    let (frame, head) = unit_heap_free_inputs(mem, entry, gprs)?;
    for (offset, value) in [(0, gprs[1]), (0x14, lr), (0x0c, gprs[31]), (8, gprs[30])] {
        mem.write_u32(frame + offset, value)
            .expect("validated unit heap frame");
    }
    let (heap, node) = (gprs[3], gprs[4]);
    if node != 0 {
        mem.write_u32(node, head).expect("validated unit heap link");
        mem.write_u32(heap + 0x3c, node)
            .expect("validated unit heap head");
    }
    Some(heap)
}

/// The E1 MEMAllocFromUnitHeap body and its original optional zero-fill target.
const UNIT_ALLOC_BYTES: u32 = 148;
const UNIT_CREATE_ENTRY: u32 = 0x801d_5180;
const UNIT_CREATE_BYTES: u32 = 348;
const MAX_UNIT_CREATE_BLOCKS: u32 = 128;
const UNIT_FREE_COUNT_BYTES: u32 = 120;
const HEAP_MEMSET: u32 = 0x8000_46b4;
const EXP_FREE_BYTES: u32 = 124;
const EXP_ALLOCATABLE_BYTES: u32 = 216;
const EXP_ADJUST_BYTES: u32 = 216;
const EXP_RESIZE_CALL_ENTRY: u32 = 0x801d_4510;
const EXP_RESIZE_BYTES: u32 = 508;
const EXP_RESIZE_RECYCLE_CALL: u32 = 0x801d_46ac;
const EXP_FREE_CALL_ENTRY: u32 = 0x801d_4710;
const EXP_FREE_CALL_BYTES: u32 = 196;
const EXP_FREE_RECYCLE_CALL: u32 = EXP_FREE_CALL_ENTRY + 0x94;
const EXP_ALLOC_FRONT_ENTRY: u32 = 0x801d_4060;
const EXP_ALLOC_FRONT_BYTES: u32 = 220;
const EXP_ALLOC_TAIL_ENTRY: u32 = 0x801d_4140;
const EXP_ALLOC_TAIL_BYTES: u32 = 200;
#[rustfmt::skip]
pub(super) const E1_TAIL: [u32; 50] = [
    0x9421fff0, 0x7c0802a6, 0x3863003c, 0x7c862378, 0x90010014, 0x3805ffff, 0x7c0800f8,
    0x39800000, 0x93e1000c, 0x3be0ffff, 0x93c10008, 0xa0a30012, 0x81630004, 0x54a007fe,
    0x38a00000, 0x7c000034, 0x540ad97e, 0x48000048, 0x812b0004, 0x38eb0010, 0x7c093a14,
    0x7c040050, 0x7d1e0038, 0x7c07f051, 0x41800028, 0x7c1f4840, 0x40810020, 0x2c0a0000,
    0x7d6c5b78, 0x7d3f4b78, 0x7fc5f378, 0x40820018, 0x7c092040, 0x41820010, 0x816b0008,
    0x2c0b0000, 0x4082ffb8, 0x2c0c0000, 0x41820014, 0x7d846378, 0x38e00001, 0x4bfffc4d,
    0x48000008, 0x38600000, 0x80010014, 0x83e1000c, 0x83c10008, 0x7c0803a6, 0x38210010,
    0x4e800020,
];
const FRAME_RESTORE_BYTES: u32 = 180;
const FRAME_ADJUST_BYTES: u32 = 132;
const FRAME_CREATE_ENTRY: u32 = 0x801d_4b80;
const FRAME_CREATE_BYTES: u32 = 132;
const HEAP_INIT_ENTRY: u32 = 0x801d_39c0;
const HEAP_INIT_BYTES: u32 = 448;
const HEAP_INIT_SAVE_BYTES: u32 = 24;
const HEAP_FINALIZE_ENTRY: u32 = 0x801d_3b80;
const HEAP_FINALIZE_BYTES: u32 = 364;
const HEAP_LIST_APPEND_ENTRY: u32 = 0x801d_55e0;
const HEAP_LIST_APPEND_BYTES: u32 = 112;
const HEAP_LIST_REMOVE_ENTRY: u32 = 0x801d_5650;
const HEAP_LIST_REMOVE_BYTES: u32 = 108;
const HEAP_LIST_MAX_NODES: u16 = 128;
const FRAME_ALLOC_BYTES: u32 = 288;
const FRAME_FREE_ENTRY: u32 = 0x801d_4d60;
const FRAME_FREE_BYTES: u32 = 160;
const FRAME_CAPACITY_ENTRY: u32 = 0x801d_4e00;
const FRAME_CAPACITY_BYTES: u32 = 120;
const FRAME_RECORD_ENTRY: u32 = 0x801d_4e80;
const FRAME_RECORD_BYTES: u32 = 212;
const FRAME_RECORD_SAVE_GPRS: u32 = 0x802d_cd74;
const FRAME_RECORD_RESTORE_GPRS: u32 = 0x802d_cdc0;
const FRAME_RECORD_RESTORE_WORDS: u32 = 9;
const EXP_CARVE_ENTRY: u32 = 0x801d_3e30;
const EXP_CARVE_BYTES: u32 = 556;
const EXP_CREATE_ENTRY: u32 = 0x801d_4380;
const EXP_CREATE_BYTES: u32 = 176;
const RESIZE_SAVE_GPRS: u32 = 0x802d_cd70;
const RESIZE_RESTORE_GPRS: u32 = 0x802d_cdbc;
const RESIZE_SAVE_WORDS: u32 = 7;
const EXP_RECYCLE_ENTRY: u32 = 0x801d_4210;
const MAX_FREE_SCAN_CYCLES: u64 = 8192;
const EXP_RECYCLE_BYTES: u32 = 360;
const MAX_RECYCLE_CYCLES: u64 = 2048;
const EXP_RECORD_BYTES: u32 = 16;
const EXP_FREE_LINKS: u32 = 0x3c;
const HEAP_MUTEX_LOCK: u32 = 0x801b_2e60;
const HEAP_MUTEX_UNLOCK: u32 = 0x801b_2f40;
const HEAP_IRQ_DISABLE: u32 = 0x801b_1140;
const HEAP_IRQ_RESTORE: u32 = 0x801b_1180;
const BLR: u32 = 0x4e80_0020;

#[derive(Clone, Copy)]
pub(super) enum HeapOperation {
    UnitAlloc,
    UnitCreateTail(u32),
    UnitFreeCount,
    ExpFreeBytes,
    ExpAllocatableBytes,
    ExpAdjust,
    ExpResize,
    ExpResizeLockedShrink(u32),
    ExpFree,
    ExpFreeLocked(u32),
    ExpRecycle,
    ExpAlloc(ExpAllocDirection),
    ExpCarveDetach(u32),
    ExpCreateTail(u32),
    FrameRestore,
    FrameAdjust,
    FrameInitPrefix,
    FrameCreateTail(u32),
    FrameFinalizeTail(u32),
    FrameAlloc,
    FrameFree,
    FrameCapacity,
    FrameRecord,
    List(HeapListOperation),
}

#[derive(Clone, Copy)]
pub(super) enum HeapListOperation {
    Append,
    Remove,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum ExpAllocDirection {
    Front,
    Tail,
}

struct RecyclePrefix {
    list: u32,
    region: Range<u32>,
}

pub(super) struct HeapCall {
    code: Range<u32>,
    frame_entry: u32,
    stack: Range<u32>,
    stores: Vec<Store>,
    result: u32,
    zero_fill: Option<Range<u32>>,
    recycle_prefix: Option<RecyclePrefix>,
    carve_arguments: Option<[u32; 5]>,
    grow_neighbor: Option<u32>,
    resize_read_only: bool,
    metadata_reads: Vec<u32>,
    operation: HeapOperation,
}

impl HeapCall {
    pub(super) fn check(
        operation: HeapOperation,
        mem: &Mem,
        entry: u32,
        cpu: &Cpu,
    ) -> Option<Self> {
        let recycle = matches!(operation, HeapOperation::ExpRecycle);
        let heap = if recycle {
            cpu.gpr[3].checked_sub(EXP_FREE_LINKS)?
        } else {
            cpu.gpr[3]
        };
        let mut metadata_reads = Vec::new();
        let mut recycle_prefix = None;
        let mut locked_recycle = None;
        let mut short_recycle = false;
        let mut carve_arguments = None;
        let mut grow_neighbor = None;
        let mut resize_read_only = false;
        let resize = matches!(operation, HeapOperation::ExpResize);
        let (body_bytes, bounds, stores, result, zero_fill) = match operation {
            HeapOperation::UnitAlloc => {
                let descriptor = UnitHeapRam::unlocked(mem, heap)?;
                let head = descriptor.head;
                let next = descriptor.checked_next(mem)?;
                let pop = (head != 0).then_some(Store::Word(heap + 0x3c, next));
                let zero_fill = if head != 0 && descriptor.flags & 1 != 0 {
                    Some(head..head.checked_add(descriptor.stride)?)
                } else {
                    None
                };
                (
                    UNIT_ALLOC_BYTES,
                    descriptor.bounds,
                    pop.into_iter().collect(),
                    head,
                    zero_fill,
                )
            }
            HeapOperation::UnitFreeCount => {
                let descriptor = UnitHeapRam::unlocked(mem, heap)?;
                metadata_reads.extend([heap + 0x38, heap + 0x3c]);
                let count = descriptor.walk_free_list(mem, |node, _| metadata_reads.push(node))?;
                (
                    UNIT_FREE_COUNT_BYTES,
                    descriptor.bounds,
                    Vec::new(),
                    count,
                    None,
                )
            }
            HeapOperation::ExpFreeBytes => {
                if !exp_free_bytes_code(mem, entry) {
                    return None;
                }
                let (bounds, total) = exp_free_total(mem, heap)?;
                (EXP_FREE_BYTES, bounds, Vec::new(), total, None)
            }
            HeapOperation::ExpAllocatableBytes => {
                let (bounds, largest) =
                    exp_allocatable_size(mem, heap, cpu.gpr[4], &mut metadata_reads)?;
                (EXP_ALLOCATABLE_BYTES, bounds, Vec::new(), largest, None)
            }
            HeapOperation::ExpAdjust => {
                let (bounds, stores, result) = exp_adjust_stores(mem, heap, &mut metadata_reads)?;
                (EXP_ADJUST_BYTES, bounds, stores, result, None)
            }
            HeapOperation::ExpResize => {
                let block = cpu.gpr[4];
                let size = block.checked_sub(12)?;
                let current = word(mem, size)?;
                let requested = cpu.gpr[5].checked_add(3)? & !3;
                match requested.cmp(&current) {
                    std::cmp::Ordering::Less => {
                        let (bounds, prefix, size) =
                            exp_resize_shrink(mem, heap, block, requested)?;
                        metadata_reads.extend([size.address(), heap + 0x38, size.address()]);
                        recycle_prefix = Some(prefix);
                        (EXP_RESIZE_BYTES, bounds, vec![size], 0, None)
                    }
                    std::cmp::Ordering::Greater => {
                        if let Some((bounds, neighbor, stores, result)) =
                            exp_resize_grow(mem, heap, block, requested, &mut metadata_reads)
                        {
                            grow_neighbor = Some(neighbor);
                            let zero_fill = if word(mem, heap + 0x38)? & 1 != 0 {
                                // A verified FR/0 record has no alignment padding.
                                Some(neighbor..block.checked_add(result)?)
                            } else {
                                None
                            };
                            (EXP_RESIZE_BYTES, bounds, stores, result, zero_fill)
                        } else {
                            metadata_reads.clear();
                            let bounds = exp_resize_failed_growth(
                                mem,
                                heap,
                                block,
                                requested,
                                &mut metadata_reads,
                            )?;
                            resize_read_only = true;
                            (EXP_RESIZE_BYTES, bounds, Vec::new(), 0, None)
                        }
                    }
                    std::cmp::Ordering::Equal => {
                        let bounds = exp_resize_unchanged(mem, heap, block)?;
                        metadata_reads.push(size);
                        resize_read_only = true;
                        (EXP_RESIZE_BYTES, bounds, Vec::new(), requested, None)
                    }
                }
            }
            HeapOperation::ExpFree => {
                let (bounds, _, free_tail) = unlocked_exp_heap(mem, heap)?;
                let (prefix, stores) = exp_free_prefix(mem, heap, cpu.gpr[4], &bounds, free_tail)?;
                recycle_prefix = Some(prefix);
                (EXP_FREE_CALL_BYTES, bounds, stores.into(), 0, None)
            }
            HeapOperation::ExpRecycle => {
                let (_, bounds) = exp_heap_descriptor(mem, heap)?;
                let pair = cpu.gpr[4];
                let region = word(mem, pair)?..word(mem, pair.checked_add(4)?)?;
                short_recycle = region.end.checked_sub(region.start)? < EXP_RECORD_BYTES;
                let locked = word(mem, heap + 0x38)? & 4 != 0;
                if locked {
                    locked_recycle = Some(locked_recycle_caller(
                        mem, entry, cpu, heap, &bounds, &region,
                    )?);
                } else if short_recycle {
                    check_short_resize_recycle(mem, entry, cpu, heap, &region)?;
                }
                let (stores, result) = exp_recycle_stores(mem, heap, region, &bounds)?;
                (EXP_RECYCLE_BYTES, bounds, stores, result, None)
            }
            HeapOperation::ExpAlloc(direction) => {
                // The 32-byte wrapper shares the address but uses the
                // generic unlocked selector. Keep exact code validation
                // for the E1 selector, including its locked-heap path.
                let e1_tail = direction == ExpAllocDirection::Tail
                    && entry == EXP_ALLOC_TAIL_ENTRY
                    && !(word(mem, entry)? == 0x9421_ffe0
                        && word(mem, entry + 4)? == 0x7c08_02a6
                        && word(mem, entry + 8)? == 0x9001_0024);
                if e1_tail
                    && !mem
                        .ram(entry, EXP_ALLOC_TAIL_BYTES as usize)?
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .copied()
                        .map(u32::from_be_bytes)
                        .eq(E1_TAIL)
                {
                    return None;
                }
                let (bounds, arguments) = exp_alloc_select(
                    mem,
                    heap,
                    cpu.gpr[4],
                    cpu.gpr[5],
                    direction,
                    e1_tail,
                    &mut metadata_reads,
                )?;
                carve_arguments = arguments;
                let bytes = match direction {
                    ExpAllocDirection::Front => EXP_ALLOC_FRONT_BYTES,
                    ExpAllocDirection::Tail => EXP_ALLOC_TAIL_BYTES,
                };
                (bytes, bounds, Vec::new(), 0, None)
            }
            HeapOperation::FrameRestore => {
                let (bounds, stores) =
                    frame_restore_stores(mem, heap, cpu.gpr[4], &mut metadata_reads)?;
                let result = u32::from(!stores.is_empty());
                (FRAME_RESTORE_BYTES, bounds, stores, result, None)
            }
            HeapOperation::FrameAdjust => {
                let (bounds, stores, result) = frame_adjust_stores(mem, heap, &mut metadata_reads)?;
                (FRAME_ADJUST_BYTES, bounds, stores, result, None)
            }
            HeapOperation::FrameInitPrefix
            | HeapOperation::FrameCreateTail(_)
            | HeapOperation::FrameFinalizeTail(_)
            | HeapOperation::ExpCreateTail(_)
            | HeapOperation::ExpFreeLocked(_)
            | HeapOperation::ExpResizeLockedShrink(_)
            | HeapOperation::ExpCarveDetach(_)
            | HeapOperation::UnitCreateTail(_)
            | HeapOperation::List(_) => {
                return None;
            }
            HeapOperation::FrameAlloc => {
                let (bounds, store, result) = frame_alloc_stores(
                    mem,
                    heap,
                    cpu.gpr[4],
                    cpu.gpr[5] as i32,
                    &mut metadata_reads,
                )?;
                (
                    FRAME_ALLOC_BYTES,
                    bounds,
                    store.into_iter().collect(),
                    result,
                    None,
                )
            }
            HeapOperation::FrameFree => {
                if entry != FRAME_FREE_ENTRY {
                    return None;
                }
                let (bounds, stores) =
                    frame_free_stores(mem, heap, cpu.gpr[4], &mut metadata_reads)?;
                (FRAME_FREE_BYTES, bounds, stores, 0, None)
            }
            HeapOperation::FrameCapacity => {
                if entry != FRAME_CAPACITY_ENTRY {
                    return None;
                }
                let (bounds, result) = frame_capacity(mem, heap, cpu.gpr[4] as i32)?;
                metadata_reads.extend([heap + 0x3c, heap + 0x40]);
                (FRAME_CAPACITY_BYTES, bounds, Vec::new(), result, None)
            }
            HeapOperation::FrameRecord => {
                if entry != FRAME_RECORD_ENTRY {
                    return None;
                }
                let (bounds, stores) =
                    frame_record_stores(mem, heap, cpu.gpr[4], &mut metadata_reads)?;
                let result = u32::from(!stores.is_empty());
                (FRAME_RECORD_BYTES, bounds, stores, result, None)
            }
        };
        let frame_record = matches!(operation, HeapOperation::FrameRecord);
        let frame_heap = matches!(
            operation,
            HeapOperation::FrameRestore
                | HeapOperation::FrameAdjust
                | HeapOperation::FrameAlloc
                | HeapOperation::FrameFree
                | HeapOperation::FrameCapacity
                | HeapOperation::FrameRecord
        );
        if frame_heap {
            frame_heap_calls(mem, entry, body_bytes, operation)?;
        }
        // This wrapper may save LR before establishing its frame.
        let alloc_selector = matches!(operation, HeapOperation::ExpAlloc(_));
        let frame_entry =
            if (matches!(operation, HeapOperation::ExpFree) || alloc_selector || frame_record)
                && word(mem, entry)? == 0x7c08_02a6
            {
                entry.checked_add(4)?
            } else {
                entry
            };
        let stack = stack_frame(mem, frame_entry, cpu.gpr[1])?;
        let code = entry..entry.checked_add(body_bytes)?;
        let ret = cpu.lr & !3;
        let mut protected = Vec::new();
        if ret == 0 {
            return None;
        }
        let caller_code = if let Some(caller) = &locked_recycle {
            caller.code
        } else if short_recycle {
            (EXP_RESIZE_CALL_ENTRY, EXP_RESIZE_BYTES)
        } else {
            (ret, 4)
        };
        for (address, size) in [
            (entry, body_bytes),
            caller_code,
            (stack.start, stack.end - stack.start),
            (
                heap,
                if recycle || resize || recycle_prefix.is_some() || alloc_selector {
                    0x50
                } else if frame_heap {
                    0x48
                } else {
                    0x44
                },
            ),
            (bounds.start, bounds.end - bounds.start),
        ] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        if matches!(operation, HeapOperation::ExpAlloc(ExpAllocDirection::Tail))
            && entry == EXP_ALLOC_TAIL_ENTRY
            && word(mem, heap + 0x38)? & 4 != 0
        {
            // MEMAllocFromExpHeapEx holds this mutex across selection and
            // carving. The selector never changes the owner or lock count.
            let owner = locked_exp_heap_owner(mem, heap)?;
            reserve_span(mem, &mut protected, CURRENT_THREAD, 4)?;
            reserve_span(mem, &mut protected, owner, THREAD_BYTES)?;
        }
        if recycle {
            reserve_span(mem, &mut protected, cpu.gpr[4], 8)?;
        }
        if let Some(caller) = locked_recycle {
            for (address, size) in [
                (CURRENT_THREAD, 4),
                (caller.owner, THREAD_BYTES),
                (
                    caller.frame_tail.start,
                    caller.frame_tail.end - caller.frame_tail.start,
                ),
                (caller.return_to, 4),
                (HEAP_MUTEX_UNLOCK, 4),
            ] {
                reserve_span(mem, &mut protected, address, size)?;
            }
        }
        if resize {
            reserve_span(mem, &mut protected, RESIZE_SAVE_GPRS, RESIZE_SAVE_WORDS * 4)?;
        }
        if matches!(operation, HeapOperation::FrameCapacity) {
            // These spans must be compared in live RAM before the replay copies it.
            reserve_span(mem, &mut protected, HEAP_IRQ_DISABLE, 20)?;
            reserve_span(mem, &mut protected, HEAP_IRQ_RESTORE, 36)?;
        }
        if frame_record {
            reserve_span(
                mem,
                &mut protected,
                FRAME_RECORD_SAVE_GPRS,
                (RESIZE_SAVE_WORDS - 1) * 4,
            )?;
            reserve_span(
                mem,
                &mut protected,
                FRAME_RECORD_RESTORE_GPRS,
                FRAME_RECORD_RESTORE_WORDS * 4,
            )?;
        }
        if zero_fill.is_some() {
            reserve_span(mem, &mut protected, HEAP_MEMSET, 4)?;
        }
        if carve_arguments.is_some() {
            reserve_span(mem, &mut protected, EXP_CARVE_ENTRY, EXP_CARVE_BYTES)?;
        }
        Some(Self {
            code,
            frame_entry,
            stack,
            stores,
            result,
            zero_fill,
            recycle_prefix,
            carve_arguments,
            grow_neighbor,
            resize_read_only,
            metadata_reads,
            operation,
        })
    }

    pub(super) fn terminal_bound(&self) -> u32 {
        self.code.end - 4
    }

    /// Checks the live frame stores, result and timing against the RAM plan.
    /// System dispatches the original guest callee after a handoff.
    pub(super) fn verify(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        observed: impl Fn(u32, u32) -> bool,
    ) -> Option<Vec<Store>> {
        let (lr, msr, gpr) = (cpu.lr, cpu.msr, cpu.gpr);
        let recycle = matches!(self.operation, HeapOperation::ExpRecycle);
        let free_query = matches!(self.operation, HeapOperation::ExpFreeBytes);
        let alloc_root = match self.operation {
            HeapOperation::ExpAlloc(ExpAllocDirection::Front) => Some(gpr[3] + EXP_FREE_LINKS),
            HeapOperation::ExpAlloc(ExpAllocDirection::Tail) => Some(gpr[3] + EXP_FREE_LINKS + 4),
            _ => None,
        };
        let alloc_selector = alloc_root.is_some();
        let frame_alloc = matches!(self.operation, HeapOperation::FrameAlloc);
        let frame_free = matches!(self.operation, HeapOperation::FrameFree);
        let frame_capacity = matches!(self.operation, HeapOperation::FrameCapacity);
        let frame_record = matches!(self.operation, HeapOperation::FrameRecord);
        let frame_heap = matches!(
            self.operation,
            HeapOperation::FrameRestore
                | HeapOperation::FrameAdjust
                | HeapOperation::FrameAlloc
                | HeapOperation::FrameFree
                | HeapOperation::FrameCapacity
                | HeapOperation::FrameRecord
        );
        let ordered_scan = alloc_selector
            || frame_heap
            || matches!(
                self.operation,
                HeapOperation::ExpAllocatableBytes | HeapOperation::UnitFreeCount
            );
        let adjust = matches!(self.operation, HeapOperation::ExpAdjust);
        let grow = self.grow_neighbor.is_some();
        let resize = matches!(self.operation, HeapOperation::ExpResize) && !grow;
        let freeing = matches!(self.operation, HeapOperation::ExpFree);
        let end = if recycle {
            end.min(cpu.cycles.checked_add(MAX_RECYCLE_CYCLES)?)
        } else if ordered_scan || grow || self.resize_read_only {
            end.min(cpu.cycles.checked_add(MAX_FREE_SCAN_CYCLES)?)
        } else {
            end
        };
        let mut pending = self.stores.clone();
        let mut visited_head = false;
        let mut visited_tail = false;
        let mut scan_reads = self.metadata_reads.iter().copied().peekable();
        let mut capacity_interrupts = 0;
        let mut capacity_reloaded_tail = false;
        let (save_entry, first_save) = if frame_record {
            (FRAME_RECORD_SAVE_GPRS, 27)
        } else {
            (RESIZE_SAVE_GPRS, 26)
        };
        let mut saved_gprs = false;
        let mut free_reads = 0u8;
        let mut grow_reads = 0u8;
        let mut selector_reads = 0u8;
        let mut stores = Vec::new();
        while self.code.contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            if free_query && pc == self.code.start + 12 * 4 {
                if visited_head || cpu.gpr[30] != gpr[3] || cpu.gpr[31] != 0 {
                    return None;
                }
                visited_head = true;
            }
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            let record_restore =
                0x4800_0000 | (FRAME_RECORD_RESTORE_GPRS.wrapping_sub(pc) & 0x03ff_fffc);
            if frame_record && instruction == record_restore {
                let top = self.stack.end.checked_sub(8)?;
                let lr_slot = top.checked_add(4)?;
                if pc != self.terminal_bound()
                    || !saved_gprs
                    || !pending.is_empty()
                    || scan_reads.next().is_some()
                    || cpu.gpr[1] != self.stack.start
                    || cpu.gpr[3] != self.result
                    || cpu.gpr[11] != top
                    || cpu.msr != msr
                    || !stores.contains(&Store::Word(lr_slot, lr))
                    || word(mem, lr_slot)? != lr
                    || !frame_record_restore_code(mem)
                {
                    return None;
                }
                cpu.step(mem).ok()?;
                return (cpu.pc == FRAME_RECORD_RESTORE_GPRS && cpu.cycles < end).then_some(stores);
            }
            let resize_restore = 0x4800_0000 | (RESIZE_RESTORE_GPRS.wrapping_sub(pc) & 0x03ff_fffc);
            if (grow || self.resize_read_only) && instruction & !1 == resize_restore {
                let complete_reads = if self.resize_read_only {
                    scan_reads.next().is_none()
                } else {
                    grow_reads == 0b11_1111
                };
                if self.zero_fill.is_some()
                    || !saved_gprs
                    || !pending.is_empty()
                    || !complete_reads
                    || cpu.gpr[1] != self.stack.start
                    || cpu.gpr[3] != self.result
                    || cpu.gpr[11] != self.stack.end - 8
                    || cpu.msr != msr
                {
                    return None;
                }
                cpu.step(mem).ok()?;
                return (cpu.pc == RESIZE_RESTORE_GPRS && cpu.cycles < end).then_some(stores);
            }
            match opcode {
                _ if plain(instruction) || arithmetic(instruction) => {}
                18 if instruction & 3 == 1 => {
                    if frame_capacity {
                        let (target, operation) = match capacity_interrupts {
                            0 if cpu.msr == msr => (HEAP_IRQ_DISABLE, InterruptMask::Disable),
                            1 if scan_reads.peek().is_none()
                                && cpu.msr == (msr & !MSR_EE)
                                && cpu.gpr[3] == u32::from(msr & MSR_EE != 0) =>
                            {
                                (HEAP_IRQ_RESTORE, InterruptMask::Restore)
                            }
                            _ => return None,
                        };
                        if cpu.gpr[1] != self.stack.start {
                            return None;
                        }
                        cpu.step(mem).ok()?;
                        if cpu.pc != target {
                            return None;
                        }
                        // The original helper spans were reserved during live preflight.
                        run_interrupt(operation, cpu, mem, end, &[], &observed)?;
                        if cpu.pc != pc + 4 {
                            return None;
                        }
                        capacity_interrupts += 1;
                        continue;
                    }
                    if (resize || grow || frame_record) && !saved_gprs {
                        cpu.step(mem).ok()?;
                        if cpu.pc != save_entry
                            || observed(save_entry, RESIZE_SAVE_GPRS + (RESIZE_SAVE_WORDS - 1) * 4)
                        {
                            return None;
                        }
                        save_gprs(&self.stack, cpu, mem, end, &mut stores, first_save)?;
                        if cpu.pc != pc + 4 {
                            return None;
                        }
                        saved_gprs = true;
                        continue;
                    }
                    if let Some(prefix) = &self.recycle_prefix {
                        if resize
                            && prefix.region.end - prefix.region.start < EXP_RECORD_BYTES
                            && pc != EXP_RESIZE_RECYCLE_CALL
                        {
                            return None;
                        }
                        cpu.step(mem).ok()?;
                        let pair = cpu.gpr[4];
                        let pair_end = pair.checked_add(8)?;
                        let frame_stores = if resize {
                            let (last_store, frame_stores) = stores.split_last()?;
                            if !saved_gprs || Some(last_store) != self.stores.last() {
                                return None;
                            }
                            frame_stores
                        } else {
                            if free_reads != 0b1_1111 {
                                return None;
                            }
                            stores.as_slice()
                        };
                        let frame_end = self.stack.end.checked_sub(if resize { 32 } else { 8 })?;
                        let written =
                            |address, value| frame_stores.contains(&Store::Word(address, value));
                        return (cpu.pc == EXP_RECYCLE_ENTRY
                            && cpu.gpr[1] == self.stack.start
                            && cpu.gpr[3] == prefix.list
                            && cpu.msr == msr
                            && cpu.cycles < end
                            && pending.is_empty()
                            && scan_reads.next().is_none()
                            && pair >= self.stack.start + 8
                            && pair_end <= frame_end
                            && written(pair, prefix.region.start)
                            && written(pair + 4, prefix.region.end)
                            && word(mem, pair)? == prefix.region.start
                            && word(mem, pair + 4)? == prefix.region.end)
                            .then_some(stores);
                    }
                    if let Some(arguments) = self.carve_arguments {
                        let lr_slot = self.stack.end - 4;
                        if selector_reads != 0b11
                            || scan_reads.next().is_some()
                            || !pending.is_empty()
                            || cpu.gpr[3..8] != arguments
                            || cpu.gpr[1] != self.stack.start
                            || cpu.msr != msr
                            || !stores.contains(&Store::Word(lr_slot, lr))
                            || word(mem, lr_slot)? != lr
                        {
                            return None;
                        }
                        cpu.step(mem).ok()?;
                        return (cpu.pc == EXP_CARVE_ENTRY && cpu.cycles < end).then_some(stores);
                    }
                    let fill = self.zero_fill.as_ref()?;
                    if !pending.is_empty()
                        || cpu.gpr[3..6] != [fill.start, 0, fill.end - fill.start]
                        || cpu.gpr[1] != self.stack.start
                        || (grow && (!saved_gprs || grow_reads != 0b11_1111 || cpu.msr != msr))
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    return (cpu.pc == HEAP_MEMSET && cpu.cycles < end).then_some(stores);
                }
                32 | 36 | 37 | 40 | 44
                    if recycle
                        || freeing
                        || grow
                        || opcode < 40
                        || (alloc_selector && opcode == 40) =>
                {
                    if let Some(neighbor) = self.grow_neighbor.filter(|_| matches!(opcode, 32 | 40))
                    {
                        let address = effective_address(cpu, instruction);
                        let stack_load = opcode == 32
                            && self.stack.contains(&address)
                            && address.checked_add(4)? <= self.stack.end;
                        if opcode == 32 && !stack_load {
                            if !self.metadata_reads.contains(&address) {
                                return None;
                            }
                            if let Some(index) = [
                                gpr[3] + 0x38,
                                gpr[4] - 12,
                                gpr[3] + EXP_FREE_LINKS,
                                neighbor + 4,
                                neighbor + 8,
                                neighbor + 12,
                            ]
                            .iter()
                            .position(|&field| field == address)
                            {
                                grow_reads |= 1 << index;
                            }
                        } else if opcode == 40 && address != neighbor + 2 {
                            return None;
                        }
                    }
                    if freeing && matches!(opcode, 32 | 40) {
                        let address = effective_address(cpu, instruction);
                        let stack_load = opcode == 32
                            && self.stack.contains(&address)
                            && address.checked_add(4)? <= self.stack.end;
                        if !stack_load {
                            let read = [
                                (gpr[3] + 0x38, 32),
                                (gpr[4] - 14, 40),
                                (gpr[4] - 12, 32),
                                (gpr[4] - 8, 32),
                                (gpr[4] - 4, 32),
                            ]
                            .iter()
                            .position(|&expected| expected == (address, opcode))?;
                            let bit = 1 << read;
                            if free_reads & bit != 0 {
                                return None;
                            }
                            free_reads |= bit;
                        }
                    }
                    if (opcode == 32 && (ordered_scan || adjust || resize))
                        || (alloc_selector && opcode == 40)
                    {
                        let address = effective_address(cpu, instruction);
                        let stack_load = opcode == 32
                            && self.stack.contains(&address)
                            && address.checked_add(4)? <= self.stack.end;
                        if !stack_load {
                            let allowed = if alloc_selector {
                                match opcode {
                                    32 if Some(address) == alloc_root
                                        && selector_reads & 1 == 0 =>
                                    {
                                        selector_reads |= 1;
                                        true
                                    }
                                    40 if address == gpr[3] + 0x4e && selector_reads & 2 == 0 => {
                                        selector_reads |= 2;
                                        true
                                    }
                                    32 if selector_reads == 0b11 => {
                                        scan_reads.next() == Some(address)
                                    }
                                    _ => false,
                                }
                            } else if frame_capacity {
                                if capacity_interrupts != 1 || cpu.msr != (msr & !MSR_EE) {
                                    return None;
                                }
                                match scan_reads.next() {
                                    Some(expected) => address == expected,
                                    None if !capacity_reloaded_tail && address == gpr[3] + 0x40 => {
                                        capacity_reloaded_tail = true;
                                        true
                                    }
                                    None => false,
                                }
                            } else if ordered_scan || resize {
                                scan_reads.next() == Some(address)
                            } else {
                                visited_tail |= address == gpr[3] + EXP_FREE_LINKS + 4;
                                self.metadata_reads.contains(&address)
                            };
                            if !allowed {
                                return None;
                            }
                        }
                    }
                    if let Some(store) = ram_store(cpu, mem, instruction)? {
                        if opcode == 37 && pc != self.frame_entry {
                            return None;
                        }
                        let address = store.address();
                        if self.stack.contains(&address)
                            && address + store.width() <= self.stack.end
                        {
                            stores.push(store);
                        } else {
                            // Keep the original instruction's order. Repeated
                            // writes to a link must match its successive values.
                            let index = pending
                                .iter()
                                .position(|write| write.address() == address)?;
                            if (adjust && (!visited_tail || index != 0))
                                || (freeing && (free_reads != 0b1_1111 || index != 0))
                                || (grow && (grow_reads != 0b11_1111 || index != 0))
                                || (frame_heap && index != 0)
                                || (frame_alloc && scan_reads.len() != 1)
                            {
                                return None;
                            }
                            let planned = pending.remove(index);
                            if planned != store {
                                return None;
                            }
                            stores.push(planned);
                        }
                    }
                }
                19 if instruction == BLR => {
                    if self.recycle_prefix.is_some()
                        || self.carve_arguments.is_some()
                        || (alloc_selector && selector_reads != 0b11)
                        || grow
                        || self.resize_read_only
                        || frame_record
                        || (frame_capacity && capacity_interrupts != 2)
                        || (free_query && (!visited_head || pc != self.terminal_bound()))
                        || (ordered_scan
                            && (scan_reads.next().is_some()
                                || (!alloc_selector && pc != self.terminal_bound())))
                        || (adjust && (!visited_tail || pc != self.terminal_bound()))
                        || !pending.is_empty()
                        || self.zero_fill.is_some()
                        || (!frame_free && cpu.gpr[3] != self.result)
                        || cpu.lr != lr
                        || cpu.msr != msr
                        || cpu.gpr[1..3] != gpr[1..3]
                        || cpu.gpr[13..] != gpr[13..]
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    return (cpu.cycles < end).then_some(stores);
                }
                _ => return None,
            }
            cpu.step(mem).ok()?;
            let free_walk =
                free_query && pc == self.code.start + 18 * 4 && cpu.pc == self.code.start + 14 * 4;
            if cpu.pc <= pc
                && !free_walk
                && !recycle
                && (!ordered_scan || frame_alloc)
                && !grow
                && !self.resize_read_only
            {
                return None;
            }
        }
        None
    }
}

fn save_gprs(
    stack: &Range<u32>,
    cpu: &mut Cpu,
    mem: &mut Mem,
    end: u64,
    stores: &mut Vec<Store>,
    first_register: u32,
) -> Option<()> {
    // The E1 save helpers write consecutive GPRs below the caller SP.
    let top = stack.end.checked_sub(8)?;
    let first = top.checked_sub((32 - first_register) * 4)?;
    if cpu.gpr[11] != top
        || cpu.gpr[1] != stack.start
        || first < stack.start + 8
        || cpu.cycles.checked_add(u64::from(33 - first_register))? >= end
    {
        return None;
    }
    for register in first_register..32 {
        let offset = (register as i16 - 32) * 4;
        let instruction = 36 << 26 | register << 21 | 11 << 16 | u32::from(offset as u16);
        if word(mem, cpu.pc)? != instruction {
            return None;
        }
        stores.push(Store::Word(
            top.wrapping_add_signed(i32::from(offset)),
            cpu.gpr[register as usize],
        ));
        cpu.step(mem).ok()?;
    }
    if word(mem, cpu.pc)? != BLR {
        return None;
    }
    cpu.step(mem).ok()?;
    Some(())
}

fn exp_free_bytes_code(mem: &Mem, entry: u32) -> bool {
    // The checked-in E1 listing names the list loop and both mutex branches.
    let fixed = [
        (9, 0x4182_000c),  // skip lock
        (10, 0x3863_0020), // addi r3,r3,0x20
        (12, 0x807e_003c), // lwz r3,0x3c(r30)
        (13, 0x4800_0010), // b to the null test
        (14, 0x8003_0004), // lwz r0,4(r3)
        (15, 0x8063_000c), // lwz r3,0xc(r3)
        (16, 0x7fff_0214), // add r31,r31,r0
        (17, 0x2c03_0000), // cmpwi r3,0
        (18, 0x4082_fff0), // bne to the loop
        (19, 0x801e_0038), // reload flags
        (20, 0x5400_077b), // test bit 2
        (21, 0x4182_000c), // skip unlock
        (22, 0x387e_0020), // addi r3,r30,0x20
        (24, 0x7fe3_fb78), // mr r3,r31
        (30, BLR),
    ];
    let Some(code) = mem.ram(entry, EXP_FREE_BYTES as usize) else {
        return false;
    };
    let instruction =
        |index: usize| u32::from_be_bytes(code[index * 4..index * 4 + 4].try_into().unwrap());
    fixed
        .into_iter()
        .all(|(index, word)| instruction(index) == word)
        && [(11, HEAP_MUTEX_LOCK), (23, HEAP_MUTEX_UNLOCK)]
            .into_iter()
            .all(|(index, target)| {
                let pc = entry + index as u32 * 4;
                instruction(index) == 0x4800_0001 | (target.wrapping_sub(pc) & 0x03ff_fffc)
            })
}

fn exp_heap_descriptor(mem: &Mem, heap: u32) -> Option<(&[u8], Range<u32>)> {
    if heap == 0 || heap & 3 != 0 {
        return None;
    }
    let descriptor = mem.ram(heap, 0x44)?;
    let word = |at| u32::from_be_bytes(descriptor[at..at + 4].try_into().unwrap());
    if !descriptor.starts_with(b"EXPH") {
        return None;
    }
    let (start, end) = (word(0x18), word(0x1c));
    if (start | end) & 3 != 0 || start > end {
        return None;
    }
    Some((descriptor, start..end))
}

fn unlocked_exp_heap(mem: &Mem, heap: u32) -> Option<(Range<u32>, u32, u32)> {
    let (descriptor, bounds) = exp_heap_descriptor(mem, heap)?;
    let word = |at| u32::from_be_bytes(descriptor[at..at + 4].try_into().unwrap());
    if word(0x38) & 4 != 0 {
        return None;
    }
    Some((
        bounds,
        word(EXP_FREE_LINKS as usize),
        word(EXP_FREE_LINKS as usize + 4),
    ))
}

fn locked_exp_heap_owner(mem: &Mem, heap: u32) -> Option<u32> {
    let current = word(mem, CURRENT_THREAD)?;
    let owner = word(mem, heap + 0x28)?;
    let count = word(mem, heap + 0x2c)?;
    (word(mem, heap + 0x38)? & 4 != 0
        && current != 0
        && current & 3 == 0
        && owner == current
        && (1..=i32::MAX as u32).contains(&count))
    .then_some(current)
}

fn exp_free_total(mem: &Mem, heap: u32) -> Option<(Range<u32>, u32)> {
    let mut total = 0u32;
    let bounds = walk_exp_free_list(mem, heap, |_, size, _| {
        // This API reads header sizes as raw words, including overflow.
        total = total.wrapping_add(size);
        Some(())
    })?;
    Some((bounds, total))
}

fn exp_alloc_select(
    mem: &Mem,
    heap: u32,
    requested: u32,
    alignment: u32,
    direction: ExpAllocDirection,
    e1_tail: bool,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, Option<[u32; 5]>)> {
    if requested == 0
        || requested & 3 != 0
        || !(4..=128).contains(&alignment)
        || !alignment.is_power_of_two()
    {
        return None;
    }
    // A locked E1 tail must also pass the ownership and alias checks in
    // HeapCall::check before this plan can be used.
    let (bounds, head, tail) = if e1_tail {
        let (_, bounds) = exp_heap_descriptor(mem, heap)?;
        (
            bounds,
            word(mem, heap + EXP_FREE_LINKS)?,
            word(mem, heap + EXP_FREE_LINKS + 4)?,
        )
    } else {
        unlocked_exp_heap(mem, heap)?
    };
    let mode = u16::from_be_bytes(mem.ram(heap.checked_add(0x4e)?, 2)?.try_into().ok()?);
    if !e1_tail && mode & 1 != 0 {
        return None;
    }
    // The SMNE01 tail selector sets r10 = cntlzw(mode & 1) >> 5.
    // A set r10 takes the first fit, otherwise it searches for the best fit.
    let first_fit = e1_tail && mode & 1 == 0;

    let mut before = bounds.start;
    let mut previous = 0;
    let mut nodes = Vec::new();
    walk_exp_free_records(mem, &bounds, head, tail, |address, available, _| {
        let payload = address.checked_add(EXP_RECORD_BYTES)?;
        let end = payload.checked_add(available)?;
        if address < before
            || end > bounds.end
            || available & 3 != 0
            || word(mem, address)? & 0xffff != 0
            || (direction == ExpAllocDirection::Tail && word(mem, address + 8)? != previous)
        {
            return None;
        }
        before = end;
        previous = address;
        nodes.push((address, payload..end));
        Some(())
    })?;
    let (link_offset, carve_direction) = match direction {
        ExpAllocDirection::Front => (12, 0),
        ExpAllocDirection::Tail => {
            // A mirrored tail/link can change the raw carve arguments even
            // when it reaches the same physical header as the forward scan.
            if tail != previous {
                return None;
            }
            nodes.reverse();
            (8, 1)
        }
    };

    let mask = alignment - 1;
    let mut best = u32::MAX;
    let mut selected = None;
    for (address, payload) in nodes {
        let available = payload.end - payload.start;
        reads.push(address + 4);
        let (aligned, fits) = match direction {
            ExpAllocDirection::Front => {
                let aligned = payload.start.checked_add(mask)? & !mask;
                (aligned, aligned.checked_add(requested)? <= payload.end)
            }
            ExpAllocDirection::Tail => {
                let aligned = payload.end.checked_sub(requested)? & !mask;
                let offset = i32::try_from(i64::from(aligned) - i64::from(payload.start)).ok()?;
                (aligned, offset >= 0)
            }
        };
        if fits && available < best {
            selected = Some([
                heap + EXP_FREE_LINKS,
                address,
                aligned,
                requested,
                carve_direction,
            ]);
            best = available;
            // Both exits precede the load of the previous/next node.
            if first_fit || available == requested {
                break;
            }
        }
        reads.push(address + link_offset);
    }
    Some((bounds, selected))
}

fn exp_allocatable_size(
    mem: &Mem,
    heap: u32,
    alignment: u32,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, u32)> {
    let alignment = (alignment as i32).unsigned_abs();
    if !alignment.is_power_of_two() {
        return None;
    }
    let mask = alignment - 1;
    let flags = heap.checked_add(0x38)?;
    reads.extend([flags, heap.checked_add(EXP_FREE_LINKS)?]);
    let mut largest = 0;
    let bounds = walk_exp_free_list(mem, heap, |address, size, remaining| {
        if size as usize > remaining {
            return None;
        }
        let payload = address.checked_add(EXP_RECORD_BYTES)?;
        let end = payload.checked_add(size)?;
        let aligned = payload.checked_add(mask)? & !mask;
        largest = largest.max(end.saturating_sub(aligned));
        reads.extend([address.checked_add(4)?, address.checked_add(12)?]);
        Some(())
    })?;
    reads.push(flags);
    Some((bounds, largest))
}

/// E1 list mutations while the original guest caller holds the heap mutex.
pub(super) struct HeapListCall {
    entry: u32,
    pub(super) terminal: u32,
    stores: [Store; 5],
    reads: [Option<(u32, u32)>; 3],
    repeated_read: Option<(usize, u32)>,
    count_word: u32,
    empty_append: bool,
}

impl HeapListCall {
    pub(super) fn check(
        operation: HeapListOperation,
        mem: &Mem,
        pc: u32,
        cpu: &Cpu,
    ) -> Option<Self> {
        let (entry, bytes) = match operation {
            HeapListOperation::Append => (HEAP_LIST_APPEND_ENTRY, HEAP_LIST_APPEND_BYTES),
            HeapListOperation::Remove => (HEAP_LIST_REMOVE_ENTRY, HEAP_LIST_REMOVE_BYTES),
        };
        if pc != entry {
            return None;
        }
        let terminal = entry + bytes - 4;
        let (list, target) = (cpu.gpr[3], cpu.gpr[4]);
        let return_to = cpu.lr & !3;
        if list == 0 || target == 0 || return_to == 0 || word(mem, terminal)? != BLR {
            return None;
        }
        // Heap-list link addresses are object + 4 in both root and child lists.
        let count_word = list.checked_add(8)?;
        let layout = word(mem, count_word)?;
        let count = (layout >> 16) as u16;
        let appending = matches!(operation, HeapListOperation::Append);
        if layout as u16 != 4
            || count > HEAP_LIST_MAX_NODES
            || (appending && count == HEAP_LIST_MAX_NODES)
        {
            return None;
        }
        let mut protected = Vec::new();
        for (address, size) in [(entry, bytes), (return_to, 4), (list, 12)] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        if appending {
            // The new link words may contain old bytes. Its physical span
            // must be separate from every member of the selected list.
            reserve_span(mem, &mut protected, target, 12)?;
        }
        let link = target.checked_add(4)?;
        let tail = word(mem, list + 4)?;
        let mut current = word(mem, list)?;
        let mut previous = 0;
        let mut neighbors = None;
        for _ in 0..count {
            if current == 0 {
                return None;
            }
            reserve_span(mem, &mut protected, current, 12)?;
            let prev = word(mem, current + 4)?;
            let next = word(mem, current + 8)?;
            if !same_header(mem, prev, previous) {
                return None;
            }
            if !appending && same_header(mem, current, target) {
                neighbors = Some((prev, next));
            }
            previous = current;
            current = next;
        }
        if current != 0 || !same_header(mem, previous, tail) {
            return None;
        }
        let empty_append = appending && count == 0;
        let (stores, reads, repeated_read) = match operation {
            HeapListOperation::Append => {
                let (destination, third_read, replay_read) = if empty_append {
                    (list, None, None)
                } else {
                    (
                        tail.checked_add(8)?,
                        Some((32, list + 4)),
                        Some((2, list + 4)),
                    )
                };
                (
                    [
                        Store::Word(link, tail),
                        Store::Word(link + 4, 0),
                        Store::Word(destination, target),
                        Store::Word(list + 4, target),
                        Store::Half(count_word, count + 1),
                    ],
                    [Some((40, list + 10)), Some((32, list)), third_read],
                    replay_read,
                )
            }
            HeapListOperation::Remove => {
                let (prev, next) = neighbors?;
                let prev_word = if prev == 0 {
                    list
                } else {
                    prev.checked_add(8)?
                };
                let next_word = if next == 0 {
                    list + 4
                } else {
                    next.checked_add(4)?
                };
                (
                    [
                        Store::Word(prev_word, next),
                        Store::Word(next_word, prev),
                        Store::Word(link, 0),
                        Store::Word(link + 4, 0),
                        Store::Half(count_word, count - 1),
                    ],
                    [
                        Some((40, list + 10)),
                        Some((32, link)),
                        Some((32, link + 4)),
                    ],
                    Some((1, link + 4)),
                )
            }
        };
        Some(Self {
            entry,
            terminal,
            stores,
            reads,
            repeated_read,
            count_word,
            empty_append,
        })
    }

    pub(super) fn verify(&self, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> Option<[Store; 5]> {
        let (gpr, lr, msr) = (cpu.gpr, cpu.lr, cpu.msr);
        let mut initial_reads = self.reads.into_iter().flatten().peekable();
        let mut repeated_read = self.repeated_read;
        let mut stores = self.stores;
        let mut read_count = false;
        let mut written = 0;
        while (self.entry..=self.terminal).contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            match opcode {
                32 | 40 => {
                    let access = (opcode, effective_address(cpu, instruction));
                    match written {
                        0 if initial_reads.next() == Some(access) => {}
                        _ if opcode == 32 && repeated_read == Some((written, access.1)) => {
                            repeated_read = None;
                        }
                        4 if !read_count && access == (40, self.count_word) => {
                            read_count = true;
                        }
                        _ => return None,
                    }
                }
                36 | 44 => {
                    let store = ram_store(cpu, mem, instruction)??;
                    if self.empty_append && written == 0 && store == stores[1] {
                        // The two source witnesses clear these disjoint words
                        // in opposite orders. Keep the loaded PPC's order.
                        stores.swap(0, 1);
                    }
                    if initial_reads.peek().is_some()
                        || (written == 4 && !read_count)
                        || store != *stores.get(written)?
                    {
                        return None;
                    }
                    written += 1;
                }
                19 if instruction == BLR
                    && pc == self.terminal
                    && written == self.stores.len()
                    && cpu.gpr[1..3] == gpr[1..3]
                    && cpu.gpr[13..] == gpr[13..]
                    && cpu.lr == lr
                    && cpu.msr == msr =>
                {
                    cpu.step(mem).ok()?;
                    return (cpu.pc == (lr & !3) && cpu.cycles < end).then_some(stores);
                }
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
            cpu.step(mem).ok()?;
            if cpu.pc <= pc {
                return None;
            }
        }
        None
    }
}

/// E1 FRMH header initialization up to the original MEMInitList call.
pub(super) struct FrameInitPrefix {
    pub(super) terminal: u32,
    frame_entry: u32,
    stack: Range<u32>,
    save_call: u32,
    stores: [Store; 4],
}

impl FrameInitPrefix {
    pub(super) fn check(mem: &Mem, entry: u32, cpu: &Cpu) -> Option<Self> {
        // E1 materializes the option word with li, rlwimi and stw r0,0x38(r27).
        if entry != HEAP_INIT_ENTRY
            || word(mem, entry + 0x18)? != 0x3800_0000
            || word(mem, entry + 0x1c)? != 0x50e0_063e
            || word(mem, entry + 0x30)? != 0x901b_0038
        {
            return None;
        }
        let code = mem.ram(entry, HEAP_INIT_BYTES as usize)?;
        let mut callees = code
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .enumerate()
            .filter(|&(_, word)| word & 0xfc00_0003 == 0x4800_0001)
            .map(|(index, word)| {
                let pc = entry + index as u32 * 4;
                let offset = ((word << 6) as i32) >> 6;
                (pc, pc.wrapping_add_signed(offset & !3))
            });
        let (save_call, saver) = callees.next()?;
        let (terminal, callee) = callees.next()?;
        if saver != FRAME_RECORD_SAVE_GPRS
            || callee != HEAP_LIST_INIT
            || save_call >= entry + 0x18
            || terminal <= entry + 0x30
        {
            return None;
        }
        let (heap, tag, front, back, flags) =
            (cpu.gpr[3], cpu.gpr[4], cpu.gpr[5], cpu.gpr[6], cpu.gpr[7]);
        let return_to = cpu.lr & !3;
        if heap == 0
            || return_to == 0
            || tag != u32::from_be_bytes(*b"FRMH")
            || front != heap.checked_add(0x48)?
            || back < front
            || back & 3 != 0
        {
            return None;
        }
        let frame_entry = entry + 4 * u32::from(word(mem, entry)? == 0x7c08_02a6);
        let stack = stack_frame(mem, frame_entry, cpu.gpr[1])?;
        let mut protected = Vec::new();
        for (address, size) in [
            (entry, HEAP_INIT_BYTES),
            (FRAME_RECORD_SAVE_GPRS, HEAP_INIT_SAVE_BYTES),
            (HEAP_LIST_INIT, HEAP_LIST_INIT_BLR + 4),
            (return_to, 4),
            (stack.start, stack.end - stack.start),
            (heap, back - heap),
        ] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        Some(Self {
            terminal,
            frame_entry,
            stack,
            save_call,
            stores: [
                Store::Word(heap, tag),
                Store::Word(heap + 0x18, front),
                Store::Word(heap + 0x1c, back),
                Store::Word(heap + 0x38, flags & 0xff),
            ],
        })
    }

    pub(super) fn verify(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        observed: impl Fn(u32, u32) -> bool,
    ) -> Option<Vec<Store>> {
        let (gpr, lr, msr) = (cpu.gpr, cpu.lr, cpu.msr);
        let mut pending = self.stores.into_iter();
        let mut stores = Vec::new();
        let mut linked = false;
        let mut saved_lr = false;
        let mut saved_registers = false;
        while (HEAP_INIT_ENTRY..=self.terminal).contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            match instruction >> 26 {
                36 | 37 => {
                    let store = ram_store(cpu, mem, instruction)??;
                    if instruction >> 26 == 37 {
                        if linked
                            || pc != self.frame_entry
                            || store != Store::Word(self.stack.start, gpr[1])
                        {
                            return None;
                        }
                        linked = true;
                    } else if store == Store::Word(gpr[1] + 4, lr) {
                        if !linked || saved_lr {
                            return None;
                        }
                        saved_lr = true;
                    } else if !saved_registers || pending.next() != Some(store) {
                        return None;
                    }
                    stores.push(store);
                }
                18 if instruction & 3 == 1 && pc == self.save_call => {
                    if !linked
                        || !saved_lr
                        || saved_registers
                        || cpu.gpr[27..] != gpr[27..]
                        || observed(
                            FRAME_RECORD_SAVE_GPRS,
                            FRAME_RECORD_SAVE_GPRS + HEAP_INIT_SAVE_BYTES - 4,
                        )
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    if cpu.pc != FRAME_RECORD_SAVE_GPRS {
                        return None;
                    }
                    save_gprs(&self.stack, cpu, mem, end, &mut stores, 27)?;
                    if cpu.pc != pc + 4 {
                        return None;
                    }
                    saved_registers = true;
                    continue;
                }
                18 if instruction & 3 == 1 && pc == self.terminal => {
                    if !saved_registers
                        || pending.next().is_some()
                        || cpu.gpr[1] != self.stack.start
                        || cpu.gpr[3..5] != [gpr[3] + 0x0c, 4]
                        || cpu.gpr[27] != gpr[3]
                        || cpu.msr != msr
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    return (cpu.pc == HEAP_LIST_INIT && cpu.cycles < end).then_some(stores);
                }
                16..=19 => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
            cpu.step(mem).ok()?;
        }
        None
    }
}

/// FRMH invalidation after the original shared heap mutex unlock.
pub(super) struct FrameFinalizeTail {
    pub(super) resume: u32,
    pub(super) terminal: u32,
    frame_entry: u32,
    heap_register: usize,
}

impl FrameFinalizeTail {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        if entry != HEAP_FINALIZE_ENTRY {
            return None;
        }
        let code = mem.ram(entry, HEAP_FINALIZE_BYTES as usize)?;
        let calls: Vec<_> = code
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .enumerate()
            .filter(|&(_, word)| word & 0xfc00_0003 == 0x4800_0001)
            .map(|(index, word)| {
                let pc = entry + index as u32 * 4;
                let offset = ((word << 6) as i32) >> 6;
                (pc, pc.wrapping_add_signed(offset & !3))
            })
            .collect();
        let [(save, FRAME_RECORD_SAVE_GPRS), (lock, HEAP_MUTEX_LOCK), .., (_, HEAP_LIST_REMOVE_ENTRY), (unlock, HEAP_MUTEX_UNLOCK)] =
            calls.as_slice()
        else {
            return None;
        };
        let resume = unlock + 4;
        let terminal = resume + 4;
        let restore = resume + 12;
        if restore >= entry + HEAP_FINALIZE_BYTES {
            return None;
        }

        let zero = word(mem, resume)?;
        let scratch = zero & 0x03e0_0000;
        let store = word(mem, terminal)?;
        let heap_register = ((store >> 16) & 31) as usize;
        if !matches!(scratch >> 21, 0 | 3..=12)
            || zero != (0x3800_0000 | scratch)
            || !(27..32).contains(&heap_register)
            || store != (0x9000_0000 | scratch | (heap_register as u32) << 16)
        {
            return None;
        }
        let keep_heap = 0x7c60_1b78 | (heap_register as u32) << 16; // mr rHeap,r3
        if !(save + 4..*lock)
            .step_by(4)
            .any(|pc| word(mem, pc) == Some(keep_heap))
        {
            return None;
        }
        let frame_entry = entry + 4 * u32::from(word(mem, entry)? == 0x7c08_02a6);
        let frame = word(mem, frame_entry)?;
        let size = (frame as i16).checked_neg()? as u16;
        let restore_branch =
            0x4800_0000 | (FRAME_RECORD_RESTORE_GPRS.wrapping_sub(restore) & 0x03ff_fffc);
        if frame >> 16 != 0x9421
            || word(mem, terminal + 4)? != (0x3961_0000 | u32::from(size))
            || word(mem, restore)? != restore_branch
            || !frame_record_restore_code(mem)
        {
            return None;
        }
        Some(Self {
            resume,
            terminal,
            frame_entry,
            heap_register,
        })
    }

    pub(super) fn plan(&self, cpu: &Cpu, mem: &Mem, end: u64) -> Option<Store> {
        if cpu.pc != self.resume || cpu.lr != self.resume || cpu.cycles.checked_add(2)? >= end {
            return None;
        }
        let heap = cpu.gpr[self.heap_register];
        let caller_sp = word(mem, cpu.gpr[1])?;
        let stack = stack_frame(mem, self.frame_entry, caller_sp)?;
        let return_to = word(mem, caller_sp.checked_add(4)?)? & !3;
        if heap == 0 || stack.start != cpu.gpr[1] || return_to == 0 {
            return None;
        }
        let mut protected = Vec::new();
        for (address, size) in [
            (HEAP_FINALIZE_ENTRY, HEAP_FINALIZE_BYTES),
            (FRAME_RECORD_RESTORE_GPRS, FRAME_RECORD_RESTORE_WORDS * 4),
            (return_to, 4),
            (stack.start, stack.end - stack.start),
            (heap, 0x48),
        ] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        // The original removal has cleared both links, and the FRMH remains live.
        if word(mem, heap)? != u32::from_be_bytes(*b"FRMH")
            || word(mem, heap + 4)? != 0
            || word(mem, heap + 8)? != 0
        {
            return None;
        }
        Some(Store::Word(heap, 0))
    }

    pub(super) fn verify(&self, cpu: &mut Cpu, mem: &mut Mem, store: Store) -> Option<()> {
        cpu.step(mem).ok()?;
        if cpu.pc != self.terminal || ram_store(cpu, mem, word(mem, self.terminal)?)?? != store {
            return None;
        }
        cpu.step(mem).ok()?;
        (cpu.pc == self.terminal + 4).then_some(())
    }
}

/// Publication immediately after the original shared heap initializer returns.
pub(super) struct FrameCreateTail {
    entry: u32,
    pub(super) resume: u32,
    pub(super) terminal: u32,
    heap_register: usize,
}

impl FrameCreateTail {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        if entry != FRAME_CREATE_ENTRY || word(mem, entry + FRAME_CREATE_BYTES - 4)? != BLR {
            return None;
        }
        let end = entry + FRAME_CREATE_BYTES;
        let code = mem.ram(entry, FRAME_CREATE_BYTES as usize)?;
        let mut calls = code
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .enumerate()
            .filter(|&(_, word)| word & 0xfc00_0003 == 0x4800_0001);
        let (index, instruction) = calls.next()?;
        let call = entry + index as u32 * 4;
        let displacement = ((instruction << 6) as i32) >> 6;
        if call.wrapping_add_signed(displacement & !3) != HEAP_INIT_ENTRY || calls.next().is_some()
        {
            return None;
        }
        let resume = call + 4;
        let mut heap_register = None;
        for address in (resume..end).step_by(4) {
            let instruction = word(mem, address)?;
            let opcode = instruction >> 26;
            let register = ((instruction >> 16) & 31) as usize;
            match (opcode, instruction as u16) {
                (32, 0x18 | 0x1c) if register >= 14 => {
                    if heap_register
                        .replace(register)
                        .is_some_and(|old| old != register)
                    {
                        return None;
                    }
                }
                (36, 0x3c | 0x40) if heap_register == Some(register) => {}
                (36, 0x44) if heap_register == Some(register) => {
                    return Some(Self {
                        entry,
                        resume,
                        terminal: address,
                        heap_register: register,
                    });
                }
                (16..=19, _) => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
        }
        None
    }

    pub(super) fn plan(&self, cpu: &Cpu, mem: &Mem, end: u64) -> Option<[Store; 3]> {
        let steps = u64::from((self.terminal - self.resume) / 4 + 1);
        if cpu.pc != self.resume || cpu.lr != self.resume || cpu.cycles.checked_add(steps)? >= end {
            return None;
        }
        let heap = cpu.gpr[self.heap_register];
        let front = heap.checked_add(0x48)?;
        let back = word(mem, heap.checked_add(0x1c)?)?;
        if heap == 0
            || (heap | back) & 3 != 0
            || front > back
            || word(mem, heap)? != u32::from_be_bytes(*b"FRMH")
            || word(mem, heap + 0x18)? != front
        {
            return None;
        }
        let frame_entry = self.entry + 4 * u32::from(word(mem, self.entry)? == 0x7c08_02a6);
        let caller_sp = word(mem, cpu.gpr[1])?;
        let stack = stack_frame(mem, frame_entry, caller_sp)?;
        let return_to = word(mem, caller_sp.checked_add(4)?)? & !3;
        if stack.start != cpu.gpr[1] || return_to == 0 {
            return None;
        }
        let mut protected = Vec::new();
        for (address, size) in [
            (self.entry, FRAME_CREATE_BYTES),
            (HEAP_INIT_ENTRY, HEAP_INIT_BYTES),
            (return_to, 4),
            (heap, back - heap),
            (stack.start, stack.end - stack.start),
        ] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        Some([
            Store::Word(heap + 0x3c, front),
            Store::Word(heap + 0x40, back),
            Store::Word(heap + 0x44, 0),
        ])
    }

    pub(super) fn verify(&self, cpu: &mut Cpu, mem: &mut Mem, stores: [Store; 3]) -> Option<()> {
        let heap = cpu.gpr[self.heap_register];
        let (sp, lr, msr) = (cpu.gpr[1], cpu.lr, cpu.msr);
        let mut reads = 0;
        let mut planned = stores.into_iter();
        for address in (self.resume..=self.terminal).step_by(4) {
            if cpu.pc != address {
                return None;
            }
            let instruction = word(mem, address)?;
            match instruction >> 26 {
                32 => {
                    let bit = match effective_address(cpu, instruction).checked_sub(heap)? {
                        0x18 => 1,
                        0x1c => 2,
                        _ => return None,
                    };
                    if reads & bit != 0 {
                        return None;
                    }
                    reads |= bit;
                }
                36 if ram_store(cpu, mem, instruction)?? == planned.next()? => {}
                16..=19 | 36 => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
            cpu.step(mem).ok()?;
        }
        (reads == 3
            && planned.next().is_none()
            && cpu.pc == self.terminal + 4
            && cpu.gpr[self.heap_register] == heap
            && cpu.gpr[1] == sp
            && cpu.lr == lr
            && cpu.msr == msr)
            .then_some(())
    }
}

/// E1 allocation carve's original two free-list stores after the guest saver.
pub(super) struct ExpCarveDetach {
    pub(super) resume: u32,
    pub(super) terminal_bound: u32,
    frame_entry: u32,
}

impl ExpCarveDetach {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        if entry != EXP_CARVE_ENTRY {
            return None;
        }
        mem.ram(entry, EXP_CARVE_BYTES as usize)?;
        let save = (entry..entry + 0x40).step_by(4).find(|&pc| {
            let offset = RESIZE_SAVE_GPRS.wrapping_sub(pc) & 0x03ff_fffc;
            word(mem, pc) == Some(0x4800_0001 | offset)
        })?;
        for register in 26..32 {
            let offset = (register as i16 - 32) * 4;
            let instruction = 0x900b_0000 | register << 21 | u32::from(offset as u16);
            if word(mem, RESIZE_SAVE_GPRS + (register - 26) * 4)? != instruction {
                return None;
            }
        }
        if word(mem, RESIZE_SAVE_GPRS + (RESIZE_SAVE_WORDS - 1) * 4)? != BLR {
            return None;
        }
        Some(Self {
            resume: save + 4,
            terminal_bound: entry + EXP_CARVE_BYTES - 4,
            frame_entry: entry + 4 * u32::from(word(mem, entry)? == 0x7c08_02a6),
        })
    }

    pub(super) fn plan(&self, cpu: &Cpu, mem: &Mem) -> Option<[Store; 2]> {
        if cpu.pc != self.resume || cpu.lr != self.resume {
            return None;
        }
        let [list, selected, base, size, direction]: [u32; 5] = cpu.gpr[3..8].try_into().ok()?;
        let heap = list.checked_sub(EXP_FREE_LINKS)?;
        let (bounds, head, tail) = unlocked_exp_heap(mem, heap)?;
        if bounds.start < heap.checked_add(0x50)? || size == 0 || (base | size) & 3 != 0 {
            return None;
        }
        mem.ram(heap, (bounds.end - heap) as usize)?;
        let caller_sp = word(mem, cpu.gpr[1])?;
        let stack = stack_frame(mem, self.frame_entry, caller_sp)?;
        let return_to = word(mem, caller_sp.checked_add(4)?)?;
        let return_call = return_to.checked_sub(4)?;
        let caller = match direction {
            0 => (EXP_ALLOC_FRONT_ENTRY, EXP_ALLOC_FRONT_BYTES),
            1 => (EXP_ALLOC_TAIL_ENTRY, EXP_ALLOC_TAIL_BYTES),
            _ => return None,
        };
        let offset = EXP_CARVE_ENTRY.wrapping_sub(return_call) & 0x03ff_fffc;
        if stack.start != cpu.gpr[1]
            || cpu.gpr[11] != caller_sp
            || !(caller.0..caller.0 + caller.1 - 4).contains(&return_call)
            || word(mem, return_call)? != (0x4800_0001 | offset)
            || caller_sp.checked_sub(24)? < stack.start + 8
        {
            return None;
        }
        for register in 26..32 {
            if word(mem, caller_sp - (32 - register as u32) * 4)? != cpu.gpr[register] {
                return None;
            }
        }
        let mut protected = Vec::new();
        for (address, bytes) in [
            (EXP_CARVE_ENTRY, EXP_CARVE_BYTES),
            (RESIZE_SAVE_GPRS, RESIZE_SAVE_WORDS * 4),
            caller,
            (stack.start, stack.end - stack.start),
            (heap, 0x50),
            (bounds.start, bounds.end - bounds.start),
        ] {
            reserve_span(mem, &mut protected, address, bytes)?;
        }

        let mut previous = 0;
        let mut previous_end = bounds.start;
        let mut found = None;
        walk_exp_free_records(mem, &bounds, head, tail, |node, bytes, _| {
            let payload = node.checked_add(EXP_RECORD_BYTES)?;
            let node_end = payload.checked_add(bytes)?;
            if node < previous_end
                || node_end > bounds.end
                || bytes & 3 != 0
                || word(mem, node)? != 0x4652_0000
                || word(mem, node + 8)? != previous
            {
                return None;
            }
            if node == selected {
                if base.checked_sub(payload)? > 0x7f || base.checked_add(size)? > node_end {
                    return None;
                }
                found = Some((previous, word(mem, node + 12)?, node_end));
            }
            previous = node;
            previous_end = node_end;
            Some(())
        })?;
        if tail != previous {
            return None;
        }
        let (before, after, node_end) = found?;
        exp_carve_disjoint_used(mem, heap, &bounds, selected..node_end)?;
        let forward = if before == 0 { list } else { before + 12 };
        let backward = if after == 0 { list + 4 } else { after + 8 };
        Some([Store::Word(forward, after), Store::Word(backward, before)])
    }

    pub(super) fn verify(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        stores: [Store; 2],
    ) -> Option<()> {
        let node = cpu.gpr[4];
        let (sp, lr, msr) = (cpu.gpr[1], cpu.lr, cpu.msr);
        let reads = [
            (40, node + 2),
            (32, node + 4),
            (32, node + 8),
            (32, node + 12),
        ];
        let mut seen = 0;
        let mut pending = stores.into_iter().peekable();
        while (self.resume..self.terminal_bound).contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            match opcode {
                32 | 40 => {
                    let read = (opcode, effective_address(cpu, instruction));
                    let bit = 1 << reads.iter().position(|&expected| expected == read)?;
                    if seen & bit != 0 {
                        return None;
                    }
                    seen |= bit;
                }
                36 if seen == 0b1111 && ram_store(cpu, mem, instruction)?? == pending.next()? => {
                    cpu.step(mem).ok()?;
                    if pending.peek().is_none() {
                        return (cpu.pc == pc + 4
                            && cpu.cycles < end
                            && cpu.gpr[1] == sp
                            && cpu.lr == lr
                            && cpu.msr == msr)
                            .then_some(());
                    }
                    continue;
                }
                16 | 18 if instruction & 3 == 0 => {}
                16..=19 | 36 => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
            cpu.step(mem).ok()?;
            if cpu.pc <= pc {
                return None;
            }
        }
        None
    }
}

fn exp_carve_disjoint_used(
    mem: &Mem,
    heap: u32,
    bounds: &Range<u32>,
    selected: Range<u32>,
) -> Option<()> {
    let (mut node, tail) = (word(mem, heap + 0x44)?, word(mem, heap + 0x48)?);
    let mut previous = 0;
    for _ in 0..128 {
        if node == 0 {
            break;
        }
        let used = used_exp_region(mem, node, bounds)?;
        if word(mem, node + 8)? != previous
            || (used.start < selected.end && selected.start < used.end)
        {
            return None;
        }
        previous = node;
        node = word(mem, node + 12)?;
    }
    (node == 0 && previous == tail).then_some(())
}

/// E1 expandable-heap publication after the shared initializer returns.
pub(super) struct ExpCreateTail {
    pub(super) resume: u32,
    pub(super) terminal: u32,
    heap_register: usize,
    frame_entry: u32,
}

impl ExpCreateTail {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        if entry != EXP_CREATE_ENTRY
            || word(mem, entry + 0x70)? != 0x3806_0010 // addi r0,r6,16
            || word(mem, entry + 0x78)? != 0x7c00_3850 // subf r0,r0,r7
            || word(mem, entry + 0x80)? != 0x9006_0004
            || word(mem, entry + 0x84)? != 0x90a6_0008
            || word(mem, entry + 0x88)? != 0x90a6_000c
        {
            return None;
        }
        let code = mem.ram(entry, EXP_CREATE_BYTES as usize)?;
        let mut calls = code
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .enumerate()
            .filter(|&(_, instruction)| instruction & 0xfc00_0003 == 0x4800_0001);
        let (index, instruction) = calls.next()?;
        let call = entry + index as u32 * 4;
        let displacement = ((instruction << 6) as i32) >> 6;
        if call.wrapping_add_signed(displacement & !3) != HEAP_INIT_ENTRY || calls.next().is_some()
        {
            return None;
        }
        let resume = call + 4;
        let mut heap_register = None;
        for address in (resume..entry + EXP_CREATE_BYTES).step_by(4) {
            let instruction = word(mem, address)?;
            let register = ((instruction >> 16) & 31) as usize;
            match (instruction >> 26, instruction as u16) {
                (32, 0x18 | 0x1c) if register >= 14 => {
                    if heap_register
                        .replace(register)
                        .is_some_and(|old| old != register)
                    {
                        return None;
                    }
                }
                (36, 0x48) if address > entry + 0x88 && heap_register == Some(register) => {
                    let frame_entry = entry + 4 * u32::from(word(mem, entry)? == 0x7c08_02a6);
                    return Some(Self {
                        resume,
                        terminal: address,
                        heap_register: register,
                        frame_entry,
                    });
                }
                (36 | 44, _) => {}
                (16..=19 | 32, _) => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
        }
        None
    }

    pub(super) fn plan(&self, cpu: &Cpu, mem: &Mem, end: u64) -> Option<[Store; 11]> {
        let steps = u64::from((self.terminal - self.resume) / 4 + 1);
        if cpu.pc != self.resume || cpu.lr != self.resume || cpu.cycles.checked_add(steps)? >= end {
            return None;
        }
        let heap = cpu.gpr[self.heap_register];
        let first_free = heap.checked_add(0x50)?;
        let payload = first_free.checked_add(EXP_RECORD_BYTES)?;
        let limit = word(mem, heap.checked_add(0x1c)?)?;
        if heap == 0
            || (heap | limit) & 3 != 0
            || limit.checked_sub(payload)? < 4
            || word(mem, heap)? != u32::from_be_bytes(*b"EXPH")
            || word(mem, heap + 0x18)? != first_free
        {
            return None;
        }
        let caller_sp = word(mem, cpu.gpr[1])?;
        let stack = stack_frame(mem, self.frame_entry, caller_sp)?;
        let return_to = word(mem, caller_sp.checked_add(4)?)? & !3;
        if stack.start != cpu.gpr[1] || return_to == 0 {
            return None;
        }
        let mut protected = Vec::new();
        for (address, size) in [
            (EXP_CREATE_ENTRY, EXP_CREATE_BYTES),
            (HEAP_INIT_ENTRY, HEAP_INIT_BYTES),
            (return_to, 4),
            (heap, limit - heap),
            (stack.start, stack.end - stack.start),
        ] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        Some([
            Store::Half(heap + 0x4c, 0),
            Store::Half(heap + 0x4e, 0),
            Store::Half(first_free, u16::from_be_bytes(*b"FR")),
            Store::Half(first_free + 2, 0),
            Store::Word(first_free + 4, limit - payload),
            Store::Word(first_free + 8, 0),
            Store::Word(first_free + 0xc, 0),
            Store::Word(heap + 0x3c, first_free),
            Store::Word(heap + 0x40, first_free),
            Store::Word(heap + 0x44, 0),
            Store::Word(heap + 0x48, 0),
        ])
    }

    pub(super) fn verify(&self, cpu: &mut Cpu, mem: &mut Mem, stores: [Store; 11]) -> Option<()> {
        let heap = cpu.gpr[self.heap_register];
        let (sp, lr, msr) = (cpu.gpr[1], cpu.lr, cpu.msr);
        let mut reads = 0;
        let mut planned = stores.into_iter();
        for address in (self.resume..=self.terminal).step_by(4) {
            if cpu.pc != address {
                return None;
            }
            let instruction = word(mem, address)?;
            match instruction >> 26 {
                32 => {
                    let bit = match effective_address(cpu, instruction).checked_sub(heap)? {
                        0x18 => 1,
                        0x1c => 2,
                        _ => return None,
                    };
                    if reads & bit != 0 {
                        return None;
                    }
                    reads |= bit;
                }
                36 | 44 if ram_store(cpu, mem, instruction)?? == planned.next()? => {}
                16..=19 | 36 | 44 => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
            cpu.step(mem).ok()?;
        }
        (reads == 3
            && planned.next().is_none()
            && cpu.pc == self.terminal + 4
            && cpu.gpr[self.heap_register] == heap
            && cpu.gpr[1] == sp
            && cpu.lr == lr
            && cpu.msr == msr)
            .then_some(())
    }
}

/// E1 unit-heap publication after the guest has initialized its common header.
pub(super) struct UnitCreateTail {
    pub(super) resume: u32,
    pub(super) terminal: u32,
    frame_entry: u32,
    stride_register: usize,
}

impl UnitCreateTail {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        let terminal = entry.checked_add(0x140)?;
        if entry != UNIT_CREATE_ENTRY
            || word(mem, entry + 0x14)? != 0x3903_0003 // addi r8,r3,3
            || word(mem, terminal)? != 0x7fe3_fb78
        // mr r3,r31
        {
            return None;
        }
        mem.ram(entry, UNIT_CREATE_BYTES as usize)?;
        let mut init_calls = (entry..terminal).step_by(4).filter(|&pc| {
            let displacement = HEAP_INIT_ENTRY.wrapping_sub(pc) & 0x03ff_fffc;
            word(mem, pc) == Some(0x4800_0001 | displacement)
        });
        let resume = init_calls.next()? + 4;
        if init_calls.next().is_some() {
            return None;
        }
        let mut stride_stores = (resume..terminal).step_by(4).filter_map(|pc| {
            let instruction = word(mem, pc)?;
            (instruction & !0x03e0_0000 == 0x901f_0040)
                .then_some(((instruction >> 21) & 31) as usize)
        });
        let stride_register = stride_stores.next()?;
        if stride_stores.next().is_some() || !(14..31).contains(&stride_register) {
            return None;
        }
        Some(Self {
            resume,
            terminal,
            frame_entry: entry + 4 * u32::from(word(mem, entry)? == 0x7c08_02a6),
            stride_register,
        })
    }

    pub(super) fn plan(&self, cpu: &Cpu, mem: &Mem) -> Option<Vec<Store>> {
        if cpu.pc != self.resume || cpu.lr != self.resume {
            return None;
        }
        let heap = cpu.gpr[31];
        let stride = cpu.gpr[self.stride_register];
        let head = word(mem, heap.checked_add(0x18)?)?;
        let end = word(mem, heap.checked_add(0x1c)?)?;
        let arena_size = end.checked_sub(head)?;
        if heap == 0
            || stride < 4
            || (head | end | stride) & 3 != 0
            || head < heap.checked_add(0x44)?
            || !arena_size.is_multiple_of(stride)
            || word(mem, heap)? != u32::from_be_bytes(*b"UNTH")
            || word(mem, heap + 0x38)? != 0
        {
            return None;
        }
        let blocks = arena_size / stride;
        if !(1..=MAX_UNIT_CREATE_BLOCKS).contains(&blocks) {
            return None;
        }
        let caller_sp = word(mem, cpu.gpr[1])?;
        let stack = stack_frame(mem, self.frame_entry, caller_sp)?;
        let return_to = word(mem, caller_sp.checked_add(4)?)? & !3;
        if stack.start != cpu.gpr[1] || return_to == 0 {
            return None;
        }
        let mut protected = Vec::new();
        for (address, size) in [
            (UNIT_CREATE_ENTRY, UNIT_CREATE_BYTES),
            (HEAP_INIT_ENTRY, HEAP_INIT_BYTES),
            (return_to, 4),
            (heap, end - heap),
            (stack.start, stack.end - stack.start),
        ] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        let mut stores = Vec::with_capacity(blocks as usize + 2);
        stores.extend([
            Store::Word(heap + 0x3c, head),
            Store::Word(heap + 0x40, stride),
        ]);
        for index in 0..blocks {
            let node = head + index * stride;
            let next = node + stride;
            stores.push(Store::Word(node, if next == end { 0 } else { next }));
        }
        Some(stores)
    }

    pub(super) fn verify(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        stores: &[Store],
    ) -> Option<()> {
        let (sp, lr, msr, heap) = (cpu.gpr[1], cpu.lr, cpu.msr, cpu.gpr[31]);
        let deadline = end.min(cpu.cycles.checked_add(32 + 8 * stores.len() as u64)?);
        let mut planned = stores.iter().copied();
        while (self.resume..self.terminal).contains(&cpu.pc) && cpu.cycles < deadline {
            let instruction = word(mem, cpu.pc)?;
            match instruction >> 26 {
                36 if ram_store(cpu, mem, instruction)?? == planned.next()? => {}
                16 | 18 if instruction & 3 == 0 => {}
                16..=19 | 36 => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
            cpu.step(mem).ok()?;
        }
        (cpu.pc == self.terminal
            && cpu.cycles < deadline
            && planned.next().is_none()
            && cpu.gpr[1] == sp
            && cpu.gpr[31] == heap
            && cpu.lr == lr
            && cpu.msr == msr)
            .then_some(())
    }
}

fn frame_heap_calls(mem: &Mem, entry: u32, bytes: u32, operation: HeapOperation) -> Option<()> {
    let code = mem.ram(entry, bytes as usize)?;
    let callees = code
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_be_bytes)
        .enumerate()
        .filter(|&(_, word)| word & 0xfc00_0003 == 0x4800_0001)
        .map(|(index, word)| {
            let offset = ((word << 6) as i32) >> 6;
            (entry + index as u32 * 4).wrapping_add_signed(offset & !3)
        });
    let matches = match operation {
        HeapOperation::FrameRecord => callees.eq([
            FRAME_RECORD_SAVE_GPRS,
            HEAP_MUTEX_LOCK,
            HEAP_MEMSET,
            HEAP_MUTEX_UNLOCK,
        ]),
        HeapOperation::FrameAlloc => {
            callees
                .clone()
                .eq([HEAP_MUTEX_LOCK, HEAP_MEMSET, HEAP_MUTEX_UNLOCK])
                || callees.eq([HEAP_MUTEX_LOCK, HEAP_MEMSET, HEAP_MEMSET, HEAP_MUTEX_UNLOCK])
        }
        HeapOperation::FrameCapacity => callees.eq([HEAP_IRQ_DISABLE, HEAP_IRQ_RESTORE]),
        _ => callees.eq([HEAP_MUTEX_LOCK, HEAP_MUTEX_UNLOCK]),
    };
    matches.then_some(())
}

fn frame_record_restore_code(mem: &Mem) -> bool {
    (27..32)
        .map(|register| {
            let offset = (register as i16 - 32) * 4;
            32 << 26 | register << 21 | 11 << 16 | u32::from(offset as u16)
        })
        .chain([0x800b_0004, 0x7c08_03a6, 0x7d61_5b78, BLR])
        .enumerate()
        .all(|(index, expected)| {
            word(mem, FRAME_RECORD_RESTORE_GPRS + 4 * index as u32) == Some(expected)
        })
}

fn unlocked_frame_arena(
    mem: &Mem,
    heap: u32,
    allow_unaligned_front: bool,
) -> Option<(Range<u32>, &[u8])> {
    let frame = frame_arena(mem, heap, allow_unaligned_front)?;
    (word(mem, heap + 0x38)? & 4 == 0).then_some(frame)
}

fn frame_arena(mem: &Mem, heap: u32, allow_unaligned_front: bool) -> Option<(Range<u32>, &[u8])> {
    let descriptor = mem.ram(heap, 0x48)?;
    let field = |at| u32::from_be_bytes(descriptor[at..at + 4].try_into().unwrap());
    if heap == 0 || heap & 3 != 0 || !descriptor.starts_with(b"FRMH") {
        return None;
    }
    let bounds = field(0x18)..field(0x1c);
    let arena = mem.ram(bounds.start, bounds.end.checked_sub(bounds.start)? as usize)?;
    let front = field(0x3c);
    if !allow_unaligned_front && front & 3 != 0 {
        return None;
    }
    let front = frame_byte_offset(mem, arena, front, 0)?;
    let back = frame_arena_offset(mem, arena, field(0x40), 0)?;
    if (bounds.start | bounds.end) & 3 != 0 || front > back {
        return None;
    }
    Some((bounds, arena))
}

fn frame_arena_offset(mem: &Mem, arena: &[u8], address: u32, size: usize) -> Option<usize> {
    if address & 3 != 0 {
        return None;
    }
    frame_byte_offset(mem, arena, address, size)
}

fn frame_byte_offset(mem: &Mem, arena: &[u8], address: u32, size: usize) -> Option<usize> {
    let ram = mem.ram(address, size)?;
    let offset = ram.as_ptr().addr().checked_sub(arena.as_ptr().addr())?;
    (offset.checked_add(size)? <= arena.len()).then_some(offset)
}

/// Plans E1 frame-heap rollback using raw guest record pointers.
fn frame_restore_stores(
    mem: &Mem,
    heap: u32,
    tag: u32,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, Vec<Store>)> {
    let (bounds, arena) = unlocked_frame_arena(mem, heap, false)?;
    let flags = heap + 0x38;
    reads.extend([flags, heap + 0x44]);
    let mut current = word(mem, heap + 0x44)?;
    let mut visited = BTreeSet::new();
    let mut stores = Vec::new();
    for _ in 0..128 {
        if current == 0 {
            break;
        }
        let at = frame_arena_offset(mem, arena, current, 16)?;
        if (at..at + 16).step_by(4).any(|word| !visited.insert(word)) {
            return None;
        }
        let [label, front, back, previous] = [0, 4, 8, 12]
            .map(|step| u32::from_be_bytes(arena[at + step..at + step + 4].try_into().unwrap()));
        if frame_arena_offset(mem, arena, front, 0)? > frame_arena_offset(mem, arena, back, 0)? {
            return None;
        }
        if stores.is_empty() {
            if tag != 0 {
                reads.push(current);
            }
            if tag == 0 || tag == label {
                reads.extend([current + 4, current + 8, current + 12]);
                stores.extend([
                    Store::Word(heap + 0x3c, front),
                    Store::Word(heap + 0x40, back),
                    Store::Word(heap + 0x44, previous),
                ]);
            } else {
                reads.push(current + 12);
            }
        }
        current = previous;
    }
    reads.push(flags);
    (current == 0).then_some((bounds, stores))
}

/// Shrinks the accessible frame heap to the front when no back allocation remains.
fn frame_adjust_stores(
    mem: &Mem,
    heap: u32,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, Vec<Store>, u32)> {
    let (bounds, arena) = unlocked_frame_arena(mem, heap, false)?;
    if frame_arena_offset(mem, arena, heap + 0x48, 0)? != 0 {
        return None;
    }
    let (flags, end, front, back) = (heap + 0x38, heap + 0x1c, heap + 0x3c, heap + 0x40);
    reads.extend([flags, end, back]);
    // The SDK compares raw guest words, even when the pointers physically alias.
    if word(mem, back)? != bounds.end {
        reads.push(flags);
        return Some((bounds, Vec::new(), 0));
    }
    reads.extend([front, flags]);
    let front = word(mem, front)?;
    let stores = vec![Store::Word(end, front), Store::Word(back, front)];
    Some((bounds, stores, front.wrapping_sub(heap)))
}

/// Plans an unlocked frame allocation whose original path leaves payload bytes alone.
pub(super) fn frame_alloc_stores(
    mem: &Mem,
    heap: u32,
    requested: u32,
    alignment: i32,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, Option<Store>, u32)> {
    let (bounds, arena) = unlocked_frame_arena(mem, heap, false)?;
    let magnitude = alignment.unsigned_abs();
    if !(4..=128).contains(&magnitude)
        || !magnitude.is_power_of_two()
        || requested > i32::MAX as u32
        || frame_arena_offset(mem, arena, heap + 0x48, 0)? != 0
    {
        return None;
    }
    let (flags, front, back) = (heap + 0x38, heap + 0x3c, heap + 0x40);
    let (first, last) = (word(mem, front)?, word(mem, back)?);
    // The guest's edge arithmetic uses one raw address view of the arena.
    if word(mem, flags)? & 1 != 0 || first < bounds.start || last > bounds.end || first > last {
        return None;
    }
    let mask = magnitude - 1;
    let size = requested.max(1).checked_add(3)? & !3;
    let plan = if alignment < 0 {
        reads.extend([flags, back, front]);
        let block = last.checked_sub(size)? & !mask;
        (block >= first).then_some((block, Store::Word(back, block)))
    } else {
        reads.extend([flags, front, back]);
        let block = first.checked_add(mask)? & !mask;
        let edge = block.checked_add(size)?;
        (edge <= last).then_some((block, Store::Word(front, edge)))
    };
    if let Some((result, store)) = plan {
        reads.extend([flags, flags]); // fill check before the store, lock check after it
        Some((bounds, Some(store), result))
    } else {
        reads.push(flags);
        Some((bounds, None, 0))
    }
}

/// Measures the window from the raw aligned front to the raw back cursor.
fn frame_capacity(mem: &Mem, heap: u32, alignment: i32) -> Option<(Range<u32>, u32)> {
    let alignment = alignment.checked_abs()? as u32;
    if !alignment.is_power_of_two() {
        return None;
    }
    let (bounds, _) = frame_arena(mem, heap, true)?;
    let front = word(mem, heap + 0x3c)?;
    let back = word(mem, heap + 0x40)?;
    let mask = alignment - 1;
    // The comparison uses guest pointer words, even across physical aliases.
    let aligned = front.wrapping_add(mask) & !mask;
    Some((bounds, back.saturating_sub(aligned)))
}

/// Resets either frame heap cursor, updating the saved states that remain.
fn frame_free_stores(
    mem: &Mem,
    heap: u32,
    mask: u32,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, Vec<Store>)> {
    let (bounds, arena) = unlocked_frame_arena(mem, heap, true)?;
    let (flags, front, back, head) = (heap + 0x38, heap + 0x3c, heap + 0x40, heap + 0x44);
    let free_front = mask & 1 != 0;
    let mut stores = Vec::new();
    reads.push(flags);
    if free_front {
        reads.push(heap + 0x18);
        stores.extend([Store::Word(front, bounds.start), Store::Word(head, 0)]);
    }
    if mask & 2 != 0 {
        reads.push(head);
        // The guest reads the state head after the front reset, if selected.
        let mut current = if free_front { 0 } else { word(mem, head)? };
        let mut limit = frame_byte_offset(mem, arena, word(mem, front)?, 0)?;
        for _ in 0..128 {
            if current == 0 {
                break;
            }
            let at = frame_arena_offset(mem, arena, current, 16)?;
            let saved_front = frame_byte_offset(mem, arena, word(mem, current + 4)?, 0)?;
            let saved_back = frame_arena_offset(mem, arena, word(mem, current + 8)?, 0)?;
            if at + 16 > limit || saved_front > at || saved_back < at + 16 {
                return None;
            }
            reads.extend([heap + 0x1c, current + 12]);
            stores.push(Store::Word(current + 8, bounds.end));
            current = word(mem, current + 12)?;
            limit = at;
        }
        if current != 0 {
            return None;
        }
        reads.push(heap + 0x1c);
        stores.push(Store::Word(back, bounds.end));
    }
    reads.push(flags);
    Some((bounds, stores))
}

/// Appends a saved state at the aligned record address, below the new front.
fn frame_record_stores(
    mem: &Mem,
    heap: u32,
    tag: u32,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, Vec<Store>)> {
    let (bounds, arena) = unlocked_frame_arena(mem, heap, true)?;
    let (flags, front_word, back_word, head_word) =
        (heap + 0x38, heap + 0x3c, heap + 0x40, heap + 0x44);
    let (front, back) = (word(mem, front_word)?, word(mem, back_word)?);
    if word(mem, flags)? & 1 != 0
        || frame_arena_offset(mem, arena, heap + 0x48, 0)? != 0
        || front < bounds.start
        || front > back
        || back > bounds.end
    {
        return None;
    }
    let record = front.checked_add(3)? & !3;
    let next_front = record.checked_add(16)?;
    reads.extend([flags, front_word, back_word]);
    if next_front > back {
        reads.push(flags);
        return Some((bounds, Vec::new()));
    }
    let head = word(mem, head_word)?;
    if head != 0
        && frame_arena_offset(mem, arena, head, 16)? + 16 > frame_byte_offset(mem, arena, front, 0)?
    {
        return None;
    }
    reads.extend([flags, back_word, head_word, flags]);
    Some((
        bounds,
        vec![
            Store::Word(front_word, next_front),
            Store::Word(record, tag),
            Store::Word(record + 4, front),
            Store::Word(record + 8, back),
            Store::Word(record + 12, head),
            Store::Word(head_word, record),
        ],
    ))
}

fn walk_exp_free_list(
    mem: &Mem,
    heap: u32,
    visit: impl FnMut(u32, u32, usize) -> Option<()>,
) -> Option<Range<u32>> {
    let (bounds, head, tail) = unlocked_exp_heap(mem, heap)?;
    walk_exp_free_records(mem, &bounds, head, tail, visit)?;
    Some(bounds)
}

fn walk_exp_free_records(
    mem: &Mem,
    bounds: &Range<u32>,
    mut current: u32,
    tail: u32,
    mut visit: impl FnMut(u32, u32, usize) -> Option<()>,
) -> Option<()> {
    let arena = mem.ram(bounds.start, (bounds.end - bounds.start) as usize)?;
    let mut previous = 0;
    let mut visited = BTreeSet::new();
    for _ in 0..128 {
        if current == 0 {
            break;
        }
        let header = mem.ram(current, 16)?;
        let offset = header.as_ptr().addr().checked_sub(arena.as_ptr().addr())?;
        let end_offset = offset.checked_add(16)?;
        if current & 3 != 0
            || end_offset > arena.len()
            || header[..2] != *b"FR"
            || (offset..end_offset)
                .step_by(4)
                .any(|word| !visited.insert(word))
        {
            return None;
        }
        let word = |at| u32::from_be_bytes(header[at..at + 4].try_into().unwrap());
        if !same_header(mem, word(8), previous) {
            return None;
        }
        visit(current, word(4), arena.len() - end_offset)?;
        previous = current;
        current = word(12);
    }
    (current == 0 && same_header(mem, tail, previous)).then_some(())
}

/// Plans the terminal free record removal performed by MEMAdjustExpHeap.
fn exp_adjust_stores(
    mem: &Mem,
    heap: u32,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, Vec<Store>, u32)> {
    let (bounds, _, tail) = unlocked_exp_heap(mem, heap)?;
    let arena_len = (bounds.end - bounds.start) as usize;
    let mut previous_end = 0;
    walk_exp_free_list(mem, heap, |_, size, remaining| {
        let payload = arena_len - remaining;
        if size as usize > remaining || payload - (EXP_RECORD_BYTES as usize) < previous_end {
            return None;
        }
        previous_end = payload + size as usize;
        Some(())
    })?;

    let end_field = heap + 0x1c;
    let tail_field = heap + EXP_FREE_LINKS + 4;
    reads.extend([heap + 0x38, tail_field]);
    if tail == 0 {
        return Some((bounds, Vec::new(), 0));
    }
    let size_field = tail.checked_add(4)?;
    let block_end = tail
        .checked_add(EXP_RECORD_BYTES)?
        .checked_add(word(mem, size_field)?)?;
    reads.extend([size_field, end_field]);
    if block_end != bounds.end {
        return Some((bounds, Vec::new(), 0));
    }

    let previous_field = tail.checked_add(8)?;
    let next_field = tail.checked_add(12)?;
    let previous = word(mem, previous_field)?;
    reads.extend([previous_field, next_field]);
    let unlinked = if previous == 0 {
        heap + EXP_FREE_LINKS
    } else {
        previous.checked_add(12)?
    };
    let stores = vec![
        Store::Word(unlinked, 0),
        Store::Word(tail_field, previous),
        Store::Word(end_field, tail),
    ];
    Some((bounds, stores, tail.wrapping_sub(heap)))
}

/// Checks the live allocation and free-list neighborhood before shrinking it.
fn exp_resize_shrink(
    mem: &Mem,
    heap: u32,
    block: u32,
    size: u32,
) -> Option<(Range<u32>, RecyclePrefix, Store)> {
    let (bounds, allocated) = checked_exp_allocation(mem, heap, block, None)?;
    let (prefix, store) = exp_resize_shrink_plan(heap, block, size, allocated.end)?;
    Some((bounds, prefix, store))
}

fn exp_resize_shrink_plan(
    heap: u32,
    block: u32,
    size: u32,
    old_end: u32,
) -> Option<(RecyclePrefix, Store)> {
    let start = block.checked_add(size)?;
    if size == 0 || start >= old_end {
        return None;
    }
    Some((
        RecyclePrefix {
            list: heap + EXP_FREE_LINKS,
            region: start..old_end,
        },
        Store::Word(block - 12, size),
    ))
}

fn exp_free_prefix(
    mem: &Mem,
    heap: u32,
    block: u32,
    bounds: &Range<u32>,
    free_tail: u32,
) -> Option<(RecyclePrefix, [Store; 2])> {
    let allocated = checked_exp_allocation_in(mem, heap, block, None, bounds, free_tail)?;
    let before = word(mem, block - 8)?;
    let after = word(mem, block - 4)?;
    let forward = if before == 0 {
        heap + 0x44
    } else {
        before + 12
    };
    let backward = if after == 0 { heap + 0x48 } else { after + 8 };
    Some((
        RecyclePrefix {
            list: heap + EXP_FREE_LINKS,
            region: allocated,
        },
        [Store::Word(forward, after), Store::Word(backward, before)],
    ))
}

/// The release of a used record inside the original heap mutex critical section.
pub(super) struct LockedExpFree {
    pub(super) resume: u32,
    pub(super) terminal: u32,
    frame_entry: u32,
    heap_register: usize,
    block_register: usize,
}

fn saved_argument(mem: &Mem, code: Range<u32>, from: u32) -> Option<usize> {
    let instruction = 0x7c00_0378 | from << 21 | from << 11; // mr rN,rFrom
    let mut registers = code.step_by(4).filter_map(|pc| {
        let saved = word(mem, pc)?;
        let register = ((saved >> 16) & 31) as usize;
        ((14..32).contains(&register) && saved & !0x001f_0000 == instruction).then_some(register)
    });
    let register = registers.next()?;
    registers.next().is_none().then_some(register)
}

/// The shrink path after the guest acquired the expandable heap mutex.
pub(super) struct LockedExpShrink {
    pub(super) resume: u32,
    pub(super) terminal: u32,
    frame_entry: u32,
    heap_register: usize,
    block_register: usize,
    size_register: usize,
}

impl LockedExpShrink {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        let terminal = EXP_RESIZE_RECYCLE_CALL;
        let calls = |pc: u32, target: u32| {
            let displacement = target.wrapping_sub(pc) & 0x03ff_fffc;
            word(mem, pc) == Some(0x4800_0001 | displacement)
        };
        if entry != EXP_RESIZE_CALL_ENTRY || !calls(terminal, EXP_RECYCLE_ENTRY) {
            return None;
        }
        let lock = (entry..terminal)
            .step_by(4)
            .find(|&pc| calls(pc, HEAP_MUTEX_LOCK))?;
        let unlock = (terminal + 4..entry + EXP_RESIZE_BYTES)
            .step_by(4)
            .find(|&pc| calls(pc, HEAP_MUTEX_UNLOCK))?;
        let heap_register = saved_argument(mem, entry..lock, 3)?;
        let block_register = saved_argument(mem, entry..lock, 4)?;
        let mutex_arg = 0x3860_0020 | (heap_register as u32) << 16;
        if heap_register == block_register
            || word(mem, lock.checked_sub(4)?)? != mutex_arg
            || word(mem, unlock.checked_sub(4)?)? != mutex_arg
        {
            return None;
        }
        let size_field_store = 0x9000_fff4 | (block_register as u32) << 16;
        let mut size_stores = (terminal - 28..terminal).step_by(4).filter_map(|pc| {
            let instruction = word(mem, pc)?;
            (instruction & !0x03e0_0000 == size_field_store)
                .then_some(((instruction >> 21) & 31) as usize)
        });
        let size_register = size_stores.next()?;
        if size_stores.next().is_some() || !(14..32).contains(&size_register) {
            return None;
        }
        Some(Self {
            resume: lock + 4,
            terminal,
            frame_entry: entry + 4 * u32::from(word(mem, entry)? == 0x7c08_02a6),
            heap_register,
            block_register,
            size_register,
        })
    }

    pub(super) fn plan(&self, cpu: &Cpu, mem: &Mem) -> Option<[Store; 3]> {
        if cpu.pc != self.resume || cpu.lr != self.resume {
            return None;
        }
        let heap = cpu.gpr[self.heap_register];
        let block = cpu.gpr[self.block_register];
        let size = cpu.gpr[self.size_register];
        let (_, bounds) = exp_heap_descriptor(mem, heap)?;
        let owner = locked_exp_heap_owner(mem, heap)?;
        if size & 3 != 0 || !is_running_thread(mem, owner) {
            return None;
        }
        let caller_sp = word(mem, cpu.gpr[1])?;
        let stack = stack_frame(mem, self.frame_entry, caller_sp)?;
        let return_to = word(mem, caller_sp.checked_add(4)?)? & !3;
        let pair = stack.start.checked_add(8)?;
        if stack.start != cpu.gpr[1]
            || pair.checked_add(8)? > caller_sp.checked_sub((RESIZE_SAVE_WORDS - 1) * 4)?
            || return_to == 0
        {
            return None;
        }
        let mut protected = Vec::new();
        for (address, bytes) in [
            (EXP_RESIZE_CALL_ENTRY, EXP_RESIZE_BYTES),
            (EXP_RECYCLE_ENTRY, EXP_RECYCLE_BYTES),
            (HEAP_MUTEX_LOCK, 4),
            (HEAP_MUTEX_UNLOCK, 4),
            (return_to, 4),
            (CURRENT_THREAD, 4),
            (owner, THREAD_BYTES),
            (heap, 0x50),
            (bounds.start, bounds.end - bounds.start),
            (stack.start, stack.end - stack.start),
        ] {
            reserve_span(mem, &mut protected, address, bytes)?;
        }
        let free_tail = word(mem, heap + EXP_FREE_LINKS + 4)?;
        let allocated = checked_exp_allocation_in(mem, heap, block, None, &bounds, free_tail)?;
        let (prefix, store) = exp_resize_shrink_plan(heap, block, size, allocated.end)?;
        Some([
            Store::Word(pair, prefix.region.start),
            Store::Word(pair + 4, prefix.region.end),
            store,
        ])
    }

    pub(super) fn verify(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        stores: [Store; 3],
    ) -> Option<()> {
        let (heap, block) = (cpu.gpr[self.heap_register], cpu.gpr[self.block_register]);
        let (sp, msr) = (cpu.gpr[1], cpu.msr);
        let mut read_size = false;
        let mut pending = stores.into_iter();
        while (self.resume..=self.terminal).contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            match instruction >> 26 {
                32 if !read_size && effective_address(cpu, instruction) == block - 12 => {
                    read_size = true;
                }
                36 if read_size && ram_store(cpu, mem, instruction)?? == pending.next()? => {}
                18 if pc == self.terminal && instruction & 3 == 1 => {
                    if !read_size
                        || pending.next().is_some()
                        || cpu.gpr[3..5] != [heap + EXP_FREE_LINKS, sp + 8]
                        || cpu.gpr[self.heap_register] != heap
                        || cpu.gpr[self.block_register] != block
                        || cpu.gpr[1] != sp
                        || cpu.msr != msr
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    return (cpu.pc == EXP_RECYCLE_ENTRY && cpu.cycles < end).then_some(());
                }
                16 | 18 if instruction & 3 == 0 => {}
                16..=19 | 32 | 36 => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
            cpu.step(mem).ok()?;
            if cpu.pc <= pc {
                return None;
            }
        }
        None
    }
}

impl LockedExpFree {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        if entry != EXP_FREE_CALL_ENTRY {
            return None;
        }
        let code = mem.ram(entry, EXP_FREE_CALL_BYTES as usize)?;
        let mut calls = code
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_be_bytes)
            .enumerate()
            .filter(|&(_, instruction)| instruction & 0xfc00_0003 == 0x4800_0001)
            .map(|(index, instruction)| {
                let pc = entry + index as u32 * 4;
                let offset = ((instruction << 6) as i32) >> 6;
                (pc, pc.wrapping_add_signed(offset & !3))
            });
        let (lock, HEAP_MUTEX_LOCK) = calls.next()? else {
            return None;
        };
        let (terminal, EXP_RECYCLE_ENTRY) = calls.next()? else {
            return None;
        };
        let (unlock, HEAP_MUTEX_UNLOCK) = calls.next()? else {
            return None;
        };
        if terminal != EXP_FREE_RECYCLE_CALL || calls.next().is_some() {
            return None;
        }
        let heap_register = saved_argument(mem, entry..lock, 3)?;
        let block_register = saved_argument(mem, entry..lock, 4)?;
        let mutex_arg = 0x3860_0020 | (heap_register as u32) << 16; // addi r3,rHeap,0x20
        if heap_register == block_register
            || word(mem, lock.checked_sub(4)?)? != mutex_arg
            || word(mem, unlock.checked_sub(4)?)? != mutex_arg
        {
            return None;
        }
        Some(Self {
            resume: lock + 4,
            terminal,
            frame_entry: entry + 4 * u32::from(word(mem, entry)? == 0x7c08_02a6),
            heap_register,
            block_register,
        })
    }

    pub(super) fn plan(&self, cpu: &Cpu, mem: &Mem) -> Option<[Store; 4]> {
        if cpu.pc != self.resume || cpu.lr != self.resume {
            return None;
        }
        let heap = cpu.gpr[self.heap_register];
        let block = cpu.gpr[self.block_register];
        let (_, bounds) = exp_heap_descriptor(mem, heap)?;
        let current = locked_exp_heap_owner(mem, heap)?;
        let caller_sp = word(mem, cpu.gpr[1])?;
        let stack = stack_frame(mem, self.frame_entry, caller_sp)?;
        let return_to = word(mem, caller_sp.checked_add(4)?)? & !3;
        let pair = stack.start.checked_add(8)?;
        if stack.start != cpu.gpr[1]
            || pair.checked_add(8)? > caller_sp.checked_sub(8)?
            || return_to == 0
        {
            return None;
        }
        let mut protected = Vec::new();
        for (address, size) in [
            (EXP_FREE_CALL_ENTRY, EXP_FREE_CALL_BYTES),
            (HEAP_MUTEX_LOCK, 4),
            (HEAP_MUTEX_UNLOCK, 4),
            (EXP_RECYCLE_ENTRY, EXP_RECYCLE_BYTES),
            (return_to, 4),
            (CURRENT_THREAD, 4),
            (current, THREAD_BYTES),
            (heap, 0x50),
            (bounds.start, bounds.end - bounds.start),
            (stack.start, stack.end - stack.start),
        ] {
            reserve_span(mem, &mut protected, address, size)?;
        }
        let (prefix, [forward, backward]) =
            exp_free_prefix(mem, heap, block, &bounds, word(mem, heap + 0x40)?)?;
        Some([
            forward,
            backward,
            Store::Word(pair, prefix.region.start),
            Store::Word(pair + 4, prefix.region.end),
        ])
    }

    pub(super) fn verify(
        &self,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
        stores: [Store; 4],
    ) -> Option<()> {
        let (heap, block) = (cpu.gpr[self.heap_register], cpu.gpr[self.block_register]);
        let (sp, msr) = (cpu.gpr[1], cpu.msr);
        let mut reads = [
            (40, block - 14),
            (32, block - 12),
            (32, block - 8),
            (32, block - 4),
        ]
        .into_iter()
        .peekable();
        let mut pending = stores.into_iter();
        while (self.resume..=self.terminal).contains(&cpu.pc) && cpu.cycles < end {
            let pc = cpu.pc;
            let instruction = word(mem, pc)?;
            let opcode = instruction >> 26;
            match opcode {
                32 | 40 if reads.next() == Some((opcode, effective_address(cpu, instruction))) => {}
                36 if reads.peek().is_none()
                    && ram_store(cpu, mem, instruction)?? == pending.next()? => {}
                18 if pc == self.terminal && instruction & 3 == 1 => {
                    if pending.next().is_some()
                        || reads.next().is_some()
                        || cpu.gpr[3..5] != [heap + EXP_FREE_LINKS, sp + 8]
                        || cpu.gpr[self.heap_register] != heap
                        || cpu.gpr[self.block_register] != block
                        || cpu.gpr[1] != sp
                        || cpu.msr != msr
                    {
                        return None;
                    }
                    cpu.step(mem).ok()?;
                    return (cpu.pc == EXP_RECYCLE_ENTRY && cpu.cycles < end).then_some(());
                }
                16 | 18 if instruction & 3 == 0 => {}
                16..=19 | 32 | 36 | 40 => return None,
                _ if plain(instruction) || arithmetic(instruction) => {}
                _ => return None,
            }
            cpu.step(mem).ok()?;
            if cpu.pc <= pc {
                return None;
            }
        }
        None
    }
}

/// Verifies growth into the adjoining free record and plans any remainder.
fn exp_resize_grow(
    mem: &Mem,
    heap: u32,
    block: u32,
    request: u32,
    reads: &mut Vec<u32>,
) -> Option<(Range<u32>, u32, Vec<Store>, u32)> {
    let (bounds, _, _) = unlocked_exp_heap(mem, heap)?;
    let flags = heap.checked_add(0x38)?;
    let header = block.checked_sub(EXP_RECORD_BYTES)?;
    let allocated = used_exp_region(mem, header, &bounds)?;
    let neighbor = allocated.end;
    let payload = neighbor.checked_add(EXP_RECORD_BYTES)?;
    if payload > bounds.end || word(mem, neighbor)? != 0x4652_0000 {
        return None;
    }
    let end = payload.checked_add(word(mem, neighbor + 4)?)?;
    let want = block.checked_add(request)?;
    let remaining = end.checked_sub(want)?;
    if want <= neighbor {
        return None;
    }
    let (bounds, _) = checked_exp_allocation(mem, heap, block, Some(end))?;
    let list = heap + EXP_FREE_LINKS;
    reads.extend([
        flags,
        block - 12,
        list,
        neighbor + 4,
        neighbor + 8,
        neighbor + 12,
    ]);
    let mut found = false;
    walk_exp_free_list(mem, heap, |address, _, _| {
        if address == neighbor {
            found = true;
        } else if !found {
            reads.push(address + 12);
        }
        Some(())
    })?;
    if !found {
        return None;
    }

    let before = word(mem, neighbor + 8)?;
    let after = word(mem, neighbor + 12)?;
    let forward = if before == 0 { list } else { before + 12 };
    let backward = if after == 0 { list + 4 } else { after + 8 };
    let split = remaining >= EXP_RECORD_BYTES;
    let size = if split { request } else { end - block };
    let mut stores = vec![
        Store::Word(forward, after),
        Store::Word(backward, before),
        Store::Word(block - 12, size),
    ];
    if split {
        // The guest reads the updated forward link while inserting the remainder.
        reads.push(forward);
        stores.extend([
            Store::Half(want, 0x4652),
            Store::Half(want + 2, 0),
            Store::Word(want + 4, remaining - EXP_RECORD_BYTES),
            Store::Word(want + 12, 0),
            Store::Word(want + 8, before),
            Store::Word(forward, want),
            Store::Word(want + 12, after),
            Store::Word(backward, want),
        ]);
    }
    Some((bounds, neighbor, stores, size))
}

// Equality returns before the guest loads heap flags or list links.
fn exp_resize_unchanged(mem: &Mem, heap: u32, block: u32) -> Option<Range<u32>> {
    let (_, bounds) = exp_heap_descriptor(mem, heap)?;
    let header = block.checked_sub(EXP_RECORD_BYTES)?;
    let arena = mem.ram(bounds.start, (bounds.end - bounds.start) as usize)?;
    let raw = mem.ram(header, EXP_RECORD_BYTES as usize)?;
    let offset = raw.as_ptr().addr().checked_sub(arena.as_ptr().addr())?;
    if header & 3 != 0 || offset.checked_add(EXP_RECORD_BYTES as usize)? > arena.len() {
        return None;
    }
    used_exp_region(mem, bounds.start + offset as u32, &bounds)?;
    Some(bounds)
}

// The original grow attempt returns zero after a miss or short adjoining
// record. It rereads the lock flag before taking the failure epilogue.
fn exp_resize_failed_growth(
    mem: &Mem,
    heap: u32,
    block: u32,
    request: u32,
    reads: &mut Vec<u32>,
) -> Option<Range<u32>> {
    let (bounds, allocated) = checked_exp_allocation(mem, heap, block, None)?;
    let want = block.checked_add(request)?;
    if want <= allocated.end {
        return None;
    }
    let flags = heap + 0x38;
    let size = block - 12;
    reads.extend([size, flags, size, heap + EXP_FREE_LINKS]);

    let mut found = false;
    walk_exp_free_list(mem, heap, |address, available, _| {
        if !found {
            if address == allocated.end {
                let end = address
                    .checked_add(EXP_RECORD_BYTES)?
                    .checked_add(available)?;
                if end >= want {
                    return None;
                }
                reads.push(address + 4);
                found = true;
            } else {
                reads.push(address + 12);
            }
        }
        Some(())
    })?;
    reads.push(flags);
    Some(bounds)
}

fn checked_exp_allocation(
    mem: &Mem,
    heap: u32,
    block: u32,
    grow_end: Option<u32>,
) -> Option<(Range<u32>, Range<u32>)> {
    let (bounds, _, free_tail) = unlocked_exp_heap(mem, heap)?;
    let allocated = checked_exp_allocation_in(mem, heap, block, grow_end, &bounds, free_tail)?;
    Some((bounds, allocated))
}

fn checked_exp_allocation_in(
    mem: &Mem,
    heap: u32,
    block: u32,
    grow_end: Option<u32>,
    bounds: &Range<u32>,
    free_tail: u32,
) -> Option<Range<u32>> {
    let header = block.checked_sub(EXP_RECORD_BYTES)?;
    let allocated = used_exp_region(mem, header, bounds)?;
    let occupied_end = grow_end.unwrap_or(allocated.end);
    if occupied_end < allocated.end || occupied_end > bounds.end {
        return None;
    }
    let (mut node, tail) = (word(mem, heap + 0x44)?, word(mem, heap + 0x48)?);
    let mut previous = 0;
    let mut found = false;
    for _ in 0..128 {
        if node == 0 {
            break;
        }
        let region = used_exp_region(mem, node, bounds)?;
        if word(mem, node + 8)? != previous
            || (node != header && region.start < occupied_end && allocated.start < region.end)
        {
            return None;
        }
        found |= node == header;
        previous = node;
        node = word(mem, node + 12)?;
    }
    if !found || node != 0 || previous != tail {
        return None;
    }

    let mut previous_end = bounds.start;
    let mut previous_free = 0;
    walk_exp_free_records(
        mem,
        bounds,
        word(mem, heap + EXP_FREE_LINKS)?,
        free_tail,
        |address, bytes, _| {
            let end = address.checked_add(EXP_RECORD_BYTES)?.checked_add(bytes)?;
            if word(mem, address)? != 0x4652_0000
                || word(mem, address + 8)? != previous_free
                || address < previous_end
                || end > bounds.end
                || (address < allocated.end && allocated.start < end)
            {
                return None;
            }
            previous_free = address;
            previous_end = end;
            Some(())
        },
    )?;
    if previous_free != free_tail {
        return None;
    }
    Some(allocated)
}

fn used_exp_region(mem: &Mem, header: u32, bounds: &Range<u32>) -> Option<Range<u32>> {
    if header & 3 != 0
        || header < bounds.start
        || header.checked_add(EXP_RECORD_BYTES)? > bounds.end
    {
        return None;
    }
    let tag = word(mem, header)?;
    let size = word(mem, header + 4)?;
    let start = header.checked_sub((tag >> 8) & 0x7f)?;
    let end = header.checked_add(EXP_RECORD_BYTES)?.checked_add(size)?;
    (tag >> 16 == 0x5544 && start >= bounds.start && end <= bounds.end && (start | end) & 3 == 0)
        .then_some(start..end)
}

struct LockedRecycleCaller {
    code: (u32, u32),
    owner: u32,
    frame_tail: Range<u32>,
    return_to: u32,
}

fn locked_recycle_caller(
    mem: &Mem,
    entry: u32,
    cpu: &Cpu,
    heap: u32,
    bounds: &Range<u32>,
    region: &Range<u32>,
) -> Option<LockedRecycleCaller> {
    if entry != EXP_RECYCLE_ENTRY {
        return None;
    }
    let owner = locked_exp_heap_owner(mem, heap)?;
    let (code, frame_entry, saved_bytes) = match cpu.lr.checked_sub(4)? {
        EXP_FREE_RECYCLE_CALL => {
            let wrapper = LockedExpFree::discover(mem, EXP_FREE_CALL_ENTRY)?;
            let block = cpu.gpr[wrapper.block_register];
            let reclaimed = used_exp_region(mem, block.checked_sub(EXP_RECORD_BYTES)?, bounds)?;
            if cpu.gpr[wrapper.heap_register] != heap || *region != reclaimed {
                return None;
            }
            (
                (EXP_FREE_CALL_ENTRY, EXP_FREE_CALL_BYTES),
                wrapper.frame_entry,
                8,
            )
        }
        EXP_RESIZE_RECYCLE_CALL => {
            let wrapper = LockedExpShrink::discover(mem, EXP_RESIZE_CALL_ENTRY)?;
            if cpu.gpr[wrapper.heap_register] != heap || !is_running_thread(mem, owner) {
                return None;
            }
            check_locked_shrink_recycle(mem, cpu, heap, bounds, region, &wrapper)?;
            (
                (EXP_RESIZE_CALL_ENTRY, EXP_RESIZE_BYTES),
                wrapper.frame_entry,
                (RESIZE_SAVE_WORDS - 1) * 4,
            )
        }
        _ => return None,
    };
    let sp = cpu.gpr[1];
    let caller_sp = word(mem, sp)?;
    let frame = stack_frame(mem, frame_entry, caller_sp)?;
    let pair = sp.checked_add(8)?;
    let tail = pair.checked_add(8)?;
    let return_to = word(mem, caller_sp.checked_add(4)?)? & !3;
    if frame.start != sp
        || cpu.gpr[4] != pair
        || tail > caller_sp.checked_sub(saved_bytes)?
        || return_to == 0
    {
        return None;
    }
    Some(LockedRecycleCaller {
        code,
        owner,
        frame_tail: tail..frame.end,
        return_to,
    })
}

fn check_locked_shrink_recycle(
    mem: &Mem,
    cpu: &Cpu,
    heap: u32,
    bounds: &Range<u32>,
    region: &Range<u32>,
    wrapper: &LockedExpShrink,
) -> Option<()> {
    // The post-lock load and the guest rollback use the same saved size.
    let load = word(mem, wrapper.resume)?;
    let old_register = ((load >> 21) & 31) as usize;
    let block_base = (wrapper.block_register as u32) << 16;
    let old_field = ((old_register as u32) << 21) | block_base | 0xfff4;
    if !(14..32).contains(&old_register)
        || [
            wrapper.heap_register,
            wrapper.block_register,
            wrapper.size_register,
        ]
        .contains(&old_register)
        || load != 0x8000_0000 | old_field
        || word(mem, wrapper.terminal + 4)? != 0x2c03_0000
        || word(mem, wrapper.terminal + 8)? != 0x4082_0008
        || word(mem, wrapper.terminal + 12)? != 0x9000_0000 | old_field
    {
        return None;
    }
    let block = cpu.gpr[wrapper.block_register];
    let size = cpu.gpr[wrapper.size_register];
    let old_end = block.checked_add(cpu.gpr[old_register])?;
    let (prefix, _) = exp_resize_shrink_plan(heap, block, size, old_end)?;
    let free_tail = word(mem, heap + EXP_FREE_LINKS + 4)?;
    let allocated = checked_exp_allocation_in(mem, heap, block, Some(old_end), bounds, free_tail)?;
    (*region == prefix.region && allocated.end == region.start).then_some(())
}

fn check_short_resize_recycle(
    mem: &Mem,
    entry: u32,
    cpu: &Cpu,
    heap: u32,
    region: &Range<u32>,
) -> Option<()> {
    let displacement = EXP_RECYCLE_ENTRY.wrapping_sub(EXP_RESIZE_RECYCLE_CALL);
    if entry != EXP_RECYCLE_ENTRY
        || cpu.lr != EXP_RESIZE_RECYCLE_CALL + 4
        || word(mem, EXP_RESIZE_RECYCLE_CALL)? != (0x4800_0001 | (displacement & 0x03ff_fffc))
        || cpu.gpr[4] != cpu.gpr[1].checked_add(8)?
    {
        return None;
    }
    let prefix = EXP_RESIZE_CALL_ENTRY..EXP_RESIZE_CALL_ENTRY + 0x38;
    let block = cpu.gpr[saved_argument(mem, prefix, 4)?];
    let (_, allocated) = checked_exp_allocation(mem, heap, block, Some(region.end))?;
    // The guest stored the new, nonzero size before the call.
    (block < region.start && allocated.end == region.start).then_some(())
}

/// Plans the two adjacent unlinks and insertion performed by RecycleRegion_.
fn exp_recycle_stores(
    mem: &Mem,
    heap: u32,
    region: Range<u32>,
    bounds: &Range<u32>,
) -> Option<(Vec<Store>, u32)> {
    let list = heap.checked_add(EXP_FREE_LINKS)?;
    let (mut node, tail) = (word(mem, list)?, word(mem, list.checked_add(4)?)?);
    let (mut start, mut end) = (region.start, region.end);
    if (start | end) & 3 != 0 || start >= end || start < bounds.start || end > bounds.end {
        return None;
    }

    // The original compares raw pointers when finding neighbors. Require one
    // address view for the arena and its records, and validate every link.
    let mut nodes: Vec<Range<u32>> = Vec::new();
    let (mut previous, mut previous_end) = (0, bounds.start);
    for _ in 0..128 {
        if node == 0 {
            break;
        }
        if node & 3 != 0 || node < previous_end || node.checked_add(EXP_RECORD_BYTES)? > bounds.end
        {
            return None;
        }
        let node_end = node
            .checked_add(EXP_RECORD_BYTES)?
            .checked_add(word(mem, node + 4)?)?;
        if node_end > bounds.end
            || (node < end && start < node_end)
            || word(mem, node)? != 0x4652_0000
            || word(mem, node + 8)? != previous
        {
            return None;
        }
        nodes.push(node..node_end);
        (previous, previous_end) = (node, node_end);
        node = word(mem, node + 12)?;
    }
    if node != 0 || tail != previous {
        return None;
    }

    let previous_link = |prev| if prev == 0 { list } else { prev + 12 };
    let next_link = |next| if next == 0 { list + 4 } else { next + 8 };
    let index = nodes.partition_point(|node| node.start < start);
    let address = |index: usize| nodes.get(index).map_or(0, |node| node.start);
    let left = index.checked_sub(1).and_then(|index| nodes.get(index));
    let mut prev = left.map_or(0, |node| node.start);
    let mut next = address(index);
    let mut stores = Vec::with_capacity(12);

    if let Some(right) = nodes.get(index).filter(|node| node.start == end) {
        end = right.end;
        next = address(index + 1);
        stores.extend([
            Store::Word(previous_link(prev), next),
            Store::Word(next_link(next), prev),
        ]);
    }
    if let Some(left) = left.filter(|node| node.end == start) {
        start = left.start;
        prev = index.checked_sub(2).map_or(0, address);
        stores.extend([
            Store::Word(previous_link(prev), next),
            Store::Word(next_link(next), prev),
        ]);
    }

    // A short release with no adjacent record cannot hold an FR header.
    if end - start < EXP_RECORD_BYTES {
        return Some((stores, 0));
    }

    stores.extend([
        Store::Half(start, 0x4652),
        Store::Half(start + 2, 0),
        Store::Word(start + 4, end - start - EXP_RECORD_BYTES),
        Store::Word(start + 12, 0),
        Store::Word(start + 8, prev),
        Store::Word(previous_link(prev), start),
        Store::Word(start + 12, next),
        Store::Word(next_link(next), start),
    ]);
    Some((stores, 1))
}

fn same_header(mem: &Mem, first: u32, second: u32) -> bool {
    first == second
        || (first != 0
            && second != 0
            && (first | second) & 3 == 0
            && mem
                .ram(first, 16)
                .zip(mem.ram(second, 16))
                .is_some_and(|(first, second)| first.as_ptr() == second.as_ptr()))
}

/// A fixed arena that allocates the lowest aligned address that fits.
pub struct HeapArena {
    bounds: Range<u64>,
    /// Both maps store exclusive ends keyed by start address.
    free: BTreeMap<u64, u64>,
    used: BTreeMap<u64, u64>,
}

impl HeapArena {
    /// Creates a nonempty arena if its exclusive end is representable.
    pub fn new(base: u64, size: u64) -> Option<Self> {
        if size == 0 {
            return None;
        }
        let end = base.checked_add(size)?;
        Some(Self {
            bounds: base..end,
            free: BTreeMap::from([(base, end)]),
            used: BTreeMap::new(),
        })
    }

    /// Borrows this arena and the memory backing its entire address range.
    /// The caller reserves that range, including its mirrors, from other
    /// allocators. Rebind after restoring the arena and guest memory.
    pub fn bind_guest_ram<'a>(&'a mut self, mem: &'a mut Mem) -> Option<GuestHeap<'a>> {
        let base = u32::try_from(self.bounds.start).ok()?;
        let size = usize::try_from(self.bounds.end - self.bounds.start).ok()?;
        if size > mem.ram_to_bank_end(base)?.len() {
            return None;
        }
        Some(GuestHeap { arena: self, mem })
    }

    /// Allocates `size` bytes with a power-of-two `align` in bytes.
    /// Returns `None` for invalid requests or insufficient contiguous space.
    pub fn allocate(&mut self, size: u64, align: u64) -> Option<Range<u64>> {
        if size == 0 || !align.is_power_of_two() {
            return None;
        }
        let mask = align - 1;
        let (free_start, free_end, start, end) =
            self.free.iter().find_map(|(&free_start, &free_end)| {
                let start = free_start.checked_add(mask)? & !mask;
                let end = start.checked_add(size)?;
                (end <= free_end).then_some((free_start, free_end, start, end))
            })?;

        self.free.remove(&free_start);
        if free_start < start {
            self.free.insert(free_start, start);
        }
        if end < free_end {
            self.free.insert(end, free_end);
        }
        self.used.insert(start, end);
        Some(start..end)
    }

    /// Resizes an allocation at its original address and returns its new byte
    /// count. Shrinking releases the tail. Growth requires contiguous free
    /// space immediately after the allocation.
    ///
    /// A zero size, invalid start or insufficient space leaves the arena intact.
    pub fn resize_in_place(&mut self, start: u64, size: u64) -> Option<u64> {
        if size == 0 {
            return None;
        }
        let old_end = *self.used.get(&start)?;
        let new_end = start.checked_add(size)?;
        if new_end == old_end {
            return Some(size);
        }
        if new_end < old_end {
            self.insert_free(new_end, old_end);
        } else {
            let free_end = *self.free.get(&old_end)?;
            if new_end > free_end {
                return None;
            }
            self.free.remove(&old_end);
            if new_end < free_end {
                self.free.insert(new_end, free_end);
            }
        }
        self.used.insert(start, new_end);
        Some(size)
    }

    /// Releases the allocation at `start` and merges adjacent free spans.
    /// Returns false if `start` identifies no current allocation.
    pub fn release(&mut self, mut start: u64) -> bool {
        let Some(end) = self.used.remove(&start) else {
            return false;
        };

        if let Some((&left_start, &left_end)) = self.free.range(..start).next_back() {
            if left_end == start {
                self.free.remove(&left_start);
                start = left_start;
            }
        }
        self.insert_free(start, end);
        true
    }

    // The caller has already handled any free predecessor.
    fn insert_free(&mut self, start: u64, end: u64) {
        let end = self.free.remove(&end).unwrap_or(end);
        self.free.insert(start, end);
    }

    pub(super) fn save(&self, data: &mut Snap) {
        (self.bounds.start, self.bounds.end, self.used.len() as u64).snap(data);
        for (&start, &end) in &self.used {
            (start, end).snap(data);
        }
    }

    pub(super) fn restore(data: &mut Snap, byte_len: usize) -> Result<Self, String> {
        let (mut base, mut limit) = (0, 0);
        guest_mem::snap!(data; base, limit);
        if base >= limit {
            return Err("invalid heap bounds in OS snapshot".into());
        }

        // Free spans are the gaps between live allocations.
        let mut heap = Self {
            bounds: base..limit,
            free: BTreeMap::new(),
            used: BTreeMap::new(),
        };
        let count = read_count(data, byte_len / 16)?;
        let mut cursor = base;
        for _ in 0..count {
            let (mut start, mut end) = (0, 0);
            guest_mem::snap!(data; start, end);
            if start < cursor || start >= end || end > limit {
                return Err("invalid heap allocation in OS snapshot".into());
            }
            if cursor < start {
                heap.free.insert(cursor, start);
            }
            heap.used.insert(start, end);
            cursor = end;
        }
        if cursor < limit {
            heap.free.insert(cursor, limit);
        }
        Ok(heap)
    }
}

/// A caller-owned heap in one guest RAM window, with allocation metadata
/// stored in the existing host arena.
pub struct GuestHeap<'a> {
    arena: &'a mut HeapArena,
    mem: &'a mut Mem,
}

impl GuestHeap<'_> {
    /// Allocates the lowest address that fits a nonzero size and power-of-two
    /// alignment measured in bytes. Existing bytes are preserved.
    pub fn allocate(&mut self, size: u32, align: u32) -> Option<u32> {
        self.arena
            .allocate(u64::from(size), u64::from(align))
            .map(|range| range.start as u32)
    }

    /// Allocates and zeroes exactly the requested range using tracked writes.
    pub fn allocate_zeroed(&mut self, size: u32, align: u32) -> Option<u32> {
        let len = usize::try_from(size).ok()?;
        let start = self.allocate(size, align)?;
        if !self.mem.fill_ram(start, 0, len) {
            self.release(start);
            return None;
        }
        Some(start)
    }

    /// Resizes a block at the exact pointer returned by allocation. Returns its
    /// new byte count on success. All guest bytes remain intact.
    pub fn resize_in_place(&mut self, start: u32, size: u32) -> Option<u32> {
        self.arena
            .resize_in_place(u64::from(start), u64::from(size))
            .map(|size| size as u32)
    }

    /// Returns a block identified by the exact guest pointer from allocation.
    /// Bytes remain intact, and interior pointers and alternate mirrors fail.
    pub fn release(&mut self, start: u32) -> bool {
        self.arena.release(u64::from(start))
    }
}

#[cfg(test)]
mod tests {
    use super::HeapArena;
    use guest_mem::{Mem, NullMmio};

    #[test]
    fn guest_heap_binding_requires_an_entire_ram_window() {
        let mut mem = Mem::new(Box::new(NullMmio));
        for (base, size) in [
            (0xcc00_0000, 16),
            (0x8fff_fffc, 8),
            (0x817f_fffc, 8),
            (0x93ff_fffc, 8),
            (0x1_8000_0000, 100),
            (0x8000_0000, u64::MAX - 0x8000_0000),
        ] {
            let mut arena = HeapArena::new(base, size).unwrap();
            assert!(
                arena.bind_guest_ram(&mut mem).is_none(),
                "{base:#x}+{size:#x}"
            );
            assert_eq!(arena.allocate(1, 1), Some(base..base + 1));
        }
        let mut arena = HeapArena::new(0x817f_fffc, 4).unwrap();
        let mut heap = arena.bind_guest_ram(&mut mem).unwrap();
        assert_eq!(heap.allocate(4, 4), Some(0x817f_fffc));
        assert_eq!(heap.allocate(1, 1), None);
    }

    #[test]
    fn guest_heap_keeps_address_identity_and_tracks_exact_zeroing() {
        const BASE: u32 = 0x9000_2001;
        const MIRROR: u32 = 0xd000_2001;
        let mut mem = Mem::new(Box::new(NullMmio));
        mem.ram_mut(MIRROR - 1, 18).unwrap().fill(0x5a);
        let (page, _) = mem.mark_code(BASE + 7, 8).unwrap();
        let generation = mem.code_gen(page);
        let mut arena = HeapArena::new(u64::from(BASE), 16).unwrap();
        {
            let mut heap = arena.bind_guest_ram(&mut mem).unwrap();
            assert_eq!(heap.allocate(0, 4), None);
            assert_eq!(heap.allocate(1, 0), None);
            assert_eq!(heap.allocate(1, 3), None);
            assert_eq!(heap.allocate_zeroed(17, 1), None);
            assert_eq!(heap.allocate(8, 8), Some(BASE + 7));
            assert!(!heap.release(BASE + 8));
            assert!(!heap.release(MIRROR + 7));
        }
        assert_eq!(mem.code_gen(page), generation);
        assert_eq!(mem.ram(MIRROR - 1, 18), Some(&[0x5a; 18][..]));
        {
            let mut heap = arena.bind_guest_ram(&mut mem).unwrap();
            assert!(heap.release(BASE + 7));
            assert!(!heap.release(BASE + 7));
            assert_eq!(heap.allocate_zeroed(8, 8), Some(BASE + 7));
            assert_eq!(heap.allocate(7, 1), Some(BASE));
            assert_eq!(heap.allocate(1, 1), Some(BASE + 15));
            assert_eq!(heap.allocate(1, 1), None);
        }
        assert_eq!(mem.code_gen(page), generation + 1);
        assert_eq!(mem.ram(MIRROR - 1, 8), Some(&[0x5a; 8][..]));
        assert_eq!(mem.ram(MIRROR + 7, 8), Some(&[0; 8][..]));
        assert_eq!(mem.ram(MIRROR + 15, 2), Some(&[0x5a; 2][..]));
    }

    #[test]
    fn guest_heap_resize_preserves_bytes_and_failed_growth_keeps_the_span() {
        const BASE: u32 = 0x9000_3000;
        let mut mem = Mem::new(Box::new(NullMmio));
        let original: [u8; 24] = std::array::from_fn(|i| i as u8 + 1);
        mem.ram_mut(BASE, original.len())
            .unwrap()
            .copy_from_slice(&original);
        let (page, _) = mem.mark_code(BASE, original.len()).unwrap();
        let generation = mem.code_gen(page);
        let mut arena = HeapArena::new(u64::from(BASE), 24).unwrap();
        {
            let mut heap = arena.bind_guest_ram(&mut mem).unwrap();
            assert_eq!(heap.allocate(8, 4), Some(BASE));
            assert_eq!(heap.allocate(4, 4), Some(BASE + 8));
            assert_eq!(heap.resize_in_place(BASE, 9), None);
            assert_eq!(heap.resize_in_place(BASE + 1, 2), None);
            assert_eq!(heap.resize_in_place(0xd000_3000, 2), None);
            assert_eq!(heap.resize_in_place(BASE, 0), None);
        }
        assert_eq!(arena.used.get(&u64::from(BASE)), Some(&u64::from(BASE + 8)));
        assert_eq!(
            arena.free.get(&u64::from(BASE + 12)),
            Some(&u64::from(BASE + 24))
        );
        assert_eq!(mem.ram(BASE, original.len()), Some(original.as_slice()));
        assert_eq!(mem.code_gen(page), generation);
        {
            let mut heap = arena.bind_guest_ram(&mut mem).unwrap();
            assert!(heap.release(BASE + 8));
            assert_eq!(heap.resize_in_place(BASE, 13), Some(13));
            assert_eq!(heap.resize_in_place(BASE, 5), Some(5));
            assert_eq!(heap.allocate(19, 1), Some(BASE + 5));
        }
        assert_eq!(mem.ram(BASE, original.len()), Some(original.as_slice()));
        assert_eq!(mem.code_gen(page), generation);
    }

    #[test]
    fn resize_in_place_coalesces_the_shrunk_tail_and_can_grow_into_it_exactly() {
        let mut heap = HeapArena::new(16, 48).unwrap();
        assert_eq!(heap.allocate(16, 1), Some(16..32));
        assert_eq!(heap.allocate(8, 1), Some(32..40));
        assert_eq!(heap.resize_in_place(16, 17), None);
        assert_eq!(heap.resize_in_place(16, 12), Some(12));
        assert_eq!(heap.resize_in_place(16, 14), Some(14));
        assert_eq!(heap.resize_in_place(16, 14), Some(14));
        assert!(heap.release(32));
        assert_eq!(heap.resize_in_place(16, 8), Some(8));
        assert_eq!(heap.allocate(40, 1), Some(24..64));
        assert!(heap.release(24));
        assert_eq!(heap.resize_in_place(16, 48), Some(48));
        assert_eq!(heap.allocate(1, 1), None);
        assert!(heap.release(16));
        assert_eq!(heap.allocate(48, 1), Some(16..64));

        let mut high = HeapArena::new(u64::MAX - 16, 16).unwrap();
        let ptr = high.allocate(4, 1).unwrap().start;
        assert_eq!(high.resize_in_place(ptr, u64::MAX), None);
        assert_eq!(high.resize_in_place(ptr, 16), Some(16));
    }

    #[test]
    fn allocates_lowest_aligned_range_and_reuses_padding() {
        let mut heap = HeapArena::new(3, 29).unwrap();

        assert_eq!(heap.allocate(4, 8), Some(8..12));
        assert_eq!(heap.allocate(5, 1), Some(3..8));
        assert_eq!(heap.allocate(4, 4), Some(12..16));
        assert_eq!(heap.allocate(16, 1), Some(16..32));
        assert_eq!(heap.allocate(1, 1), None);
    }

    #[test]
    fn releasing_a_span_between_two_free_spans_coalesces_all_three() {
        let mut heap = HeapArena::new(16, 32).unwrap();
        let first = heap.allocate(8, 1).unwrap();
        let middle = heap.allocate(8, 1).unwrap();
        let last = heap.allocate(8, 1).unwrap();

        assert!(heap.release(first.start));
        assert!(heap.release(last.start));
        assert_eq!(heap.allocate(32, 1), None);
        assert!(heap.release(middle.start));
        assert_eq!(heap.allocate(32, 1), Some(16..48));
    }

    #[test]
    fn rejects_release_of_unknown_interior_or_already_released_addresses() {
        let mut heap = HeapArena::new(16, 16).unwrap();
        let used = heap.allocate(16, 1).unwrap();

        assert!(!heap.release(15));
        assert!(!heap.release(17));
        assert!(!heap.release(32));
        assert_eq!(heap.allocate(1, 1), None);
        assert!(heap.release(used.start));
        assert!(!heap.release(used.start));
        assert_eq!(heap.allocate(16, 1), Some(16..32));
        assert_eq!(heap.allocate(1, 1), None);
    }

    #[test]
    fn rejects_invalid_sizes_alignments_and_overflow_without_losing_space() {
        assert!(HeapArena::new(16, 0).is_none());
        assert!(HeapArena::new(u64::MAX - 7, 8).is_none());
        let mut heap = HeapArena::new(u64::MAX - 7, 7).unwrap();

        assert_eq!(heap.allocate(0, 1), None);
        assert_eq!(heap.allocate(1, 0), None);
        assert_eq!(heap.allocate(1, 3), None);
        assert_eq!(heap.allocate(1, 16), None);
        assert_eq!(heap.allocate(u64::MAX, 1), None);
        assert_eq!(heap.allocate(7, 8), Some(u64::MAX - 7..u64::MAX));
    }
}
