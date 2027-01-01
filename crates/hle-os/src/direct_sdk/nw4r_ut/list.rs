//! Checked E1 `nw4r::ut::List` and `nw4r::ut::LinkListImpl` blocks (0x8022_8dd0..0x8022_91bc).
use super::super::transport::half;
use super::super::{branch, store, word, Cpu, Mem};
use super::{half_after, word_after};

pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    m.ram(list, 12)?;
    m.write_u32(list, 0).unwrap();
    m.write_u32(list.wrapping_add(4), 0).unwrap();
    m.write_u16(list.wrapping_add(8), 0).unwrap();
    m.write_u16(list.wrapping_add(10), c.gpr[4] as u16).unwrap();
    c.gpr[0] = 0;
    Some(c.lr & !3)
}

pub(super) fn append_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = word(m, c.gpr[3])?;
    c.gpr[0] = head;
    branch(c, (head as i32).cmp(&0), head != 0, 0x8022_8e28, 12)
}

pub(super) fn append_empty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let obj = c.gpr[4];
    m.ram(list, 12)?;
    let off = u32::from(half(m, list.wrapping_add(10))?);
    let node = obj.wrapping_add(off);
    m.ram(node, 8)?;
    m.write_u32(node.wrapping_add(4), 0).unwrap();
    m.write_u32(node, 0).unwrap();
    let count = u32::from(half(m, list.wrapping_add(8)).unwrap());
    let next = count.wrapping_add(1);
    m.write_u32(list, obj).unwrap();
    m.write_u32(list.wrapping_add(4), obj).unwrap();
    m.write_u16(list.wrapping_add(8), next as u16).unwrap();
    c.gpr[5] = count;
    c.gpr[0] = next;
    Some(c.lr & !3)
}

pub(super) fn append_nonempty(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let obj = c.gpr[4];
    m.ram(list.wrapping_add(4), 8)?;
    let off1 = u32::from(half(m, list.wrapping_add(10))?);
    let tail1 = word(m, list.wrapping_add(4))?;
    let node = off1.wrapping_add(obj);
    m.ram(node, 8)?;
    let w1 = tail1.to_be_bytes();
    let w2 = 0u32.to_be_bytes();
    let writes = [(node, &w1[..]), (node.wrapping_add(4), &w2[..])];
    let tail2 = word_after(m, list.wrapping_add(4), &writes)?;
    let off2 = u32::from(half_after(m, list.wrapping_add(10), &writes)?);
    let tail_next = tail2.wrapping_add(off2).wrapping_add(4);
    m.ram(tail_next, 4)?;
    m.write_u32(node, tail1).unwrap();
    m.write_u32(node.wrapping_add(4), 0).unwrap();
    m.write_u32(tail_next, obj).unwrap();
    let count = u32::from(half(m, list.wrapping_add(8)).unwrap());
    let next = count.wrapping_add(1);
    m.write_u32(list.wrapping_add(4), obj).unwrap();
    m.write_u16(list.wrapping_add(8), next as u16).unwrap();
    c.gpr[6] = node;
    c.gpr[5] = count;
    c.gpr[0] = next;
    Some(c.lr & !3)
}

pub(super) fn remove_prev_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = u32::from(half(m, c.gpr[3].wrapping_add(10))?);
    let node = c.gpr[4].wrapping_add(off);
    let prev = word(m, node)?;
    c.gpr[0] = off;
    c.gpr[6] = node;
    c.gpr[4] = prev;
    branch(c, (prev as i32).cmp(&0), prev != 0, 0x8022_8fa0, 20)
}

pub(super) fn remove_set_first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[6].wrapping_add(4))?;
    store(m, c.gpr[3], next)?;
    c.gpr[0] = next;
    Some(0x8022_8fac)
}

pub(super) fn remove_next_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[6].wrapping_add(4))?;
    c.gpr[5] = next;
    branch(c, (next as i32).cmp(&0), next != 0, 0x8022_8fc4, 12)
}

pub(super) fn remove_set_last(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prev = word(m, c.gpr[6])?;
    store(m, c.gpr[3].wrapping_add(4), prev)?;
    c.gpr[0] = prev;
    Some(0x8022_8fd0)
}

