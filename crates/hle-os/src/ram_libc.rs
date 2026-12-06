//! Register-call adapters for standard C memory and string operations on guest RAM.

use super::AccountedLeaf;
use guest_cpu::{Cpu, GuestRuntime, XER_CA};
use guest_mem::Mem;
use std::cmp::Ordering;

const LOCALE_TABLE: u32 = 0x8035_0e68;
const MBTOWC_NOCONV: u32 = 0x802d_ed94;
const WCTOMB_NOCONV: u32 = 0x802d_ede0;
const ERRNO: u32 = 0x8042_afe8;
const MAX_TEXT_SCAN: usize = 4096;

/// Native operations with the 32-bit C argument and return register layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RamLibc {
    Memcpy,
    Memmove,
    Memset,
    Memcmp,
    Memchr,
    Memrchr,
    Strlen,
    Strnlen,
    Strcmp,
    Strncmp,
    Strcpy,
    Strncpy,
    Strcat,
    Strncat,
    Strchr,
    Strrchr,
    Strstr,
    Wmemcpy,
    Wmemchr,
    Wcslen,
    Wcscpy,
    Wcsncpy,
    Wcscmp,
    Wcschr,
    MbtowcNoconv,
    WctombNoconv,
    Mbstowcs,
    Wcstombs,
    Atoi,
}

