//! `dHeapAllocator_c`: 4 functions.
//!
//! The course's `mHeapAllocator_c` (see the "Heaps" section of
//! `src/resource/registry.rs`): an allocator that owns a frame heap. It adds
//! only its own vtable and a fixed choice of allocation option.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::MAllocator;
use crate::game::player::*;

/// `mHeapAllocator_c::__ct`.
const HEAP_ALLOCATOR_CONSTRUCT: usize = 0x8016_A740;
/// `mHeapAllocator_c::__dt`.
const HEAP_ALLOCATOR_DESTRUCT: usize = 0x8016_A780;
/// `mHeapAllocator_c::createFrmHeap`.
const HEAP_ALLOCATOR_CREATE_FRM_HEAP: usize = 0x8016_A7F0;
/// `mHeapAllocator_c::adjustFrmHeap`.
const HEAP_ALLOCATOR_ADJUST_FRM_HEAP: usize = 0x8016_A8E0;
/// `operator delete`.
const OPERATOR_DELETE: usize = 0x802B_9280;
/// Vtable of `dHeapAllocator_c`.
const VTABLE: u32 = 0x8030_EFF8;

/// `dHeapAllocator_c` constructor.
///
/// # Original
/// - `0x80069020`, 60 bytes.
///
/// # Arguments
/// - `this`: `0x1C` writable bytes.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the `mHeapAllocator_c` constructor, then sets the derived vtable.
///
/// # Safety
/// `this` must stay alive while anything allocates from it.
///
/// # Confidence
/// high - one call and one store.
pub unsafe fn d_heap_allocator_construct(this: usize) -> usize {
    platform::call1(HEAP_ALLOCATOR_CONSTRUCT, this as u32);
    MAllocator::at(this).set_vtable(VTABLE);
    this
}

/// `dHeapAllocator_c` deleting destructor.
///
/// # Original
/// - `0x80069060`, 88 bytes.
///
/// # Arguments
/// - `this`: the allocator, or 0.
/// - `deleting`: `> 0` also frees the object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// The `mHeapAllocator_c` destructor and maybe a free.
///
/// # Safety
/// A non-null `this` must be a constructed allocator.
///
/// # Confidence
/// high - both guards and both calls from the listing.
pub unsafe fn d_heap_allocator_destroy(this: usize, deleting: i32) -> usize {
    if this != 0 {
        platform::call2(HEAP_ALLOCATOR_DESTRUCT, this as u32, 0);
        if deleting > 0 {
            platform::call1(OPERATOR_DELETE, this as u32);
        }
    }
    this
}

/// `dHeapAllocator_c::createFrmHeap`: the base `createFrmHeap` with
/// allocation option 1, or 0 when the whole free space is asked for.
///
/// # Original
/// - `0x800690C0`, 24 bytes: computes `r8` and tail-calls `0x8016A7F0`.
///
/// # Arguments
/// - `this`: the allocator.
/// - `size`, `parent`, `name`, `align`: see `m_heap_allocator_create_frm_heap`.
///
/// # Side effects
/// Those of `mHeapAllocator_c::createFrmHeap`.
///
/// # Safety
/// The five arguments must be valid for it.
///
/// # Confidence
/// high - five instructions, all read.
pub unsafe fn d_heap_allocator_create_frm_heap(this: u32, size: u32, parent: u32, name: u32, align: u32) {
    let opt = (size != u32::MAX) as u32;
    platform::call6(
        HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        this,
        size,
        parent,
        name,
        align,
        opt,
    );
}

/// `dHeapAllocator_c::adjustFrmHeap`: a thunk to the base method.
///
/// # Original
/// - `0x800690E0`, 4 bytes: `b 0x8016A8E0`.
///
/// # Arguments
/// - `this`: the allocator.
///
/// # Returns
/// What `mHeapAllocator_c::adjustFrmHeap` returns.
///
/// # Side effects
/// Those of `mHeapAllocator_c::adjustFrmHeap`.
///
/// # Safety
/// `this` must be a live allocator.
///
/// # Confidence
/// high - a single branch.
pub unsafe fn d_heap_allocator_adjust_frm_heap(this: u32) -> u32 {
    platform::call1(HEAP_ALLOCATOR_ADJUST_FRM_HEAP, this)
}
