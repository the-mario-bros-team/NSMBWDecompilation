//! E1 immediate GX register state and ordered FIFO writes.

use super::{
    gx_e1,
    gx_matrix::forward_branch,
    gx_projection::{overlaps, read_word, state_address, state_slot},
    AccountedLeaf,
};
use guest_cpu::Cpu;
use guest_mem::Mem;

const LEFT: u32 = 0x148;
const RIGHT: u32 = 0x14c;
const BIAS: u32 = 342;
const COORD_MASK: u32 = 0x7ff;
const FIFO: u32 = 0xcc00_8000;
const BLR: u32 = 0x4e80_0020;
const PIXEL_FORMAT_TABLE: u32 = 0x8034_1478;
const TEV_CHANNEL_TABLE: u32 = 0x8034_1450;
const TEXTURE_FLUSH: u32 = 0x801c_8220;
const TEXTURE_FLUSH_RETURN: u32 = TEXTURE_FLUSH + 0x20;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegisterState {
    GetScissor,
    SetScissor,
    SetScissorBoxOffset,
    SetClipMode,
    SetMatrixIndex,
    SetFieldMask,
    SetPixelFormat,
    SetFieldMode,
    InvalidateTexAll,
    FlushTextureState,
    SetAlphaCompare,
    SetZTexture,
    EnableTexOffsets,
    Pixel(PixelState),
    Tev(TevState),
    TevColor(TevColor),
    TevSelection(TevSelection),
    SetTevSwapTable,
    SetTevOrder,
    SetIndirectScale,
    SetIndirectOrder,
    SetTevIndirect,
    SetFogRange,
    GeneralMode(GeneralMode),
    ChannelColor(ChannelColor),
    ChannelControl,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChannelColor {
    Ambient,
    Material,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GeneralMode {
    NumTexGens,
    CullMode,
    NumChans,
    NumIndStages,
    NumTevStages,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TevState {
    ColorInputs,
    AlphaInputs,
    ColorOp,
    AlphaOp,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TevColor {
    Rgba8,
    Signed10,
    Konst,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TevSelection {
    KonstColor,
    KonstAlpha,
    SwapMode,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PixelState {
    BlendMode,
    ColorUpdate,
    AlphaUpdate,
    ZMode,
    ZCompareLocation,
    Dither,
    DestinationAlpha,
    LineWidth,
    PointSize,
}

impl PixelState {
    // E1 cached BP word offset, affected bits, and their replacement.
    fn patch(self, first: u32, second: u32, third: u32, fourth: u32) -> (u32, u32, u32) {
        let enabled = first & 1;
        match self {
            Self::BlendMode => {
                let logic_enabled = u32::from(first == 2) << 1;
                let subtract = u32::from(first == 3) << 11;
                let src_factor = (second & 7) << 8;
                let dst_factor = (third & 7) << 5;
                let logic_op = (fourth & 15) << 12;
                (
                    0x220,
                    0xffe3,
                    enabled | logic_enabled | subtract | src_factor | dst_factor | logic_op,
                )
            }
            Self::ColorUpdate => (0x220, 1 << 3, enabled << 3),
            Self::AlphaUpdate => (0x220, 1 << 4, enabled << 4),
            Self::ZMode => (0x228, 0x1f, enabled | (second & 7) << 1 | (third & 1) << 4),
            Self::ZCompareLocation => (0x22c, 1 << 6, enabled << 6),
            Self::Dither => (0x220, 1 << 2, enabled << 2),
            Self::DestinationAlpha => (0x224, 0x1ff, enabled << 8 | second & 0xff),
            Self::LineWidth => (0x7c, 0x0007_00ff, (second & 7) << 16 | first & 0xff),
            Self::PointSize => (0x7c, 0x0038_ff00, (second & 7) << 19 | (first & 0xff) << 8),
        }
    }
}

impl RegisterState {
    pub(super) fn return_offset(self) -> u32 {
        match self {
            Self::GetScissor => 0x44,
            Self::SetScissor => 0x64,
            Self::SetScissorBoxOffset => 0x38,
            Self::SetClipMode => 0x24,
            Self::SetMatrixIndex => 0x84,
            Self::SetFieldMask => 0x30,
            Self::SetPixelFormat => 0xa4,
            Self::SetFieldMode => 0x6c,
            Self::InvalidateTexAll => 0x44,
            Self::FlushTextureState => 0x20,
            Self::SetAlphaCompare => 0x34,
            Self::SetZTexture => 0x80,
            Self::EnableTexOffsets => 0x38,
            Self::Tev(TevState::ColorInputs | TevState::AlphaInputs) => 0x3c,
            Self::Tev(TevState::ColorOp | TevState::AlphaOp) => 0x54,
            Self::TevColor(TevColor::Rgba8) => 0x5c,
            Self::TevColor(TevColor::Signed10) => 0x60,
            Self::TevColor(TevColor::Konst) => 0x58,
            Self::TevSelection(TevSelection::KonstColor | TevSelection::KonstAlpha) => 0x4c,
            Self::TevSelection(TevSelection::SwapMode) => 0x38,
            Self::SetTevSwapTable => 0x78,
            Self::SetTevOrder => 0x158,
            Self::SetIndirectScale => 0xfc,
            Self::SetIndirectOrder => 0xc4,
            Self::SetTevIndirect => 0x64,
            Self::SetFogRange => 0x10c,
            Self::GeneralMode(GeneralMode::CullMode) => 0x24,
            Self::GeneralMode(GeneralMode::NumIndStages) => 0x1c,
            Self::GeneralMode(_) => 0x20,
            Self::ChannelColor(_) => 0xd4,
            Self::ChannelControl => 0xa0,
            Self::Pixel(PixelState::BlendMode) => 0x4c,
            Self::Pixel(PixelState::ColorUpdate | PixelState::AlphaUpdate | PixelState::Dither) => {
                0x28
            }
            Self::Pixel(PixelState::ZCompareLocation | PixelState::DestinationAlpha) => 0x2c,
            Self::Pixel(PixelState::ZMode | PixelState::LineWidth | PixelState::PointSize) => 0x30,
        }
    }

    pub(super) fn texture_flush_range(self) -> Option<(u32, u32)> {
        matches!(self, Self::SetFieldMode | Self::InvalidateTexAll)
            .then_some((TEXTURE_FLUSH, TEXTURE_FLUSH_RETURN))
    }

    pub(super) fn readback(mem: &mut Mem, r2: u32, outputs: [u32; 4]) -> Option<()> {
        let state = state_address(mem, r2)?;
        let left = state.checked_add(LEFT)?;
        let src = mem.ram(left, 8)?;
        for address in outputs {
            if address & 3 != 0 || overlaps(src, mem.ram(address, 4)?) {
                return None;
            }
        }
        let [left, right] = [
            read_word(mem, left)?,
            read_word(mem, state.checked_add(RIGHT)?)?,
        ];
        let [x0, y0] = unpack(left);
        let [x1, y1] = unpack(right);
        for (address, word) in outputs.into_iter().zip([
            x0.wrapping_sub(BIAS),
            y0.wrapping_sub(BIAS),
            x1.wrapping_sub(x0).wrapping_add(1),
            y1.wrapping_sub(y0).wrapping_add(1),
        ]) {
            mem.ram_mut(address, 4)?
                .copy_from_slice(&word.to_be_bytes());
        }
        Some(())
    }

    pub(super) fn run(self, pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
        let nested_cycles = if self.texture_flush_range().is_some() {
            18
        } else {
            0
        };
        let cycles = u64::from(self.return_offset() / 4 + 1) + nested_cycles;
        if end.saturating_sub(cpu.cycles) <= cycles {
            return AccountedLeaf::Poll;
        }
        let Some(returned) = self.verify_and_publish(pc, cpu, mem) else {
            return AccountedLeaf::Unsupported;
        };
        let retired = returned.cycles - cpu.cycles;
        *cpu = returned;
        AccountedLeaf::Retired(retired)
    }

    fn verify_and_publish(self, pc: u32, cpu: &Cpu, mem: &mut Mem) -> Option<Cpu> {
        // The shorter channel layout returns at +d0. SMNE01 still has
        // its color store there, followed by the final BLR at +d4.
        let offset = if matches!(self, Self::ChannelColor(_))
            && read_word(mem, pc.checked_add(0xd0)?)? == BLR
        {
            0xd0
        } else {
            self.return_offset()
        };
        let terminal = pc.checked_add(offset)?;
        let code = mem.ram(pc, offset as usize + 4)?;
        if read_word(mem, terminal)? != BLR {
            return None;
        }
        // Only the exact E1 bodies get the extra instructions and store
        // sequences below. The independent value and address checks still apply.
        let e1 = match self {
            Self::ChannelColor(ChannelColor::Ambient) => gx_e1::matches(code, gx_e1::AMBIENT),
            Self::ChannelColor(ChannelColor::Material) => gx_e1::matches(code, gx_e1::MATERIAL),
            Self::Pixel(PixelState::ColorUpdate) => gx_e1::matches(code, gx_e1::COLOR),
            Self::Pixel(PixelState::AlphaUpdate) => gx_e1::matches(code, gx_e1::ALPHA),
            Self::Pixel(PixelState::ZMode) => gx_e1::matches(code, gx_e1::Z_MODE),
            Self::Pixel(PixelState::Dither) => gx_e1::matches(code, gx_e1::DITHER),
            Self::Pixel(PixelState::DestinationAlpha) => gx_e1::matches(code, gx_e1::DST_ALPHA),
            Self::SetTevSwapTable => gx_e1::matches(code, gx_e1::SWAP),
            Self::SetTevOrder => gx_e1::matches(code, gx_e1::ORDER),
            Self::SetTevIndirect => gx_e1::matches(code, gx_e1::INDIRECT),
            _ => false,
        };
        let slot = state_slot(cpu.gpr[2])?;
        let slot_bytes = mem.ram(slot, 4)?;
        let state = state_address(mem, cpu.gpr[2])?;
        let ack = state.checked_add(2)?;
        let marker = mem.ram(ack, 2)?;
        if overlaps(code, marker) || overlaps(slot_bytes, marker) {
            return None;
        }
        let [x, y, w, h] = [cpu.gpr[3], cpu.gpr[4], cpu.gpr[5], cpu.gpr[6]];
        let command = (FIFO, 1, 0x61);
        let acknowledge = (ack, 2, 0);
        let mut loads = [(slot, state); 6];
        let set_stores;
        let bp_stores;
        let clip_stores;
        let matrix_index_stores;
        let cached_bp_stores;
        let mut format_stores;
        let flush_stores;
        let field_stores;
        let invalidate_stores;
        let z_texture_stores;
        let tev_stores;
        let deferred_stores;
        let channel_stores;
        let mut tev_color_stores;
        let swap_table_stores;
        let mut tev_order_stores;
        let indirect_order_stores;
        let mut indirect_args: Option<(u32, [u8; 8])> = None;
        let mut fog_coefficients: Option<(u32, [u8; 20])> = None;
        let mut fog_stores;
        let stores = match self {
            Self::SetScissor => {
                let left_addr = state.checked_add(LEFT)?;
                let right_addr = state.checked_add(RIGHT)?;
                let rectangle = mem.ram(left_addr, 8)?;
                if overlaps(code, rectangle) || overlaps(slot_bytes, rectangle) {
                    return None;
                }
                let old_left = read_word(mem, left_addr)?;
                let old_right = read_word(mem, right_addr)?;
                loads[1] = (left_addr, old_left);
                loads[2] = (right_addr, old_right);
                let x = x.wrapping_add(BIAS);
                let y = y.wrapping_add(BIAS);
                let left = pack(old_left, x, y);
                let right = pack(
                    old_right,
                    x.wrapping_add(w).wrapping_sub(1),
                    y.wrapping_add(h).wrapping_sub(1),
                );
                set_stores = [
                    (left_addr, 4, left),
                    (right_addr, 4, right),
                    command,
                    (FIFO, 4, left),
                    command,
                    (FIFO, 4, right),
                    acknowledge,
                ];
                &set_stores[..]
            }
            Self::SetScissorBoxOffset => {
                let x = x.wrapping_add(BIAS);
                let y = y.wrapping_add(BIAS);
                let offset = 0x5900_0000 | (y << 9 & 0x000f_fc00) | (x >> 1 & 0x3ff);
                bp_stores = [command, (FIFO, 4, offset), acknowledge];
                &bp_stores[..]
            }
            Self::SetFieldMask => {
                let mask = 0x4400_0000 | (x & 1) << 1 | y & 1;
                bp_stores = [command, (FIFO, 4, mask), acknowledge];
                &bp_stores[..]
            }
            Self::SetAlphaCompare => {
                let [compare0, reference0, op, compare1, reference1] = [x, y, w, h, cpu.gpr[7]];
                let word = 0xf300_0000
                    | (op & 3) << 22
                    | (compare1 & 7) << 19
                    | (compare0 & 7) << 16
                    | (reference1 & 0xff) << 8
                    | reference0 & 0xff;
                bp_stores = [command, (FIFO, 4, word), acknowledge];
                &bp_stores[..]
            }
            Self::SetZTexture => {
                let selector = match y {
                    0x11 => 0,
                    0x13 => 1,
                    _ => 2,
                };
                let bias = 0xf400_0000 | w & 0x00ff_ffff;
                let mode = 0xf500_0000 | (x & 3) << 2 | selector;
                z_texture_stores = [
                    command,
                    (FIFO, 4, bias),
                    command,
                    (FIFO, 4, mode),
                    acknowledge,
                ];
                &z_texture_stores[..]
            }
            Self::FlushTextureState | Self::SetFieldMode | Self::InvalidateTexAll => {
                let texture = state.checked_add(0x174)?;
                let cached = read_word(mem, texture)?;
                loads[1] = (texture, cached);
                flush_stores = [command, (FIFO, 4, cached), acknowledge];
                let [flush_cmd, flush_word, flush_ack] = flush_stores;
                match self {
                    Self::SetFieldMode => {
                        let address = state.checked_add(0x7c)?;
                        let lp = mem.ram(address, 4)?;
                        if overlaps(code, lp)
                            || overlaps(slot_bytes, lp)
                            || overlaps(mem.ram(texture, 4)?, lp)
                            || overlaps(marker, lp)
                        {
                            return None;
                        }
                        let old = read_word(mem, address)?;
                        loads[2] = (address, old);
                        let mode = (old & !(1 << 22)) | (y & 1) << 22;
                        field_stores = [
                            (address, 4, mode),
                            command,
                            (FIFO, 4, mode),
                            flush_cmd,
                            flush_word,
                            flush_ack,
                            command,
                            (FIFO, 4, 0x6800_0000 | x),
                            flush_cmd,
                            flush_word,
                            flush_ack,
                        ];
                        &field_stores[..]
                    }
                    Self::InvalidateTexAll => {
                        invalidate_stores = [
                            flush_cmd,
                            flush_word,
                            flush_ack,
                            command,
                            (FIFO, 4, 0x6600_1000),
                            command,
                            (FIFO, 4, 0x6600_1100),
                            flush_cmd,
                            flush_word,
                            flush_ack,
                        ];
                        &invalidate_stores[..]
                    }
                    _ => &flush_stores[..],
                }
            }
            Self::SetClipMode => {
                clip_stores = [
                    (FIFO, 1, 0x10),
                    (FIFO, 4, 0x1005),
                    (FIFO, 4, x),
                    (ack, 2, 1),
                ];
                &clip_stores[..]
            }
            Self::SetMatrixIndex => {
                let (cp, xf, offset) = if (x as i32) < 5 {
                    (0x30, 0x1018, 0x80)
                } else {
                    (0x40, 0x1019, 0x84)
                };
                let source = state.checked_add(offset)?;
                let value = read_word(mem, source)?;
                loads[1] = (source, value);
                matrix_index_stores = [
                    (FIFO, 1, 0x08),
                    (FIFO, 1, cp),
                    (FIFO, 4, value),
                    (FIFO, 1, 0x10),
                    (FIFO, 4, xf),
                    (FIFO, 4, value),
                    (ack, 2, 1),
                ];
                &matrix_index_stores[..]
            }
            Self::SetIndirectScale if x >= 4 => std::slice::from_ref(&acknowledge),
            Self::Pixel(_)
            | Self::EnableTexOffsets
            | Self::TevSelection(_)
            | Self::SetIndirectScale => {
                let (offset, mask, value) = match self {
                    Self::Pixel(setting) => setting.patch(x, y, w, h),
                    Self::EnableTexOffsets if x < 8 => {
                        (0x108 + 4 * x, 0x000c_0000, (y & 1) << 18 | (w & 1) << 19)
                    }
                    Self::TevSelection(TevSelection::SwapMode) if x < 16 => {
                        (0x1c0 + 4 * x, 0xf, (w & 3) << 2 | y & 3)
                    }
                    Self::TevSelection(setting) if x < 16 => {
                        let base = if setting == TevSelection::KonstAlpha {
                            9
                        } else {
                            4
                        };
                        let shift = base + 10 * (x & 1);
                        (0x200 + 4 * (x / 2), 31 << shift, (y & 31) << shift)
                    }
                    Self::SetIndirectScale => {
                        let pair = x / 2;
                        let shift = (x & 1) * 8;
                        let mask = 0xff00_0000 | if shift == 0 { 0 } else { 0xff00 };
                        let scales = (w & 15) << 4 | y & 15;
                        (
                            0x178 + 4 * pair,
                            mask,
                            (0x25 + pair) << 24 | scales << shift,
                        )
                    }
                    _ => return None,
                };
                let address = state.checked_add(offset)?;
                let cached = mem.ram(address, 4)?;
                if overlaps(code, cached) || overlaps(slot_bytes, cached) {
                    return None;
                }
                let current = read_word(mem, address)?;
                loads[1] = (address, current);
                let word = (current & !mask) | value;
                let cache_write = (address, 4, word);
                let fifo_write = (FIFO, 4, word);
                cached_bp_stores = if self == Self::Pixel(PixelState::BlendMode)
                    || (e1 && matches!(self, Self::Pixel(_)))
                {
                    [command, fifo_write, cache_write, acknowledge]
                } else {
                    [cache_write, command, fifo_write, acknowledge]
                };
                &cached_bp_stores[..]
            }
            Self::SetTevSwapTable => {
                if x >= 4 {
                    return None;
                }
                let first = state.checked_add(0x200 + 8 * x)?;
                let second = first.checked_add(4)?;
                let words = mem.ram(first, 8)?;
                if overlaps(code, words) || overlaps(slot_bytes, words) || overlaps(marker, words) {
                    return None;
                }
                let first_word = read_word(mem, first)?;
                let second_word = read_word(mem, second)?;
                loads[1] = (first, first_word);
                loads[2] = (second, second_word);
                let first_value = (first_word & !15) | (w & 3) << 2 | y & 3;
                let second_value = (second_word & !15) | (cpu.gpr[7] & 3) << 2 | h & 3;
                swap_table_stores = [
                    (first, 4, first_value),
                    command,
                    (FIFO, 4, first_value),
                    (second, 4, second_value),
                    command,
                    (FIFO, 4, second_value),
                    acknowledge,
                ];
                &swap_table_stores[..]
            }
            Self::SetTevOrder => {
                let (stages, channels) = if e1 { (16, 9) } else { (4, 4) };
                if x >= stages || (h >= channels && h != 0xff) {
                    return None;
                }
                let map_addr = state.checked_add(0x5a4 + x * 4)?;
                let enable_addr = state.checked_add(0x5e8)?;
                let pair_addr = state.checked_add(0x150 + (x / 2) * 4)?;
                let dirty_addr = state.checked_add(0x5fc)?;
                let (channel, table_word) = if h == 0xff {
                    (7, None)
                } else {
                    let address = TEV_CHANNEL_TABLE + h * 4;
                    let table_word = mem.ram(address, 4)?;
                    let value = read_word(mem, address)?;
                    loads[3] = (address, value);
                    (value & 7, Some(table_word))
                };
                for address in [map_addr, enable_addr, pair_addr, dirty_addr] {
                    let target = mem.ram(address, 4)?;
                    if overlaps(code, target)
                        || overlaps(slot_bytes, target)
                        || overlaps(marker, target)
                        || table_word.is_some_and(|bytes| overlaps(bytes, target))
                    {
                        return None;
                    }
                }
                let enable = read_word(mem, enable_addr)?;
                let pair = read_word(mem, pair_addr)?;
                let dirty = read_word(mem, dirty_addr)?;
                loads[1] = (enable_addr, enable);
                loads[2] = (pair_addr, pair);
                loads[4] = (dirty_addr, dirty);
                let (enable, coordinate) = if (y as i32) < 8 {
                    (enable | (1 << x), y & 7)
                } else {
                    (enable & !(1 << x), 0)
                };
                let map_without_flag = w & !0x100;
                let map = if map_without_flag < 8 {
                    map_without_flag
                } else {
                    0
                };
                let texture_enabled = u32::from(w != 0xff && w & 0x100 == 0);
                let entry = map | coordinate << 3 | texture_enabled << 6 | channel << 7;
                let shift = (x & 1) * 12;
                let word = (pair & !(0x3ff << shift)) | entry << shift;
                // SMNE01 commits map/coord, then channel, then enable.
                let mapped = (pair & !(0x3f << shift)) | (word & (0x3f << shift));
                let colored = (mapped & !(7 << (shift + 7))) | (word & (7 << (shift + 7)));
                tev_order_stores = [
                    (map_addr, 4, w),
                    (enable_addr, 4, enable),
                    (pair_addr, 4, mapped),
                    (pair_addr, 4, colored),
                    (pair_addr, 4, word),
                    command,
                    (FIFO, 4, word),
                    acknowledge,
                    (dirty_addr, 4, dirty | 1),
                ];
                if e1 {
                    &tev_order_stores[..]
                } else {
                    // The compact body writes the merged cache word once.
                    tev_order_stores.copy_within(..2, 2);
                    &tev_order_stores[2..]
                }
            }
            Self::SetIndirectOrder => {
                let address = state.checked_add(0x170)?;
                let dirty_addr = state.checked_add(0x5fc)?;
                for target in [address, dirty_addr] {
                    let bytes = mem.ram(target, 4)?;
                    if overlaps(code, bytes)
                        || overlaps(slot_bytes, bytes)
                        || overlaps(marker, bytes)
                    {
                        return None;
                    }
                }
                let current = read_word(mem, address)?;
                let dirty = read_word(mem, dirty_addr)?;
                loads[1] = (address, current);
                loads[2] = (dirty_addr, dirty);
                let word = if x < 4 {
                    let coordinate = if y == 0xff { 0 } else { y & 7 };
                    let map = if w == 0xff { 0 } else { w & 7 };
                    let shift = x * 6;
                    (current & !(0x3f << shift)) | (coordinate << 3 | map) << shift
                } else {
                    current
                };
                indirect_order_stores = [
                    (address, 4, word),
                    command,
                    (FIFO, 4, word),
                    (dirty_addr, 4, dirty | 3),
                    acknowledge,
                ];
                &indirect_order_stores[usize::from(x >= 4)..]
            }
            Self::SetTevIndirect => {
                if x >= 16 {
                    return None;
                }
                let stack = cpu.gpr[1].checked_add(8)?;
                let bytes = mem.ram(stack, 8)?;
                if stack & 3 != 0 || overlaps(bytes, marker) {
                    return None;
                }
                let p9 = u32::from_be_bytes(bytes[..4].try_into().ok()?);
                let p10 = u32::from_be_bytes(bytes[4..].try_into().ok()?);
                loads[1] = (stack, p9);
                loads[2] = (stack.checked_add(4)?, p10);
                indirect_args = Some((stack, bytes.try_into().ok()?));
                let [matrix, wrap_s, wrap_t, add_previous] =
                    [cpu.gpr[7], cpu.gpr[8], cpu.gpr[9], cpu.gpr[10]];
                let word = (x + 0x10) << 24
                    | (add_previous & 1) << 20
                    | (p9 & 1) << 19
                    | (wrap_t & 7) << 16
                    | (wrap_s & 7) << 13
                    | (matrix & 15) << 9
                    | (p10 & 3) << 7
                    | (h & 7) << 4
                    | (w & 3) << 2
                    | y & 3;
                bp_stores = [command, (FIFO, 4, word), acknowledge];
                &bp_stores[..]
            }
            Self::SetFogRange => {
                fog_stores = [acknowledge; 13];
                let offset = if x != 0 {
                    let bytes = mem.ram(w, 20)?;
                    if w & 1 != 0 || overlaps(bytes, marker) {
                        return None;
                    }
                    fog_coefficients = Some((w, bytes.try_into().ok()?));
                    for (i, packed) in bytes.as_chunks::<4>().0.iter().enumerate() {
                        let pair = u32::from_be_bytes(*packed);
                        loads[i + 1] = (w.checked_add(4 * i as u32)?, pair);
                        let word =
                            (0xe9 + i as u32) << 24 | (pair & 0xfff) << 12 | (pair >> 16) & 0xfff;
                        fog_stores[2 * i] = command;
                        fog_stores[2 * i + 1] = (FIFO, 4, word);
                    }
                    10
                } else {
                    0
                };
                let word = 0xe800_0000 | (x & 1) << 10 | y.wrapping_add(0x156) & 0x3ff;
                fog_stores[offset] = command;
                fog_stores[offset + 1] = (FIFO, 4, word);
                &fog_stores[..offset + 3]
            }
            Self::Tev(setting) => {
                if x >= 16 {
                    return None;
                }
                let offset = match setting {
                    TevState::ColorInputs | TevState::ColorOp => 0x180,
                    TevState::AlphaInputs | TevState::AlphaOp => 0x1c0,
                };
                let address = state.checked_add(offset + 4 * x)?;
                let cached = mem.ram(address, 4)?;
                if overlaps(code, cached)
                    || overlaps(slot_bytes, cached)
                    || overlaps(marker, cached)
                {
                    return None;
                }
                let old = read_word(mem, address)?;
                loads[1] = (address, old);
                let fourth = cpu.gpr[7];
                let word = match setting {
                    TevState::ColorInputs => {
                        (old & 0xffff_0000)
                            | (y & 15) << 12
                            | (w & 15) << 8
                            | (h & 15) << 4
                            | fourth & 15
                    }
                    TevState::AlphaInputs => {
                        (old & 0xffff_000f)
                            | (y & 7) << 13
                            | (w & 7) << 10
                            | (h & 7) << 7
                            | (fourth & 7) << 4
                    }
                    TevState::ColorOp | TevState::AlphaOp => {
                        let selector = if (y as i32) < 2 {
                            (w & 3) | (h & 3) << 4
                        } else {
                            3 | (y & 6) << 3
                        };
                        let control =
                            selector | (y & 1) << 2 | (fourth & 1) << 3 | (cpu.gpr[8] & 3) << 6;
                        (old & 0xff00_ffff) | control << 16
                    }
                };
                tev_stores = [command, (FIFO, 4, word), (address, 4, word), acknowledge];
                &tev_stores[..]
            }
            Self::TevColor(format) => {
                if x >= 4 || y & 3 != 0 {
                    return None;
                }
                let length = if format == TevColor::Signed10 { 8 } else { 4 };
                if overlaps(mem.ram(y, length)?, marker) {
                    return None;
                }
                let packed = read_word(mem, y)?;
                loads[1] = (y, packed);
                let (ra, bg) = if format == TevColor::Signed10 {
                    let tail = y.checked_add(4)?;
                    let blue_alpha = read_word(mem, tail)?;
                    loads[2] = (tail, blue_alpha);
                    (
                        (blue_alpha & 0x7ff) << 12 | (packed >> 16) & 0x7ff,
                        (packed & 0x7ff) << 12 | (blue_alpha >> 16) & 0x7ff,
                    )
                } else {
                    (
                        (packed & 0xff) << 12 | packed >> 24,
                        ((packed >> 16) & 0xff) << 12 | (packed >> 8) & 0xff,
                    )
                };
                let konst = format == TevColor::Konst;
                let address_bits = 0xe000_0000 | x << 25 | u32::from(konst) << 23;
                let first = (FIFO, 4, address_bits | ra);
                let second = (FIFO, 4, address_bits | 0x0100_0000 | bg);
                tev_color_stores = [
                    command,
                    first,
                    command,
                    second,
                    command,
                    second,
                    command,
                    second,
                    acknowledge,
                ];
                if konst {
                    tev_color_stores[4] = acknowledge;
                    &tev_color_stores[..5]
                } else {
                    &tev_color_stores[..]
                }
            }
            Self::GeneralMode(setting) => {
                let mode_addr = state.checked_add(0x254)?;
                let dirty_addr = state.checked_add(0x5fc)?;
                for address in [mode_addr, dirty_addr] {
                    let bytes = mem.ram(address, 4)?;
                    if overlaps(code, bytes) || overlaps(slot_bytes, bytes) {
                        return None;
                    }
                }
                let mode = read_word(mem, mode_addr)?;
                let dirty = read_word(mem, dirty_addr)?;
                loads[1] = (mode_addr, mode);
                loads[2] = (dirty_addr, dirty);
                let (mask, fields, flags) = match setting {
                    GeneralMode::NumTexGens => (0xf, x & 0xf, 0x0200_0004),
                    GeneralMode::CullMode => {
                        let cull = (x & 1) << 15 | (x & 2) << 13;
                        (0xc000, cull, 4)
                    }
                    GeneralMode::NumChans => (0x70, (x & 7) << 4, 0x0100_0004),
                    GeneralMode::NumIndStages => (0x0007_0000, (x & 7) << 16, 6),
                    GeneralMode::NumTevStages => (0x3c00, (x.wrapping_sub(1) & 15) << 10, 4),
                };
                deferred_stores = [
                    (mode_addr, 4, (mode & !mask) | fields),
                    (dirty_addr, 4, dirty | flags),
                ];
                &deferred_stores[..]
            }
            Self::ChannelColor(setting) => {
                let mask = match x {
                    0 | 1 => 0xffff_ff00,
                    2 | 3 => 0xff,
                    4 | 5 => u32::MAX,
                    _ => return None,
                };
                if y & 3 != 0 {
                    return None;
                }
                let (base, flag) = match setting {
                    ChannelColor::Ambient => (0xa8, 0x100),
                    ChannelColor::Material => (0xb0, 0x400),
                };
                let channel = x & 1;
                let color_addr = state.checked_add(base + 4 * channel)?;
                let dirty_addr = state.checked_add(0x5fc)?;
                let source = mem.ram(y, 4)?;
                for address in [color_addr, dirty_addr] {
                    let bytes = mem.ram(address, 4)?;
                    if overlaps(code, bytes)
                        || overlaps(slot_bytes, bytes)
                        || overlaps(source, bytes)
                    {
                        return None;
                    }
                }
                let incoming = read_word(mem, y)?;
                let color = read_word(mem, color_addr)?;
                let dirty = read_word(mem, dirty_addr)?;
                loads[1] = (y, incoming);
                loads[2] = (color_addr, color);
                loads[3] = (dirty_addr, dirty);
                deferred_stores = [
                    (dirty_addr, 4, dirty | flag << channel),
                    (color_addr, 4, (color & !mask) | incoming & mask),
                ];
                &deferred_stores[..]
            }
            Self::ChannelControl => {
                let channel = x & 3;
                let control_addr = state.checked_add(0xb8 + channel * 4)?;
                let dirty_addr = state.checked_add(0x5fc)?;
                let mirror = match x {
                    4 => Some((state.checked_add(0xc0)?, 0x5000)),
                    5 => Some((state.checked_add(0xc4)?, 0xa000)),
                    _ => None,
                };
                for address in [
                    Some(control_addr),
                    Some(dirty_addr),
                    mirror.map(|(addr, _)| addr),
                ]
                .into_iter()
                .flatten()
                {
                    let bytes = mem.ram(address, 4)?;
                    if overlaps(code, bytes) || overlaps(slot_bytes, bytes) {
                        return None;
                    }
                }
                let [lights, diffuse, attenuation] = [cpu.gpr[7], cpu.gpr[8], cpu.gpr[9]];
                let diffuse = if attenuation == 0 { 0 } else { diffuse & 3 };
                let word = (lights & 0xf0) << 7
                    | (lights & 0xf) << 2
                    | u32::from(attenuation != 0) << 10
                    | u32::from(attenuation != 2) << 9
                    | diffuse << 7
                    | (w & 1) << 6
                    | (y & 1) << 1
                    | h & 1;
                let dirty = read_word(mem, dirty_addr)?;
                loads[1] = (dirty_addr, dirty);
                let marked = dirty | (0x1000 << channel);
                let control_write = (control_addr, 4, word);
                let dirty_write = (dirty_addr, 4, marked);
                if let Some((address, both)) = mirror {
                    channel_stores = [
                        control_write,
                        dirty_write,
                        (address, 4, word),
                        (dirty_addr, 4, marked | both),
                    ];
                    &channel_stores[..]
                } else {
                    deferred_stores = [control_write, dirty_write];
                    &deferred_stores[..]
                }
            }
            Self::SetPixelFormat => {
                if x >= 8 {
                    return None;
                }
                let table_address = PIXEL_FORMAT_TABLE + 4 * x;
                let table_word = mem.ram(table_address, 4)?;
                if overlaps(marker, table_word) {
                    return None;
                }
                let entry = read_word(mem, table_address)?;
                loads[1] = (table_address, entry);
                let cached_word = |offset| {
                    let address = state.checked_add(offset)?;
                    let cached = mem.ram(address, 4)?;
                    if overlaps(code, cached)
                        || overlaps(slot_bytes, cached)
                        || overlaps(marker, cached)
                        || overlaps(table_word, cached)
                    {
                        return None;
                    }
                    Some((address, read_word(mem, address)?))
                };
                let (pe_address, old_pe) = cached_word(0x22c)?;
                loads[2] = (pe_address, old_pe);
                let pe = (old_pe & !0x3f) | (y & 7) << 3 | entry & 7;
                format_stores = Vec::with_capacity(9);
                format_stores.push((pe_address, 4, pe));
                if pe != old_pe {
                    let (mode_address, mode) = cached_word(0x254)?;
                    let (dirty_address, dirty) = cached_word(0x5fc)?;
                    loads[3] = (mode_address, mode);
                    loads[4] = (dirty_address, dirty);
                    let antialias = u32::from(x == 2) << 9;
                    format_stores.extend([
                        command,
                        (FIFO, 4, pe),
                        (mode_address, 4, (mode & !(1 << 9)) | antialias),
                        (dirty_address, 4, dirty | 4),
                    ]);
                }
                if entry == 4 {
                    let (color_address, color) = cached_word(0x224)?;
                    loads[5] = (color_address, color);
                    let y_channel = (x.wrapping_sub(4) & 3) << 9;
                    let word = 0x4200_0000 | (color & 0x00ff_f9ff) | y_channel;
                    format_stores.extend([(color_address, 4, word), command, (FIFO, 4, word)]);
                }
                format_stores.push(acknowledge);
                &format_stores[..]
            }
            Self::GetScissor => return None,
        };
        // Nested wrappers may save guest registers only in their EABI stack
        // frame and the caller's linkage area. Keep these writes in the same
        // journal as BP writes so validation has no live side effects.
        let nested = self.texture_flush_range().is_some();
        let tev_frame = e1 && matches!(self, Self::SetTevIndirect | Self::SetTevSwapTable);
        let frame = if nested || tev_frame {
            let callee = if nested {
                mem.ram(TEXTURE_FLUSH, 36)?
            } else {
                code
            };
            let frame = stack_bounds(code, cpu.gpr[1])?;
            let stack = mem.ram(frame.0, (frame.1 - frame.0) as usize)?;
            if (nested && read_word(mem, TEXTURE_FLUSH_RETURN)? != BLR)
                || overlaps(code, stack)
                || overlaps(callee, stack)
                || loads.iter().any(|&(address, _)| {
                    mem.ram(address, 4)
                        .is_some_and(|bytes| overlaps(stack, bytes))
                })
                || stores.iter().any(|&(address, width, _)| {
                    address != FIFO
                        && mem
                            .ram(address, width as usize)
                            .is_none_or(|bytes| overlaps(stack, bytes) || overlaps(callee, bytes))
                })
            {
                return None;
            }
            Some(frame)
        } else {
            None
        };
        // Validate the PPC body on a CPU clone. Stage only the known RAM
        // words so no RAM or FIFO write escapes before the full comparison.
        let mut returned = cpu.clone();
        let mut written = 0;
        let branched = matches!(
            self,
            Self::SetMatrixIndex
                | Self::SetPixelFormat
                | Self::SetZTexture
                | Self::Tev(TevState::ColorOp | TevState::AlphaOp)
                | Self::TevSelection(TevSelection::KonstColor | TevSelection::KonstAlpha)
                | Self::SetTevOrder
                | Self::SetIndirectScale
                | Self::SetIndirectOrder
                | Self::SetFogRange
                | Self::ChannelColor(_)
                | Self::ChannelControl
        );
        let indexed_cache = matches!(
            self,
            Self::Tev(_)
                | Self::TevSelection(_)
                | Self::SetTevSwapTable
                | Self::SetTevOrder
                | Self::SetIndirectScale
                | Self::EnableTexOffsets
                | Self::ChannelControl
        );
        let mut journal: Vec<(u32, u32, u32)> = Vec::new();
        let mut in_flush = None;
        let mut flushes = 0;
        loop {
            if let Some((resume, stop)) = in_flush {
                if returned.pc == TEXTURE_FLUSH_RETURN {
                    if written != stop || returned.lr != resume {
                        return None;
                    }
                    returned.step(mem).ok()?;
                    in_flush = None;
                    continue;
                }
                if !(TEXTURE_FLUSH..TEXTURE_FLUSH_RETURN).contains(&returned.pc) {
                    return None;
                }
            } else if returned.pc == terminal {
                break;
            } else if !(pc..terminal).contains(&returned.pc) {
                return None;
            }
            let word = mem.read_u32(returned.pc).ok()?;
            if word == BLR && branched {
                break;
            }
            // Both lwz and lwzx read one of the known words, including
            // the staged value when a verified store has already executed.
            let indexed = match word & 0xfc00_07ff {
                0x7c00_002e if indexed_cache || self == Self::SetPixelFormat => Some(32),
                0x7c00_012e if indexed_cache => Some(36),
                _ => None,
            };
            let opcode = indexed.unwrap_or(word >> 26);
            match opcode {
                32 | 34 | 36 | 37 | 38 | 40 | 44 => {
                    let base_reg = ((word >> 16) & 31) as usize;
                    let reg = ((word >> 21) & 31) as usize;
                    let base = if base_reg == 0 {
                        0
                    } else {
                        returned.gpr[base_reg]
                    };
                    let address = if indexed.is_some() {
                        base.wrapping_add(returned.gpr[((word >> 11) & 31) as usize])
                    } else {
                        base.wrapping_add_signed(i32::from(word as i16))
                    };
                    let stack_access = frame.is_some_and(|(start, end)| {
                        in_flush.is_none()
                            && address & 3 == 0
                            && (start..=end - 4).contains(&address)
                    });
                    match opcode {
                        34 if e1 && matches!(self, Self::ChannelColor(_)) => {
                            if address != y.checked_add(3)? {
                                return None;
                            }
                            returned.gpr[reg] = loads[1].1 & 0xff;
                        }
                        34 => {
                            let (start, bytes) = indirect_args.as_ref()?;
                            let index = address.checked_sub(*start)? as usize;
                            returned.gpr[reg] = u32::from(*bytes.get(index)?);
                        }
                        40 => {
                            let (start, bytes) = fog_coefficients.as_ref()?;
                            let index = address.checked_sub(*start)? as usize;
                            if !index.is_multiple_of(2) {
                                return None;
                            }
                            let input = bytes.get(index..index.checked_add(2)?)?;
                            returned.gpr[reg] =
                                u32::from(u16::from_be_bytes(input.try_into().ok()?));
                        }
                        32 if stack_access => {
                            let last = journal
                                .iter()
                                .rev()
                                .find(|&&(at, width, _)| at == address && width == 4);
                            returned.gpr[reg] = match last {
                                Some(&(_, _, value)) => value,
                                None => read_word(mem, address)?,
                            };
                        }
                        32 => {
                            let (_, original) = loads.iter().find(|&&(at, _)| at == address)?;
                            let pending = stores[..written]
                                .iter()
                                .rev()
                                .find(|&&(at, width, _)| at == address && width == 4);
                            returned.gpr[reg] = pending.map_or(*original, |&(_, _, word)| word);
                        }
                        opcode => {
                            let (width, value) = match opcode {
                                38 => (1, returned.gpr[reg] & 0xff),
                                44 => (2, returned.gpr[reg] & 0xffff),
                                _ => (4, returned.gpr[reg]),
                            };
                            let write = (address, width, value);
                            if stack_access && width == 4 {
                                if opcode == 37 {
                                    if reg != 1 || base_reg != 1 || frame?.0 != address {
                                        return None;
                                    }
                                    returned.gpr[1] = address;
                                }
                            } else {
                                if opcode == 37
                                    || stores.get(written)? != &write
                                    || in_flush.is_some_and(|(_, stop)| written >= stop)
                                {
                                    return None;
                                }
                                written += 1;
                            }
                            if frame.is_some() {
                                journal.push(write);
                            }
                        }
                    }
                    // The final real BLR records the visible CIA.
                    returned.pc += 4;
                    returned.cycles += 1;
                    continue;
                }
                7 | 14 | 15 | 20 | 21 | 24 | 25 | 28 => {}
                8 if self == Self::ChannelControl || (e1 && self == Self::SetTevOrder) => {} // subfic
                10 | 11 if branched => {}
                16 | 18 if branched && forward_branch(word, returned.pc, terminal) => {}
                18 if nested && in_flush.is_none() && word & 3 == 1 => {
                    let displacement = ((word << 6) as i32 >> 6) & !3;
                    if returned.pc.checked_add_signed(displacement)? != TEXTURE_FLUSH {
                        return None;
                    }
                    let expected = if self == Self::SetFieldMode {
                        [3, 8]
                    } else {
                        [0, 7]
                    };
                    if written != *expected.get(flushes)? {
                        return None;
                    }
                    flushes += 1;
                    in_flush = Some((returned.pc + 4, written + 3));
                }
                31 if self == Self::SetPixelFormat && matches!((word >> 1) & 1023, 0 | 32) => {}
                31 if self == Self::ChannelControl && matches!((word >> 1) & 1023, 24 | 104) => {} // slw, neg
                31 if self == Self::SetTevOrder && matches!((word >> 1) & 1023, 24 | 60) => {} // slw, andc
                31 if e1 && self == Self::SetTevOrder && matches!((word >> 1) & 1023, 8 | 202) => {} // subfc, addze
                31 if e1 && matches!(self, Self::ChannelColor(_)) && (word >> 1) & 1023 == 24 => {} // slw
                31 if frame.is_some()
                    && in_flush.is_none()
                    && (word >> 16) & 1023 == guest_cpu::SPR_LR as u32
                    && matches!((word >> 1) & 1023, 339 | 467) => {}
                31 if matches!((word >> 1) & 1023, 26 | 28 | 40 | 266 | 444) => {}
                _ => return None,
            }
            returned.step(mem).ok()?;
        }
        if written != stores.len()
            || (nested && flushes != 2)
            || frame.is_some() && (returned.gpr[1] != cpu.gpr[1] || returned.lr != cpu.lr)
        {
            return None;
        }
        returned.step(mem).ok()?;
        let writes = if frame.is_some() {
            journal.as_slice()
        } else {
            stores
        };
        for &(address, width, value) in writes {
            if address == FIFO {
                mem.mmio.write(FIFO, width, value);
            } else if width == 4 {
                mem.write_u32(address, value)
                    .expect("validated GX RAM word");
            } else {
                mem.write_u16(address, value as u16)
                    .expect("validated GX acknowledgement");
            }
        }
        Some(returned)
    }
}

fn stack_bounds(code: &[u8], sp: u32) -> Option<(u32, u32)> {
    let enter = code
        .as_chunks::<4>()
        .0
        .iter()
        .take(4)
        .map(|&raw| u32::from_be_bytes(raw))
        .find(|&word| word & 0xffff_0000 == 0x9421_0000)?; // stwu r1,frame(r1)
    let start = sp.checked_add_signed(i32::from(enter as i16))?;
    (start & 3 == 0 && start < sp).then_some((start, sp.checked_add(8)?))
}

fn unpack(word: u32) -> [u32; 2] {
    [word >> 12 & COORD_MASK, word & COORD_MASK]
}

fn pack(word: u32, x: u32, y: u32) -> u32 {
    word & 0xff80_0800 | (x & COORD_MASK) << 12 | y & COORD_MASK
}