impl RamLibc {
    pub(super) fn locale_call_code(self) -> Option<&'static [(u32, u32)]> {
        match self {
            Self::Mbstowcs => Some(&[
                (0x802d_edfc, 0x802d_eeb8),
                (0x802d_c69c, 0x802d_c6b4),
                (MBTOWC_NOCONV, MBTOWC_NOCONV + 0x48),
            ]),
            Self::Wcstombs => Some(&[
                (0x802d_eebc, 0x802d_ef70),
                (WCTOMB_NOCONV, WCTOMB_NOCONV + 0x18),
                (0x802e_19f8, 0x802e_1a38),
            ]),
            Self::Atoi => Some(&[
                (0x802e_2108, 0x802e_21c8),
                (0x802e_1cf4, 0x802e_2104),
                (0x802e_18b0, 0x802e_1934),
            ]),
            _ => None,
        }
    }

    /// Reports the caller's result span, including written terminators and errno.
    pub(super) fn locale_output(self, mem: &Mem, args: &[u32; 32], count: u32) -> (u32, usize) {
        if self == Self::Atoi {
            return (ERRNO, 4);
        }
        let (out, src, limit) = (args[3], args[4], args[5]);
        if out == 0 {
            return (out, 0);
        }
        let len = match self {
            Self::Mbstowcs => (count as usize + usize::from(count < limit)) * 2,
            Self::Wcstombs if src != 0 => {
                let terminator = src
                    .checked_add(count * 2)
                    .and_then(|at| mem.ram(at, 2))
                    .is_some_and(|unit| unit == [0, 0]);
                count as usize + usize::from(terminator)
            }
            _ => 0,
        };
        (out, len)
    }

    pub(super) fn leaf_return_offset(self) -> Option<u32> {
        match self {
            Self::Memchr | Self::Memrchr | Self::Strcat => Some(0x28),
            Self::Strncpy => Some(0x40),
            Self::Strncat => Some(0x48),
            Self::Strchr => Some(0x2c),
            Self::Strrchr => Some(0x44),
            Self::Strncmp => Some(0x3c),
            Self::Strcpy => Some(0xbc),
            Self::Strstr => Some(0x64),
            Self::Wmemchr => Some(0x24),
            Self::Wcslen | Self::Wcscpy => Some(0x18),
            Self::Wcsncpy => Some(0x40),
            Self::Wcscmp => Some(0x30),
            Self::Wcschr => Some(0x28),
            Self::MbtowcNoconv => Some(0x48),
            Self::WctombNoconv => Some(0x18),
            _ => None,
        }
    }

    /// Takes arguments from r3–r5 and supplies the result for r3.
    ///
    /// A declined call leaves guest RAM untouched and needs the guest path.
    /// Reasons include MMIO, crossing a RAM bank, and overlap for memcpy.
    /// Empty bounded operations succeed without touching guest memory.
    pub fn execute(self, mem: &mut Mem, gprs: &[u32; 32]) -> Option<u32> {
        let (a, b, n) = (gprs[3], gprs[4], gprs[5] as usize);
        match self {
            Self::Memcpy => mem.copy_ram_nonoverlapping(a, b, n).then_some(a),
            Self::Memmove => mem.move_ram(a, b, n).then_some(a),
            Self::Memset => mem.fill_ram(a, b as u8, n).then_some(a),
            Self::Memcmp => mem.compare_ram(a, b, n).map(|order| match order {
                Ordering::Less => u32::MAX, // -1 in the guest's signed int
                Ordering::Equal => 0,
                Ordering::Greater => 1,
            }),
            Self::Memchr | Self::Memrchr => {
                if n == 0 {
                    return Some(0);
                }
                let bytes = mem.ram(a, n)?;
                let hit = find_byte(bytes, b as u8, self == Self::Memrchr);
                Some(hit.map_or(0, |offset| a + offset as u32))
            }
            Self::Strlen => mem.strnlen_ram(a, usize::MAX).map(|len| len as u32),
            Self::Strnlen => mem.strnlen_ram(a, b as usize).map(|len| len as u32),
            Self::Strcmp => strcmp(mem, a, b).map(|result| result as u32),
            Self::Strncmp => compare_strings(mem, a, b, n).map(|result| result as u32),
            Self::Strcpy => {
                let len = mem.strnlen_ram(b, usize::MAX)?.checked_add(1)?;
                mem.copy_ram_nonoverlapping(a, b, len).then_some(a)
            }
            Self::Strncpy => strncpy(mem, a, b, n),
            Self::Strcat => append_string(mem, a, b, usize::MAX),
            Self::Strncat => append_string(mem, a, b, n),
            Self::Strchr | Self::Strrchr => search_string(mem, a, b as u8, self == Self::Strrchr),
            Self::Strstr => find_substring(mem, a, b),
            // The E1 wrapper shifts the 32-bit element count before tail-calling memcpy.
            Self::Wmemcpy => mem
                .copy_ram_nonoverlapping(a, b, gprs[5].wrapping_shl(1) as usize)
                .then_some(a),
            Self::Wmemchr => find_wide_unit(mem, a, b, Some(n)),
            Self::Wcslen => wide_length(mem, a, usize::MAX).map(|len| len as u32),
            Self::Wcscpy => copy_wide_string(mem, a, b, usize::MAX),
            Self::Wcsncpy => copy_wide_string(mem, a, b, n),
            Self::Wcscmp => compare_wide_strings(mem, a, b),
            Self::Wcschr => find_wide_unit(mem, a, u32::from(b as u16), None),
            Self::MbtowcNoconv => mbtowc_noconv(mem, a, b, n),
            Self::Mbstowcs => mbstowcs(mem, a, b, n),
            Self::Wcstombs => wcstombs(mem, a, b, n),
            Self::Atoi => atoi(mem, a),
            Self::WctombNoconv => {
                if a == 0 {
                    return Some(0);
                }
                mem.ram_mut(a, 1)?[0] = b as u8;
                Some(1)
            }
        }
    }

    /// Skips the matched byte loop and executes only its verified PPC tail.
    /// Unknown code or RAM uses the existing accounted comparison. A known
    /// loop that may reach the next hardware poll stays with the interpreter.
    pub(super) fn run_byte_search(
        self,
        pc: u32,
        cpu: &mut Cpu,
        mem: &mut Mem,
        end: u64,
    ) -> AccountedLeaf {
        let reverse = match self {
            Self::Memchr => false,
            Self::Memrchr => true,
            _ => return AccountedLeaf::Unsupported,
        };
        if !byte_search_code(mem, pc, reverse) {
            return AccountedLeaf::Unsupported;
        }
        let [base, needle, len] = [cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]];
        let needle = needle as u8;
        let bytes = if len == 0 {
            &[]
        } else if let Some(bytes) = mem.ram(base, len as usize) {
            bytes
        } else {
            return AccountedLeaf::Unsupported;
        };
        let available = end.saturating_sub(cpu.cycles);
        // A hit on the first byte retires at cycle 9, and each preceding
        // miss adds five cycles. Retire strictly before the poll.
        let count = u64::from(len).min(available.saturating_sub(5) / 5) as usize;
        let start = if reverse { bytes.len() - count } else { 0 };
        let hit = find_byte(&bytes[start..start + count], needle, reverse).map(|offset| {
            let offset = start + offset;
            let earlier = if reverse {
                bytes.len() - 1 - offset
            } else {
                offset
            };
            (offset as u32, earlier as u32)
        });
        let (retired, tail_steps) = match hit {
            Some((_, earlier)) => (9 + 5 * u64::from(earlier), 2),
            None if count == bytes.len() => (8 + 5 * u64::from(len), 4),
            None => return AccountedLeaf::Poll,
        };
        if retired >= available {
            return AccountedLeaf::Poll;
        }

        let mut returned = cpu.clone();
        returned.gpr[4] = u32::from(needle);
        if let Some((offset, earlier)) = hit {
            returned.gpr[0] = u32::from(needle);
            returned.gpr[3] = base + offset;
            returned.gpr[5] = len - earlier;
            returned.xer |= XER_CA; // The last successful addic. decremented a positive counter.
            returned.pc = pc + 0x14; // cmplw; beqlr
        } else {
            if let Some(&last) = if reverse { bytes.first() } else { bytes.last() } {
                returned.gpr[0] = u32::from(last);
            }
            returned.gpr[5] = 1;
            returned.pc = pc + 0x1c; // addic.; bne; li; blr
        }
        AccountedLeaf::finish(cpu, mem, returned, retired, tail_steps)
    }

    /// Returns the word for `r3`, calling `original` if the RAM operation declines.
    ///
    /// Handled RAM calls leave guest cycle accounting to the caller.
    /// The fallback follows the runtime's synchronous guest-call contract.
    pub fn execute_or_call_guest(
        self,
        runtime: &mut dyn GuestRuntime,
        original: u32,
        gprs: &[u32; 32],
    ) -> Result<u32, String> {
        if let Some(value) = self.execute(runtime.memory(), gprs) {
            return Ok(value);
        }
        runtime
            .call_registers(original, &gprs[3..6], &[])
            .map(|result| result.r3)
    }
}

