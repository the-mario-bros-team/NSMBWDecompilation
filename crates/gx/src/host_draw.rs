//! Submission of host-assembled geometry to the renderer's frame output.

use crate::host_mdl::{AuthoredPrimitives, VAT_BYTE_DEQUANT};
use crate::vertex::{texture_vat_fields, Cp, Layout};
use crate::{back::field_draws, be32, Cmd, Draw, Gpu, Output, Raster, Rect, Shading, Vertex, BOTH_FIELDS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostDrawError {
    VertexIndexOutOfBounds,
    FrameTooLarge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostInsertError {
    IncompleteFifo,
    Output(HostDrawError),
}

/// Reads the address and length of one top-level CALL_DL with NOP padding.
/// The caller still verifies the RAM payload and its command boundaries.
pub fn single_display_list_call(bytes: &[u8]) -> Option<(u32, usize)> {
    let (call, tail) = next_display_list_call(bytes)?;
    tail.iter().all(|&byte| byte == 0).then_some(call)
}

/// Reads an exact number of top-level CALL_DL commands in FIFO order.
/// Only NOP padding may appear between or around the calls.
pub fn display_list_calls(mut bytes: &[u8], count: usize) -> Option<Vec<(u32, usize)>> {
    if count == 0 || count > bytes.len() / 9 {
        return None;
    }
    let mut calls = Vec::with_capacity(count);
    for _ in 0..count {
        let (call, tail) = next_display_list_call(bytes)?;
        calls.push(call);
        bytes = tail;
    }
    bytes.iter().all(|&byte| byte == 0).then_some(calls)
}

fn next_display_list_call(bytes: &[u8]) -> Option<((u32, usize), &[u8])> {
    let start = bytes.iter().position(|&byte| byte != 0)?;
    let (call, tail) = bytes[start..].split_first_chunk::<9>()?;
    if call[0] != 0x40 {
        return None;
    }
    let size = be32(&call[5..]) as usize;
    (size != 0).then(|| ((be32(&call[1..]), size), tail))
}

/// A witnessed CALL_DL sequence with a restricted set of direct setup writes.
#[derive(Clone)]
pub struct DisplayListSequence {
    calls: Vec<(u32, usize)>,
    setup: Vec<u8>,
    setup_ends: Vec<usize>,
}

impl DisplayListSequence {
    /// Accepts NOPs, direct vertex formats and position matrices, BP depth and
    /// blend modes and BP masks. These writes only set decoder state.
    pub fn parse(mut bytes: &[u8], count: usize) -> Option<Self> {
        if count == 0 || count > bytes.len() / 9 {
            return None;
        }
        let mut sequence = Self {
            calls: Vec::with_capacity(count),
            setup: Vec::new(),
            setup_ends: Vec::with_capacity(count),
        };
        while let Some((&op, rest)) = bytes.split_first() {
            if op == 0 {
                bytes = rest;
            } else if op == 0x40 {
                if sequence.calls.len() == count {
                    return None;
                }
                let (call, tail) = next_display_list_call(bytes)?;
                sequence.calls.push(call);
                sequence.setup_ends.push(sequence.setup.len());
                bytes = tail;
            } else {
                let (packet, tail) = split_setup_packet(bytes)?;
                sequence.setup.extend_from_slice(packet);
                bytes = tail;
            }
        }
        (sequence.calls.len() == count).then_some(sequence)
    }

    pub fn calls(&self) -> &[(u32, usize)] {
        &self.calls
    }

    pub(crate) fn replacement_setup(
        &self,
        cp: &Cp,
        spans: &[&[u8]],
        authored: &[AuthoredPrimitives],
        host_indices: usize,
    ) -> Option<Vec<u8>> {
        if self.calls.len() != spans.len() {
            return None;
        }
        let mut cp = cp.clone();
        let mut retained = Vec::with_capacity(self.setup.len());
        let mut start = 0;
        let mut packets = Vec::new();
        for ((&end, &(_, size)), &span) in self.setup_ends.iter().zip(&self.calls).zip(spans) {
            if size != span.len() {
                return None;
            }
            retain_setup(&mut cp, &self.setup[start..end], &mut retained)?;
            if !scan_triangle_span(&cp, span, true, |packet| packets.push(packet)) {
                let before = retained.len();
                retain_setup(&mut cp, span, &mut retained)?;
                if retained.len() == before {
                    return None;
                }
            }
            start = end;
        }
        if packets.is_empty() {
            return None;
        }
        if packets.iter().any(|packet| packet.bytes[0] == 0x98)
            || authored.iter().any(AuthoredPrimitives::has_color1)
        {
            match_authored_primitives(&packets, authored, host_indices)?;
        }
        retained.extend_from_slice(&self.setup[start..]);
        Some(retained)
    }
}

fn retain_setup(cp: &mut Cp, mut bytes: &[u8], retained: &mut Vec<u8>) -> Option<()> {
    while let Some((&op, rest)) = bytes.split_first() {
        if op == 0 {
            bytes = rest;
            continue;
        }
        let (packet, tail) = split_setup_packet(bytes)?;
        if op == 0x08 {
            cp.load(packet[1], be32(&packet[2..]));
        }
        retained.extend_from_slice(packet);
        bytes = tail;
    }
    Some(())
}

fn split_setup_packet(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let len = match *bytes.first()? {
        0x08 if matches!(*bytes.get(1)?, 0x50 | 0x60 | 0x70..=0x77 | 0x80..=0x87 | 0x90..=0x97) => {
            6
        }
        0x10 => {
            let header = be32(bytes.get(1..5)?);
            let words = ((header >> 16) & 0xf) + 1;
            if header != 0x1008 && (header >> 20 != 0 || (header & 0xffff) + words > 0x100) {
                return None;
            }
            5 + 4 * words as usize
        }
        0x61 if matches!(*bytes.get(1)?, 0x40 | 0x41 | 0xfe) => 5,
        _ => return None,
    };
    bytes.split_at_checked(len)
}

impl Gpu {
    /// Checks a raw span against the live CP state without consuming it.
    /// Only complete triangle-list packets and NOP padding are eligible.
    pub(crate) fn accepts_triangle_replacement(&self, bytes: &[u8]) -> bool {
        self.permits_model_replacement() && scan_triangle_span(&self.cp, bytes, false, |_| {})
    }

    pub(crate) fn accepts_picture_replacement(&self, bytes: &[u8]) -> bool {
        let vat = [self.cp.vat_a[0], self.cp.vat_b[0], self.cp.vat_c[0]];
        // Require literal XYZ f32 and RGBA8, with an optional literal ST0 f32.
        // In particular, none of the facepoints can read indexed RAM arrays.
        if !self.permits_model_replacement()
            || self.cp.vcd_lo != (1 << 9) | (1 << 13)
            || vat[0] & (0x1ff | (0xf << 13)) != 9 | (11 << 13)
            || !matches!(self.cp.vcd_hi, 0 | 1)
            || (self.cp.vcd_hi == 1 && texture_vat_fields(vat)[0] != 9)
        {
            return false;
        }
        let mut packets = 0;
        let mut matches_picture = false;
        scan_triangle_span(&self.cp, bytes, false, |packet| {
            packets += 1;
            matches_picture = packet.bytes[0] == 0x90
                && packet.triangles == 2
                && bytes.len() == packet.bytes.len().next_multiple_of(32);
        }) && packets == 1
            && matches_picture
    }

    pub(crate) fn permits_model_replacement(&self) -> bool {
        self.pending.is_empty() && !self.drop_draws
    }

    pub(crate) fn submit_host_draws(&mut self, mut draws: Output) -> Result<(), HostInsertError> {
        if !self.pending.is_empty() {
            return Err(HostInsertError::IncompleteFifo);
        }
        if draws.cmds.is_empty() {
            return Ok(());
        }
        if self.field_mask != BOTH_FIELDS {
            draws.cmds = draws
                .cmds
                .into_iter()
                .flat_map(|command| {
                    let Cmd::Draw(draw) = command else {
                        unreachable!("host draw packet contains a non-draw command");
                    };
                    field_draws(draw, self.field_mask)
                })
                .collect();
        }
        self.flush_back();
        self.sink
            .append_host_draws(draws)
            .map_err(HostInsertError::Output)
    }
}

struct TrianglePacket<'a> {
    bytes: &'a [u8],
    vcd_lo: u32,
    vcd_hi: u32,
    vat: [u32; 3],
    triangles: usize,
}

fn scan_triangle_span<'a>(
    cp: &Cp,
    mut bytes: &'a [u8],
    allow_strip: bool,
    mut visit: impl FnMut(TrianglePacket<'a>),
) -> bool {
    if cp.vcd_lo & (3 << 9) == 0 {
        return false;
    }
    let mut has_draw = false;
    while let Some((&op, tail)) = bytes.split_first() {
        if op == 0 {
            bytes = tail;
            continue;
        }
        let strip = allow_strip && op == 0x98;
        if !strip && !(0x90..=0x97).contains(&op) {
            return false;
        }
        let Some((count, vertices)) = tail.split_first_chunk::<2>() else {
            return false;
        };
        let count = usize::from(u16::from_be_bytes(*count));
        if count < 3 || (!strip && !count.is_multiple_of(3)) {
            return false;
        }
        let vat = usize::from(op & 7);
        let layout = Layout::new(cp, vat);
        if layout.size == 0 {
            return false;
        }
        let len = count * layout.size;
        let Some(rest) = vertices.get(len..) else {
            return false;
        };
        visit(TrianglePacket {
            bytes: &bytes[..len + 3],
            vcd_lo: cp.vcd_lo,
            vcd_hi: cp.vcd_hi,
            vat: [cp.vat_a[vat], cp.vat_b[vat], cp.vat_c[vat]],
            triangles: if strip { count - 2 } else { count / 3 },
        });
        bytes = rest;
        has_draw = true;
    }
    has_draw
}

fn match_authored_primitives(
    packets: &[TrianglePacket<'_>],
    authored: &[AuthoredPrimitives],
    host_indices: usize,
) -> Option<()> {
    let mut guest = packets.iter();
    let mut triangles = 0usize;
    for source in authored {
        let mut expected = source.bytes.as_ref();
        let mut vat_mask = 0x1ff | (u32::from(source.requires_byte_dequant) * VAT_BYTE_DEQUANT);
        for (descriptor, format) in [(13, 13), (15, 17)] {
            if source.vcd_lo & (3 << descriptor) != 0 {
                vat_mask |= 0xf << format;
            }
        }
        let tex_vat = texture_vat_fields(source.vat);
        while let Some(start) = expected.iter().position(|&byte| byte != 0) {
            let packet = guest.next()?;
            if packet.vcd_lo != source.vcd_lo
                || packet.vcd_hi != source.vcd_hi
                || (packet.vat[0] ^ source.vat[0]) & vat_mask != 0
                || tex_vat
                    .into_iter()
                    .zip(texture_vat_fields(packet.vat))
                    .enumerate()
                    .any(|(i, (expected, live))| {
                        source.vcd_hi & (3 << (2 * i)) != 0 && expected != live
                    })
            {
                return None;
            }
            // Both the indexed format and exact facepoint bytes are checked.
            // Independent NOP padding is allowed at packet boundaries.
            expected = expected[start..].strip_prefix(packet.bytes)?;
            triangles = triangles.checked_add(packet.triangles)?;
        }
    }
    (guest.next().is_none() && triangles.checked_mul(3)? == host_indices).then_some(())
}

impl Output {
    /// Appends one draw of indexed, clip-space triangles to a completed GX frame.
    /// Indices are relative to `vertices`. The caller supplies material state
    /// with texture IDs already known to the renderer. Host draws have no
    /// guest transform history, so frame interpolation leaves them in place.
    /// An empty triangle list is a no-op.
    pub fn append_host_triangles(
        &mut self,
        vertices: &[Vertex],
        triangles: &[[u32; 3]],
        shading: Shading,
        raster: Raster,
        scissor: Rect,
    ) -> Result<(), HostDrawError> {
        if triangles.is_empty() {
            return Ok(());
        }
        let overflow = HostDrawError::FrameTooLarge;
        let base = u32::try_from(self.vertices.len()).map_err(|_| overflow)?;
        let vertex_count = u32::try_from(vertices.len()).map_err(|_| overflow)?;
        let first = u32::try_from(self.indices.len()).map_err(|_| overflow)?;
        let count = u32::try_from(triangles.len())
            .ok()
            .and_then(|n| n.checked_mul(3))
            .ok_or(overflow)?;
        base.checked_add(vertex_count).ok_or(overflow)?;
        first.checked_add(count).ok_or(overflow)?;
        let shading_index = u32::try_from(self.shadings.len()).map_err(|_| overflow)?;
        let draw_ops = self.draw_ops.checked_add(1).ok_or(overflow)?;
        if triangles
            .iter()
            .flatten()
            .any(|&index| index >= vertex_count)
        {
            return Err(HostDrawError::VertexIndexOutOfBounds);
        }

        self.vertices.extend_from_slice(vertices);
        self.indices
            .extend(triangles.iter().flatten().map(|&index| base + index));
        self.shadings.push(shading);
        self.cmds.push(Cmd::Draw(Draw {
            first,
            count,
            shading: shading_index,
            raster,
            scissor,
            pulled: false,
            field_row: false,
        }));
        self.draw_ops = draw_ops;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        display_list_calls, single_display_list_call, AuthoredPrimitives, Cp, DisplayListSequence,
    };
    use crate::{Cmd, Draw, Output, Raster, Rect, Shading, Vertex, SHADING_WORDS};

    #[test]
    fn display_list_span_requires_one_complete_call() {
        let mut span = [0; 32];
        let raw = [0x40, 0x80, 0, 0x50, 0, 0, 0, 0, 64];
        span[2..11].copy_from_slice(&raw);
        assert_eq!(single_display_list_call(&span), Some((0x8000_5000, 64)));
        assert_eq!(single_display_list_call(&span[..10]), None);
        span[10] = 0;
        assert_eq!(single_display_list_call(&span), None);
        span[10] = 64;
        span[11..20].copy_from_slice(&raw);
        assert_eq!(single_display_list_call(&span), None);
    }

    #[test]
    fn display_list_sequence_requires_exact_count_and_only_nop_padding() {
        let mut span = [0; 32];
        span[2..11].copy_from_slice(&[0x40, 0x80, 0, 0x50, 0, 0, 0, 0, 64]);
        span[15..24].copy_from_slice(&[0x40, 0xc0, 0, 0x60, 0, 0, 0, 0, 32]);
        assert_eq!(
            display_list_calls(&span, 2).as_deref(),
            Some(&[(0x8000_5000, 64), (0xc000_6000, 32)][..])
        );
        for count in [0, 1, 3, usize::MAX] {
            assert_eq!(display_list_calls(&span, count), None);
        }
        assert_eq!(display_list_calls(&span[..23], 2), None);
        span[11] = 0x61;
        assert_eq!(display_list_calls(&span, 2), None);
    }

    #[test]
    fn display_list_setup_accepts_only_direct_state() {
        let call = [0x40, 0x80, 0, 0x50, 0, 0, 0, 0, 64];
        let setup: &[&[u8]] = &[
            &[0x08, 0x50, 0, 0, 2, 0],
            &[0x10, 0, 0, 0, 4, 0x3f, 0x80, 0, 0],
            &[0x61, 0xfe, 0, 0, 0xff],
        ];
        let bytes = [setup[0], &call, setup[1], &call, setup[2]].concat();
        let sequence = DisplayListSequence::parse(&bytes, 2).unwrap();
        assert_eq!(sequence.calls(), &[(0x8000_5000, 64); 2]);
        assert_eq!(sequence.setup, setup.concat());
        for packet in [
            &[0x61, 0x47, 0, 0, 1][..],                     // PE token
            &[0x61, 0x52, 0, 0, 1],                         // EFB copy
            &[0x61, 0x65, 0, 0, 1],                         // TLUT load
            &[0x20, 0, 0, 0, 0],                            // indexed XF load
            &[0x10, 0, 1, 0, 0xff, 0, 0, 0, 0, 0, 0, 0, 0], // crosses position matrix RAM
            &[0x08, 0x70, 0, 0, 0],                         // incomplete CP write
        ] {
            assert!(DisplayListSequence::parse(&[&bytes, packet].concat(), 2).is_none());
        }
    }

    #[test]
    fn preprimitive_lists_require_at_least_one_bounded_draw_list() {
        let setup: &[u8] = &[0x08, 0x50, 0, 0, 2, 0, 0x08, 0x70, 0, 0, 0, 9];
        let mut draw = vec![0x90, 0, 3];
        draw.resize(39, 0);
        let check = |spans: &[&[u8]]| {
            let mut fifo = Vec::new();
            for (i, span) in spans.iter().enumerate() {
                fifo.push(0x40);
                fifo.extend((0x8000_5000 + 64 * i as u32).to_be_bytes());
                fifo.extend((span.len() as u32).to_be_bytes());
            }
            DisplayListSequence::parse(&fifo, spans.len())
                .unwrap()
                .replacement_setup(&Cp::default(), spans, &[], 0)
        };
        assert_eq!(check(&[setup, &draw]), Some(setup.to_vec()));
        assert_eq!(check(&[setup]), None);
        assert_eq!(check(&[&setup[..5], &setup[5..], &draw]), None);
        assert_eq!(check(&[setup, &[0, 0], &draw]), None);
        assert_eq!(check(&[&[setup, &draw].concat()]), None);
    }

    #[test]
    fn staged_strips_require_authored_packets_format_and_triangle_count() {
        let strip = [0x98, 0, 4, 0, 0, 1, 1, 2, 2, 3, 3];
        let list = [0x90, 0, 3, 0, 1, 1, 1, 2, 3];
        let authored = [AuthoredPrimitives {
            bytes: [&strip[..], &list].concat().into(),
            vcd_lo: 0x400,
            vcd_hi: 2,
            vat: [9 | (9 << 21), 0, 0],
            requires_byte_dequant: false,
        }];
        let mut format = Cp::default();
        format.load(0x50, 0x400);
        format.load(0x60, 2);
        format.load(0x70, 9 | (9 << 21));
        let check = |spans: &[&[u8]], cp: &Cp, count| {
            let mut fifo = Vec::new();
            for span in spans {
                fifo.extend([0x40, 0x80, 0, 0x50, 0]);
                fifo.extend((span.len() as u32).to_be_bytes());
            }
            DisplayListSequence::parse(&fifo, spans.len())
                .unwrap()
                .replacement_setup(cp, spans, &authored, count)
        };
        assert_eq!(check(&[&strip, &list], &format, 9), Some(Vec::new()));
        assert_eq!(check(&[&strip, &list], &format, 6), None);
        assert_eq!(check(&[&list, &strip], &format, 9), None);
        assert_eq!(check(&[&strip], &format, 6), None);
        assert_eq!(
            check(&[&strip[..10], &strip[10..], &list], &format, 9),
            None
        );
        assert_eq!(check(&[&[0x98, 0, 2, 0, 0, 1, 1]], &format, 0), None);
        let mut same_stride = format.clone();
        same_stride.load(0x50, 0x600);
        same_stride.load(0x60, 0);
        assert_eq!(check(&[&strip, &list], &same_stride, 9), None);
        let mut unsupported = strip;
        unsupported[0] = 0x99;
        assert_eq!(check(&[&unsupported, &list], &format, 9), None);
    }

    #[test]
    fn native_draw_appends_rebased_triangle_lists() {
        let mut output = Output::default();
        let vertices = [
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
        ]
        .map(|pos| Vertex {
            pos,
            ..Vertex::default()
        });
        let raster = Raster {
            blend: 8,
            zmode: 0,
            cull: 0,
            efb_alpha: false,
        };
        let scissor = Rect {
            x: 0,
            y: 0,
            w: 320,
            h: 240,
        };
        let shading = Shading([0; SHADING_WORDS]);

        output
            .append_host_triangles(&vertices, &[[0, 1, 2]], shading, raster, scissor)
            .unwrap();
        output
            .append_host_triangles(&vertices, &[[2, 1, 0]], shading, raster, scissor)
            .unwrap();
        assert_eq!(output.indices, [0, 1, 2, 5, 4, 3]);
        assert_eq!(output.vertices, vertices.repeat(2));
        assert_eq!(output.draw_ops, 2);
        assert!(output.records.is_empty());
        assert!(matches!(
            output.cmds[0],
            Cmd::Draw(Draw {
                first: 0,
                count: 3,
                shading: 0,
                pulled: false,
                ..
            })
        ));
        let Cmd::Draw(draw) = output.cmds[1] else {
            panic!("expected a draw command")
        };
        assert_eq!((draw.first, draw.count, draw.shading), (3, 3, 1));
        assert_eq!((draw.raster, draw.scissor), (raster, scissor));
    }

    #[test]
    fn invalid_host_indices_leave_frame_unchanged() {
        let mut output = Output::default();
        let before = output.digest();
        let vertices = [Vertex::default(); 3];
        let raster = Raster {
            blend: 0,
            zmode: 0,
            cull: 0,
            efb_alpha: false,
        };
        let shading = Shading([0; SHADING_WORDS]);
        let scissor = Rect::default();
        assert!(output
            .append_host_triangles(&vertices, &[[0, 1, 2], [0, 1, 3]], shading, raster, scissor)
            .is_err());
        output
            .append_host_triangles(&vertices, &[], shading, raster, scissor)
            .unwrap();
        assert_eq!(output.digest(), before);
        assert_eq!(output.draw_ops, 0);
    }

    #[test]
    fn native_triangle_matches_gx_decoder_output() {
        use crate::{Gpu, NO_TEXTURE};
        use guest_mem::{Mem, NullMmio};

        let mem = Mem::new(Box::new(NullMmio));
        let mut gpu = Gpu::default();
        let mut fifo = vec![0x08, 0x50, 0, 0, 0x02, 0x00, 0x08, 0x70, 0, 0, 0, 0x08];
        fifo.extend([0x90, 0, 3]); // One triangle with XY float positions.
        for (x, y) in [(0.0f32, 0.0f32), (1.0, 0.0), (0.0, 1.0)] {
            fifo.extend(x.to_be_bytes());
            fifo.extend(y.to_be_bytes());
        }
        gpu.feed(&fifo, &mem, &mut Vec::new());
        let decoded = gpu.take_output();
        let [Cmd::Draw(draw)] = decoded.cmds.as_slice() else {
            panic!("expected one decoded draw")
        };
        let shading = decoded.shadings[draw.shading as usize];
        assert_eq!(shading.0[crate::sh::TEX], NO_TEXTURE);
        let mut native = Output::default();
        native
            .append_host_triangles(
                &decoded.vertices,
                &[[0, 1, 2]],
                shading,
                draw.raster,
                draw.scissor,
            )
            .unwrap();
        assert_eq!(native.digest(), decoded.digest());
    }
}