pub(super) fn remove_finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[6];
    let count_addr = c.gpr[3].wrapping_add(8);
    m.ram(node, 8)?;
    m.ram(count_addr, 2)?;
    m.write_u32(node, 0).unwrap();
    m.write_u32(node.wrapping_add(4), 0).unwrap();
    let count = u32::from(half(m, count_addr).unwrap());
    let next = count.wrapping_sub(1);
    m.write_u16(count_addr, next as u16).unwrap();
    c.gpr[4] = count;
    c.gpr[0] = next;
    Some(c.lr & !3)
}

pub(super) fn get_first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3])?;
    Some(c.lr & !3)
}

pub(super) fn get_next(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = u32::from(half(m, c.gpr[3].wrapping_add(10))?);
    let next = word(m, c.gpr[4].wrapping_add(off).wrapping_add(4))?;
    c.gpr[0] = off;
    c.gpr[3] = next;
    Some(c.lr & !3)
}

pub(super) fn link_erase_range_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let cur = word(m, c.gpr[4])?;
    let end = word(m, cur)?;
    c.gpr[6] = cur;
    c.gpr[0] = 0;
    c.gpr[5] = end;
    Some(0x8022_90f8)
}

pub(super) fn link_erase_range_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let node = c.gpr[6];
    let clear = c.gpr[0];
    m.ram(node, 8)?;
    let next = word(m, node)?;
    let prev = word(m, node.wrapping_add(4))?;
    m.ram(next.wrapping_add(4), 4)?;
    m.ram(prev, 4)?;
    m.ram(list, 4)?;
    m.write_u32(next.wrapping_add(4), prev).unwrap();
    m.write_u32(prev, next).unwrap();
    let count = word(m, list).unwrap().wrapping_sub(1);
    m.write_u32(list, count).unwrap();
    m.write_u32(node, clear).unwrap();
    m.write_u32(node.wrapping_add(4), clear).unwrap();
    c.gpr[7] = next;
    c.gpr[4] = count;
    c.gpr[6] = next;
    branch(c, next.cmp(&c.gpr[5]), next != c.gpr[5], 0x8022_90d0, 48)
}

pub(super) fn link_erase_range_test(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (cur, end) = (c.gpr[6], c.gpr[5]);
    branch(c, cur.cmp(&end), cur != end, 0x8022_90d0, 8)
}

pub(super) fn link_erase_range_ret(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[5];
    Some(c.lr & !3)
}

pub(super) fn link_insert(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let pos = c.gpr[4];
    let node = c.gpr[5];
    let next = word(m, pos)?;
    let prev = word(m, next.wrapping_add(4))?;
    m.ram(node, 8)?;
    m.ram(next.wrapping_add(4), 4)?;
    m.ram(prev, 4)?;
    m.ram(list, 4)?;
    m.write_u32(node.wrapping_add(4), prev).unwrap();
    m.write_u32(node, next).unwrap();
    m.write_u32(next.wrapping_add(4), node).unwrap();
    m.write_u32(prev, node).unwrap();
    let count = word(m, list).unwrap();
    let inc = count.wrapping_add(1);
    m.write_u32(list, inc).unwrap();
    c.gpr[6] = prev;
    c.gpr[4] = count;
    c.gpr[0] = inc;
    c.gpr[3] = node;
    Some(c.lr & !3)
}

pub(super) fn link_erase_node(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let list = c.gpr[3];
    let node = c.gpr[4];
    m.ram(node, 8)?;
    let next = word(m, node)?;
    let prev = word(m, node.wrapping_add(4))?;
    m.ram(next.wrapping_add(4), 4)?;
    m.ram(prev, 4)?;
    m.ram(list, 4)?;
    m.write_u32(next.wrapping_add(4), prev).unwrap();
    m.write_u32(prev, next).unwrap();
    let count = word(m, list).unwrap().wrapping_sub(1);
    m.write_u32(list, count).unwrap();
    m.write_u32(node, 0).unwrap();
    m.write_u32(node.wrapping_add(4), 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[6] = next;
    c.gpr[5] = count;
    c.gpr[3] = next;
    Some(c.lr & !3)
}