fn find_byte(bytes: &[u8], needle: u8, reverse: bool) -> Option<usize> {
    if reverse {
        bytes.iter().rposition(|&byte| byte == needle)
    } else {
        bytes.iter().position(|&byte| byte == needle)
    }
}

/// The E1 forward/reverse byte loops use the same countdown and return.
/// Allow reordering of the independent setup instructions. Reverse setup
/// must add the original length to r3 before incrementing r5.
fn byte_search_code(mem: &Mem, pc: u32, reverse: bool) -> bool {
    const MASK: u32 = 0x5484_063e; // clrlwi r4,r4,24
    const INC: u32 = 0x38a5_0001; // addi r5,r5,1
    let (init, load) = if reverse {
        (0x7c63_2a14, 0x8c03_ffff) // add r3,r3,r5; lbzu r0,-1(r3)
    } else {
        (0x3863_ffff, 0x8c03_0001) // addi r3,r3,-1; lbzu r0,1(r3)
    };
    let Some(code) = mem.ram(pc, 44) else {
        return false;
    };
    let (words, _) = code.as_chunks::<4>();
    let prefix = [words[0], words[1], words[2]].map(u32::from_be_bytes);
    let tail = [
        0x4800_0010, // b to countdown
        load,
        0x7c00_2040, // cmplw r0,r4
        0x4d82_0020, // beqlr
        0x34a5_ffff, // addic. r5,r5,-1
        0x4082_fff0, // bne to load
        0x3860_0000, // li r3,0
        0x4e80_0020, // blr
    ];
    [init, INC, MASK].iter().all(|word| prefix.contains(word))
        && (!reverse || prefix.into_iter().find(|&word| word != MASK) == Some(init))
        && words[3..].iter().copied().map(u32::from_be_bytes).eq(tail)
}

/// Checks the E1 wide copy wrapper before accounting its two separate code spans.
pub(super) fn wide_copy_tail(mem: &Mem, entry: u32, target: u32) -> Option<u32> {
    let branch_pc = entry.checked_add(4)?;
    let [scale, branch] = mem.ram(entry, 8)?.as_chunks::<4>().0 else {
        return None;
    };
    let branch = u32::from_be_bytes(*branch);
    let offset = ((branch << 6) as i32 >> 6) as u32;
    (u32::from_be_bytes(*scale) == 0x54a5_083c
        && branch & 0xfc00_0003 == 0x4800_0000
        && branch_pc.wrapping_add(offset) == target)
        .then_some(branch_pc)
}

/// Compares unsigned bytes through the first difference or shared NUL.
pub(super) fn strcmp(mem: &Mem, lhs: u32, rhs: u32) -> Option<i32> {
    compare_strings(mem, lhs, rhs, usize::MAX)
}

fn compare_strings(mem: &Mem, lhs: u32, rhs: u32, limit: usize) -> Option<i32> {
    if limit == 0 {
        return Some(0);
    }
    let lhs = mem.ram_to_bank_end(lhs)?;
    let rhs = mem.ram_to_bank_end(rhs)?;
    for (&left, &right) in lhs.iter().zip(rhs).take(limit) {
        if left != right || left == 0 {
            return Some(i32::from(left) - i32::from(right));
        }
    }
    (lhs.len().min(rhs.len()) >= limit).then_some(0)
}

/// Copies through the first NUL or the bound, then zero-fills the remainder.
fn strncpy(mem: &mut Mem, dst: u32, src: u32, len: usize) -> Option<u32> {
    if len == 0 {
        return Some(dst);
    }
    mem.ram(dst, len)?;
    let prefix = mem.strnlen_ram(src, len)?;
    let copied = prefix + usize::from(prefix < len);
    copy_and_pad(mem, dst, src, copied, len).then_some(dst)
}

/// Appends up to the bound and writes the new string terminator.
fn append_string(mem: &mut Mem, dst: u32, src: u32, limit: usize) -> Option<u32> {
    let end = dst.checked_add(mem.strnlen_ram(dst, usize::MAX)? as u32)?;
    let prefix = mem.strnlen_ram(src, limit)?;
    let copied = prefix + usize::from(prefix < limit);
    copy_and_pad(mem, end, src, copied, prefix + 1).then_some(dst)
}

/// Validate both actual RAM spans, including padding, before the first write.
fn copy_and_pad(mem: &mut Mem, dst: u32, src: u32, copied: usize, len: usize) -> bool {
    let Some(dest) = mem.ram(dst, len).map(|bytes| bytes.as_ptr().addr()) else {
        return false;
    };
    let Some(padding) = dst.checked_add(copied as u32) else {
        return false;
    };
    if copied != 0 {
        let Some(source) = mem.ram(src, copied).map(|bytes| bytes.as_ptr().addr()) else {
            return false;
        };
        if (source < dest + len && dest < source + copied)
            || !mem.copy_ram_nonoverlapping(dst, src, copied)
        {
            return false;
        }
    }
    // The complete destination, including this suffix, was checked above.
    mem.fill_ram(padding, 0, len - copied)
}

fn search_string(mem: &Mem, address: u32, needle: u8, reverse: bool) -> Option<u32> {
    let bytes = mem.ram_to_bank_end(address)?;
    let hit = if reverse {
        let end = find_byte(bytes, 0, false)?;
        find_byte(&bytes[..=end], needle, true)
    } else {
        let stop = bytes.iter().position(|&byte| byte == needle || byte == 0)?;
        (bytes[stop] == needle).then_some(stop)
    };
    Some(hit.map_or(0, |offset| address + offset as u32))
}

fn find_substring(mem: &Mem, haystack: u32, needle: u32) -> Option<u32> {
    // The E1 implementation treats a null needle as an empty string.
    if needle == 0 {
        return Some(haystack);
    }
    let needle_len = mem.strnlen_ram(needle, usize::MAX)?;
    if needle_len == 0 {
        return Some(haystack);
    }
    let haystack_len = mem.strnlen_ram(haystack, usize::MAX)?;
    let text = mem.ram(haystack, haystack_len)?;
    let pattern = mem.ram(needle, needle_len)?;
    let found = text.windows(pattern.len()).position(|part| part == pattern);
    Some(found.map_or(0, |offset| haystack + offset as u32))
}

fn wide_units(mem: &Mem, address: u32) -> Option<&[[u8; 2]]> {
    if !address.is_multiple_of(2) {
        return None;
    }
    Some(mem.ram_to_bank_end(address)?.as_chunks::<2>().0)
}

fn wide_length(mem: &Mem, address: u32, limit: usize) -> Option<usize> {
    let units = wide_units(mem, address)?;
    units
        .iter()
        .take(limit)
        .position(|unit| *unit == [0, 0])
        .or_else(|| (units.len() >= limit).then_some(limit))
}

fn copy_wide_string(mem: &mut Mem, dst: u32, src: u32, limit: usize) -> Option<u32> {
    if limit == 0 {
        return Some(dst);
    }
    if !dst.is_multiple_of(2) {
        return None;
    }
    let prefix = wide_length(mem, src, limit)?;
    let copied = prefix + usize::from(prefix < limit);
    let len = if limit == usize::MAX { copied } else { limit };
    copy_and_pad(mem, dst, src, copied * 2, len.checked_mul(2)?).then_some(dst)
}

fn compare_wide_strings(mem: &Mem, left: u32, right: u32) -> Option<u32> {
    let left = wide_units(mem, left)?;
    let right = wide_units(mem, right)?;
    for (&a, &b) in left.iter().zip(right) {
        if a != b || a == [0, 0] {
            let difference = i32::from(u16::from_be_bytes(a)) - i32::from(u16::from_be_bytes(b));
            return Some(difference as u32);
        }
    }
    None
}

fn find_wide_unit(mem: &Mem, start: u32, target: u32, count: Option<usize>) -> Option<u32> {
    if count == Some(0) {
        return Some(0);
    }
    let mut units = wide_units(mem, start)?;
    if let Some(count) = count {
        units = units.get(..count)?;
    }
    for (index, &unit) in units.iter().enumerate() {
        let value = u32::from(u16::from_be_bytes(unit));
        if value == target {
            return Some(start + 2 * index as u32);
        }
        if count.is_none() && value == 0 {
            return Some(0);
        }
    }
    count.map(|_| 0)
}

fn mbtowc_noconv(mem: &mut Mem, out: u32, input: u32, len: usize) -> Option<u32> {
    if input == 0 {
        return Some(0);
    }
    if len == 0 {
        return Some(u32::MAX);
    }
    let byte = mem.ram(input, 1)?[0];
    if out != 0 {
        if !out.is_multiple_of(2) {
            return None;
        }
        mem.ram_mut(out, 2)?
            .copy_from_slice(&u16::from(byte).to_be_bytes());
    }
    Some(u32::from(byte != 0))
}

fn mbstowcs(mem: &mut Mem, out: u32, src: u32, limit: usize) -> Option<u32> {
    // E1 measures the input even for a null destination or a zero bound.
    if src == 0 {
        return None;
    }
    let len = mem.strnlen_ram(src, MAX_TEXT_SCAN + 1)?;
    if len > MAX_TEXT_SCAN {
        return None;
    }
    if out == 0 || limit == 0 {
        return Some(0);
    }
    if !out.is_multiple_of(2) {
        return None;
    }
    let count = len.min(limit);
    let out_len = 2 * (count + usize::from(len < limit));
    let callback = (count != 0).then_some((0x20, MBTOWC_NOCONV));
    let input = conversion_input(mem, (src, len + 1), (out, out_len), callback)?;
    let mut bytes = Vec::with_capacity(out_len);
    for &byte in &input[..count] {
        bytes.extend([0, byte]);
    }
    bytes.resize(out_len, 0);
    mem.ram_mut(out, out_len)?.copy_from_slice(&bytes);
    Some(count as u32)
}

fn wcstombs(mem: &mut Mem, out: u32, src: u32, limit: usize) -> Option<u32> {
    if out == 0 || src == 0 {
        return Some(0);
    }
    let probe = limit.min(MAX_TEXT_SCAN) + 1;
    let len = wide_length(mem, src, probe)?;
    if len > MAX_TEXT_SCAN && limit > MAX_TEXT_SCAN {
        return None;
    }
    let count = len.min(limit);
    // E1 checks for wide NUL before checking room for the next converted byte.
    let out_len = count + usize::from(len < probe);
    let callback = (len != 0).then_some((0x24, WCTOMB_NOCONV));
    let input = conversion_input(mem, (src, 2 * (count + 1)), (out, out_len), callback)?;
    if out_len != 0 {
        let mut bytes = Vec::with_capacity(out_len);
        bytes.extend(input.as_chunks::<2>().0[..count].iter().map(|unit| unit[1]));
        bytes.resize(out_len, 0);
        mem.ram_mut(out, out_len)?.copy_from_slice(&bytes);
    }
    Some(count as u32)
}

fn conversion_input(
    mem: &Mem,
    (src, src_len): (u32, usize),
    (out, out_len): (u32, usize),
    callback: Option<(u32, u32)>,
) -> Option<&[u8]> {
    let source = mem.ram(src, src_len)?;
    let output = if out_len == 0 {
        &[]
    } else {
        mem.ram(out, out_len)?
    };
    let overlaps = |bytes: &[u8]| {
        let start = bytes.as_ptr().addr();
        let dest = output.as_ptr().addr();
        out_len != 0 && start < dest + out_len && dest < start + bytes.len()
    };
    if overlaps(source) {
        return None;
    }
    if let Some((offset, builtin)) = callback {
        let pointer = mem.ram(LOCALE_TABLE, 4)?;
        let table = u32::from_be_bytes(pointer.try_into().ok()?);
        let slot = table.checked_add(offset)?;
        let selected = mem.ram(slot, 4)?;
        if slot & 3 != 0
            || selected != builtin.to_be_bytes()
            || overlaps(pointer)
            || overlaps(selected)
        {
            return None;
        }
    }
    Some(source)
}

fn atoi(mem: &mut Mem, address: u32) -> Option<u32> {
    if address == 0 {
        return None;
    }
    let locale = u32::from_be_bytes(mem.ram(LOCALE_TABLE, 4)?.try_into().ok()?);
    let tables = mem.ram(locale.checked_add(8)?, 8)?.as_chunks::<4>().0;
    let flags_at = u32::from_be_bytes(tables[0]);
    let upper_at = u32::from_be_bytes(tables[1]);
    if locale & 3 != 0 || flags_at & 1 != 0 {
        return None;
    }
    let flags = mem.ram(flags_at, 512)?.as_chunks::<2>().0;
    let upper = mem.ram(upper_at, 256)?;
    let class = |byte: u8| u16::from_be_bytes(flags[usize::from(byte)]);
    let mut text = mem
        .ram_to_bank_end(address)?
        .iter()
        .copied()
        .take(MAX_TEXT_SCAN);
    let mut byte = text.next()?;
    while byte != 0 && class(byte) & 0x100 != 0 {
        byte = text.next()?;
    }
    let negative = byte == b'-';
    if negative || byte == b'+' {
        byte = text.next()?;
    }
    let mut magnitude = 0u32;
    while byte != 0 {
        let kind = class(byte);
        if kind & 8 == 0 {
            // Other letter values selected as decimal digits by a custom
            // table use the guest's full radix state machine.
            if kind & 1 != 0 && i32::from(upper[usize::from(byte)]) - 0x37 < 10 {
                return None;
            }
            break;
        }
        if !byte.is_ascii_digit() {
            return None;
        }
        magnitude = magnitude
            .saturating_mul(10)
            .saturating_add(u32::from(byte - b'0'));
        byte = text.next()?;
    }
    let bound = 0x7fff_ffff + u32::from(negative);
    if magnitude > bound {
        mem.ram_mut(ERRNO, 4)?
            .copy_from_slice(&0x22u32.to_be_bytes());
        return Some(bound);
    }
    Some(if negative {
        magnitude.wrapping_neg()
    } else {
        magnitude
    })
}

#[cfg(test)]
mod tests {
    use super::RamLibc;
    use guest_mem::{Mem, NullMmio};

    const BASE: u32 = 0x8000_1000;
    const MIRROR: u32 = 0xc000_1000;

    fn regs(a: u32, b: u32, c: u32) -> [u32; 32] {
        let mut gprs = [0; 32];
        gprs[3..6].copy_from_slice(&[a, b, c]);
        gprs
    }

    #[test]
    fn writes_return_the_guest_destination_and_respect_aliases() {
        let mut mem = Mem::new(Box::new(NullMmio));
        mem.ram_mut(BASE, 8).unwrap().copy_from_slice(b"abcdefgh");
        let overlap = regs(MIRROR + 2, BASE, 4);
        assert_eq!(RamLibc::Memcpy.execute(&mut mem, &overlap), None);
        assert_eq!(mem.ram(BASE, 8).unwrap(), b"abcdefgh");
        assert_eq!(
            RamLibc::Memmove.execute(&mut mem, &overlap),
            Some(MIRROR + 2)
        );
        assert_eq!(mem.ram(BASE, 8).unwrap(), b"ababcdgh");
        assert_eq!(
            RamLibc::Memset.execute(&mut mem, &regs(MIRROR, 0x1234_1221, 2)),
            Some(MIRROR)
        );
        assert_eq!(mem.ram(BASE, 8).unwrap(), b"!!abcdgh");
        assert_eq!(
            RamLibc::Memcpy.execute(&mut mem, &regs(BASE + 6, BASE, 2)),
            Some(BASE + 6)
        );
        assert_eq!(mem.ram(BASE, 8).unwrap(), b"!!abcd!!");
    }

    #[test]
    fn returns_guest_width_lengths_and_signed_unsigned_byte_comparison() {
        let mut mem = Mem::new(Box::new(NullMmio));
        mem.ram_mut(BASE, 8)
            .unwrap()
            .copy_from_slice(&[0xff, 7, 0, 5, 0x01, 7, 0, 8]);
        assert_eq!(
            RamLibc::Strlen.execute(&mut mem, &regs(MIRROR, 0, 0)),
            Some(2)
        );
        assert_eq!(
            RamLibc::Strnlen.execute(&mut mem, &regs(MIRROR, 1, u32::MAX)),
            Some(1)
        );
        for (lhs, rhs, expected) in [
            (BASE, BASE + 4, 1u32),
            (BASE + 4, BASE, u32::MAX),
            (BASE, MIRROR, 0),
        ] {
            assert_eq!(
                RamLibc::Memcmp.execute(&mut mem, &regs(lhs, rhs, 4)),
                Some(expected)
            );
        }
    }

    #[test]
    fn strcmp_uses_unsigned_bytes_and_stops_at_nul_or_the_bank_end() {
        let mut mem = Mem::new(Box::new(NullMmio));
        mem.ram_mut(BASE, 8)
            .unwrap()
            .copy_from_slice(&[0xff, 0, 3, 4, 0x01, 0, 7, 8]);
        mem.write_u8(0x817f_ffff, 0xff).unwrap();
        for (lhs, rhs, expected) in [
            (MIRROR, BASE + 4, Some(254)),
            (BASE + 4, MIRROR, Some((-254i32) as u32)),
            (MIRROR + 1, BASE + 5, Some(0)),
            (0x817f_ffff, BASE + 4, Some(254)),
            (0x817f_ffff, 0xc17f_ffff, None),
            (0xcc00_0000, BASE, None),
        ] {
            assert_eq!(
                RamLibc::Strcmp.execute(&mut mem, &regs(lhs, rhs, 0)),
                expected
            );
        }
    }

    #[test]
    fn strncmp_accepts_an_exact_bank_end_and_declines_a_read_past_it() {
        const EDGE: u32 = 0x817f_ffff;
        const EDGE_MIRROR: u32 = EDGE | 0x4000_0000;
        let mut mem = Mem::new(Box::new(NullMmio));
        mem.write_u8(EDGE, 0xfe).unwrap();
        assert_eq!(
            RamLibc::Strncmp.execute(&mut mem, &regs(EDGE, EDGE_MIRROR, 1)),
            Some(0)
        );
        assert_eq!(
            RamLibc::Strncmp.execute(&mut mem, &regs(EDGE, EDGE_MIRROR, 2)),
            None
        );
    }

    #[test]
    fn append_range_checks_actual_writes_and_accepts_a_read_free_zero_bound() {
        let mut mem = Mem::new(Box::new(NullMmio));
        const END: u32 = 0x817f_ffff;
        mem.ram_mut(BASE, 8).unwrap().copy_from_slice(b"ab\0?c---");
        mem.write_u8(END, 0).unwrap();

        assert_eq!(
            RamLibc::Strcat.execute(&mut mem, &regs(BASE, MIRROR, 0)),
            None
        );
        assert_eq!(RamLibc::Strcat.execute(&mut mem, &regs(END, BASE, 0)), None);
        assert_eq!(mem.ram(BASE, 8).unwrap(), b"ab\0?c---");
        assert_eq!(mem.read_u8(END), Ok(0));
        assert_eq!(
            RamLibc::Strncat.execute(&mut mem, &regs(END, 0xcc00_0000, 0)),
            Some(END)
        );
        assert_eq!(
            RamLibc::Strncat.execute(&mut mem, &regs(MIRROR, BASE, 1)),
            Some(MIRROR)
        );
        assert_eq!(mem.ram(BASE, 8).unwrap(), b"aba\0c---");
    }

    #[test]
    fn sdk_string_operations_observe_ram_boundaries_and_physical_overlap() {
        let mut mem = Mem::new(Box::new(NullMmio));
        const END: u32 = 0x817f_ffff;
        mem.ram_mut(BASE, 8).unwrap().copy_from_slice(b"12a\0keep");
        mem.write_u8(END, 0xff).unwrap();
        assert_eq!(
            RamLibc::Strchr.execute(&mut mem, &regs(END, 0xff, 0)),
            Some(END)
        );
        assert_eq!(RamLibc::Strchr.execute(&mut mem, &regs(END, 0, 0)), None);
        assert_eq!(
            RamLibc::Strrchr.execute(&mut mem, &regs(END, 0xff, 0)),
            None
        );
        assert_eq!(
            RamLibc::Strncpy.execute(&mut mem, &regs(MIRROR, BASE + 2, 4)),
            None
        );
        assert_eq!(
            RamLibc::Strncpy.execute(&mut mem, &regs(END, BASE + 2, 4)),
            None
        );
        assert_eq!(mem.ram(BASE, 8).unwrap(), b"12a\0keep");
        assert_eq!(mem.read_u8(END), Ok(0xff));

        mem.write_u8(END - 1, 0xff).unwrap();
        mem.write_u8(END, 0).unwrap();
        assert_eq!(
            RamLibc::Strncpy.execute(&mut mem, &regs(MIRROR, END - 1, 4)),
            Some(MIRROR)
        );
        assert_eq!(mem.ram(BASE, 8).unwrap(), b"\xff\0\0\0keep");
    }

    #[test]
    fn declines_access_outside_ram_and_keeps_the_destination_intact() {
        let mut mem = Mem::new(Box::new(NullMmio));
        let mmio = 0xcc00_0000;
        mem.ram_mut(BASE, 4).unwrap().copy_from_slice(b"keep");
        assert_eq!(
            RamLibc::Memcpy.execute(&mut mem, &regs(BASE, mmio, 4)),
            None
        );
        assert_eq!(
            RamLibc::Memmove.execute(&mut mem, &regs(BASE, 0x817f_fffe, 4)),
            None
        );
        assert_eq!(RamLibc::Memset.execute(&mut mem, &regs(mmio, 255, 4)), None);
        for search in [RamLibc::Memchr, RamLibc::Memrchr] {
            assert_eq!(search.execute(&mut mem, &regs(mmio, 0, 1)), None);
            assert_eq!(search.execute(&mut mem, &regs(0xc17f_ffff, 0, 2)), None);
        }
        assert_eq!(
            RamLibc::Memcmp.execute(&mut mem, &regs(BASE, mmio, 4)),
            None
        );
        assert_eq!(RamLibc::Strlen.execute(&mut mem, &regs(mmio, 0, 0)), None);
        assert_eq!(
            RamLibc::Strnlen.execute(&mut mem, &regs(mmio, 0, 0)),
            Some(0)
        );
        assert_eq!(
            RamLibc::Memmove.execute(&mut mem, &regs(mmio, mmio, 0)),
            Some(mmio)
        );
        assert_eq!(
            RamLibc::Memcmp.execute(&mut mem, &regs(mmio, mmio, 0)),
            Some(0)
        );
        assert_eq!(mem.ram(BASE, 4).unwrap(), b"keep");
    }
}
