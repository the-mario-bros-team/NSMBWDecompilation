//! GX features end to end: hand-built command streams go through `gx::Gpu`
//! and a headless `Renderer`, and the EFB is read back the way a CPU peek
//! sees it. With no explicit renderer, Vulkan tests skip when no device is
//! available.
//!
//! Set `NSMBW_TEST_RENDERER` to `vulkan`, `d3d11`, or `d3d12` (Direct3D
//! requires Windows) to require that backend to initialize successfully.
//! `vulkan-compat`, `d3d11-compat`, and `d3d12-compat` force the compatibility paths.

use guest_mem::{Mem, NullMmio};
use gx::Gpu;
use render::{Backend, Options};

#[path = "../../hw/tests/support/host_picture.rs"]
mod host_picture;
use host_picture::{modulate_picture_sections, picture_archive, rlyt_sections};

type Renderer = Box<dyn Backend>;

fn headless(opts: Options) -> render::Res<Renderer> {
    let api = match std::env::var("NSMBW_TEST_RENDERER") {
        Err(std::env::VarError::NotPresent) => {
            return vk_render::Renderer::headless(opts).map(|r| Box::new(r) as Renderer);
        }
        value => value.expect("NSMBW_TEST_RENDERER must be UTF-8"),
    };
    let result = match api.as_str() {
        "vulkan" => vk_render::Renderer::headless(opts).map(|r| Box::new(r) as Renderer),
        "vulkan-compat" => {
            vk_render::set_compat(vk_render::Compat::On);
            vk_render::Renderer::headless(opts).map(|r| Box::new(r) as Renderer)
        }
        #[cfg(windows)]
        "d3d12" => d3d_render::d3d12::Renderer::headless(opts).map(|r| Box::new(r) as Renderer),
        #[cfg(windows)]
        "d3d11" => d3d_render::d3d11::Renderer::headless(opts).map(|r| Box::new(r) as Renderer),
        #[cfg(windows)]
        "d3d11-compat" => d3d_render::d3d11::Renderer::headless_with_shader_logic(opts)
            .map(|r| Box::new(r) as Renderer),
        #[cfg(windows)]
        "d3d12-compat" => d3d_render::d3d12::Renderer::headless_with_shader_logic(opts)
            .map(|r| Box::new(r) as Renderer),
        _ => panic!("unsupported NSMBW_TEST_RENDERER={api}"),
    };
    Ok(result.unwrap_or_else(|error| panic!("cannot initialize {api}: {error}")))
}

const TEX0: u32 = 0x1000;
const TEX1: u32 = 0x2000;

struct Stream(Vec<u8>);

impl Stream {
    fn cp(&mut self, reg: u8, v: u32) -> &mut Self {
        self.0.extend([0x08, reg]);
        self.0.extend(v.to_be_bytes());
        self
    }
    fn xf(&mut self, addr: u16, vals: &[u32]) -> &mut Self {
        self.0.push(0x10);
        self.0
            .extend(((vals.len() as u32 - 1) << 16 | u32::from(addr)).to_be_bytes());
        for v in vals {
            self.0.extend(v.to_be_bytes());
        }
        self
    }
    fn bp(&mut self, reg: u8, v: u32) -> &mut Self {
        self.0.push(0x61);
        self.0
            .extend((u32::from(reg) << 24 | (v & 0xFF_FFFF)).to_be_bytes());
        self
    }
    /// A quad over EFB pixels (x0, y0)..(x1, y1) at depth `z` (0..1).
    fn quad(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, z: f32, rgba: [u8; 4]) -> &mut Self {
        self.0.extend([0x80, 0x00, 0x04]);
        for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
            for c in [x, y, z] {
                self.0.extend(c.to_be_bytes());
            }
            self.0.extend(rgba);
        }
        self
    }
}

/// One colour channel from the vertex, one TEV stage passing it through,
/// an orthographic projection mapping EFB pixels 1:1, alpha test off,
/// colour and alpha writes on, an EFB with alpha.
fn setup() -> Stream {
    let mut s = Stream(Vec::new());
    // VCD: position and colour 0 direct; VAT 0: XYZ f32, RGBA8888.
    s.cp(0x50, (1 << 9) | (1 << 13))
        .cp(0x70, 1 | (4 << 1) | (5 << 14));
    let one = 1.0f32.to_bits();
    s.xf(0, &[one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0]);
    // Viewport (wd, ht, zrange, xorig, yorig, farz) and projection.
    let f = |v: f32| v.to_bits();
    s.xf(
        0x101A,
        &[
            f(320.0),
            f(264.0),
            f(16_777_216.0),
            f(320.0 + 342.0),
            f(264.0 + 342.0),
            0,
        ],
    );
    s.xf(
        0x1020,
        &[
            f(1.0 / 320.0),
            f(-1.0),
            f(1.0 / 264.0),
            f(-1.0),
            f(1.0),
            0,
            1,
        ],
    );
    s.xf(0x1009, &[1]).xf(0x100E, &[1]).xf(0x1010, &[1]);
    s.bp(0x59, 171 | (171 << 10));
    s.bp(0x20, 342 | (342 << 12))
        .bp(0x21, (527 + 342) | ((639 + 342) << 12));
    s.bp(0x00, 1 << 4); // one colour channel, one TEV stage
    s.bp(0x28, 0);
    s.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 10 | (1 << 19)); // colour = rasterised colour
    s.bp(
        0xC1,
        (7 << 13) | (7 << 10) | (7 << 7) | (5 << 4) | (1 << 19),
    ); // alpha = rasterised alpha
    s.bp(0xF6, 4).bp(0xF7, 14); // identity swap table
    s.bp(0xF3, (7 << 16) | (7 << 19)); // alpha test: always
    s.bp(0x41, 0x18).bp(0x40, 0).bp(0x43, 1);
    // Fog, destination alpha, Z texture, indirect: off (cases share the GPU state).
    s.bp(0xF1, 0)
        .bp(0x42, 0)
        .bp(0xF5, 0)
        .bp(0x10, 0)
        .bp(0xE8, 0);
    s
}

/// An 8x8 texture in map `map` (RAM `addr`, format `fmt`) addressed by
/// texcoord 0, generated from the position as (x / 64, y / 64).
fn texture(s: &mut Stream, map: u8, addr: u32, fmt: u32) {
    s.bp(0x80 + map, 0).bp(0x84 + map, 0);
    s.bp(0x88 + map, 7 | (7 << 10) | (fmt << 20))
        .bp(0x94 + map, addr >> 5);
    s.bp(0x30, 7).bp(0x31, 7);
}

fn texgen(s: &mut Stream) {
    let f = |v: f32| v.to_bits();
    // Texture matrix at row 30 (XF words 120..): s = x / 64, t = y / 64.
    s.xf(120, &[f(1.0 / 64.0), 0, 0, 0, 0, f(1.0 / 64.0), 0, 0]);
    s.xf(0x1018, &[30 << 6]).xf(0x103F, &[1]).xf(0x1040, &[0]);
}

struct Rig {
    mem: Mem,
    gpu: Gpu,
    r: Renderer,
}

fn rig() -> Option<Rig> {
    match headless(Options {
        scale: 2.0,
        ..Default::default()
    }) {
        Ok(r) => Some(Rig {
            mem: Mem::new(Box::new(NullMmio)),
            gpu: Gpu::default(),
            r,
        }),
        Err(e) => {
            eprintln!("skipped: no device ({e})");
            None
        }
    }
}

impl Rig {
    fn run(&mut self, s: &Stream) -> render::EfbSnapshot {
        let mut ev = Vec::new();
        self.gpu.feed(&s.0, &self.mem, &mut ev);
        let out = self.gpu.take_output();
        self.r.render(&out, &out.vertices, true, 0, 0, 0).unwrap();
        self.r.efb_snapshot().unwrap()
    }
}

fn px(s: &render::EfbSnapshot, x: usize, y: usize) -> [u8; 4] {
    let i = (y * 640 + x) * 4;
    [s.color[i], s.color[i + 1], s.color[i + 2], s.color[i + 3]]
}

fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 2)
}

#[test]
fn gx_direct_mip_lod_matches_cpu() {
    let Ok(renderer) = headless(Options {
        scale: 1.0,
        ..Default::default()
    }) else {
        return;
    };
    let mut g = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r: renderer,
    };
    // Two uniform I8 mips, including the tile padding of the 4x4 level.
    for i in 0..96 {
        g.mem
            .write_u8(0x8000_0000 + TEX0 + i, if i < 64 { 15 } else { 48 })
            .unwrap();
    }
    let mut s = setup();
    texture(&mut s, 0, TEX0, 1);
    texgen(&mut s);
    s.xf(120, &[(3.0f32 / 16.0).to_bits()]);
    s.bp(0x80, (1 << 7) | (2 << 5) | (1 << 4)).bp(0x84, 16 << 8);
    s.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    s.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255; 4]);

    // Projected S = (31*x/128) / (1 - y/32). Within the first 2x2
    // pixel quad in Y, the two rows have S footprints of 124/63 and
    // 124/61 texels per pixel. Both rows use the quad's top-row LOD.
    s.xf(0x1040, &[1 << 1]);
    s.xf(120, &[(31.0f32 / 128.0).to_bits(), 0, 0, 0, 0, 0, 0, 0]);
    s.xf(128, &[0, (-1.0f32 / 32.0).to_bits(), 0, 1.0f32.to_bits()]);
    s.quad(0.0, 0.0, 32.0, 8.0, 0.5, [255; 4]);
    let snapshot = g.run(&s);

    // A 1.5 texel/pixel footprint gives GX LOD 8/16. GX blends the
    // adjacent mip bytes and truncates: (15 * 8 + 48 * 8) >> 4 = 31.
    assert_eq!(px(&snapshot, 12, 12), [31, 31, 31, 255]);
    // The first quad uses LOD 15/16: (15 + 48 * 15) >> 4 = 45.
    assert_eq!(px(&snapshot, 8, 0), [45, 45, 45, 255]);
    assert_eq!(px(&snapshot, 8, 1), [45, 45, 45, 255]);
    assert_eq!(px(&snapshot, 8, 2), [48, 48, 48, 255]);
    assert_eq!(px(&snapshot, 8, 3), [48, 48, 48, 255]);
}

#[test]
fn gx_indirect_mip_lod_matches_cpu() {
    let Ok(renderer) = headless(Options {
        scale: 1.0,
        ..Default::default()
    }) else {
        return;
    };
    let mut g = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r: renderer,
    };
    // Map 0 is an I8 ramp in S. Map 1 is IA8 with a distinct, uniform
    // alpha in each mip. The indirect matrix turns one alpha unit into one ramp texel.
    for i in 0..512u32 {
        let x = (i / 32 % 8) * 8 + i % 8;
        g.mem.write_u8(0x8000_0000 + TEX0 + i, x as u8).unwrap();
    }
    for i in 0..80u32 {
        let pixel = if i < 64 { 15u16 } else { 48 };
        g.mem
            .write_u16(0x8000_0000 + TEX1 + i * 2, pixel << 8)
            .unwrap();
    }
    for (mip_filter, bias, expected) in [
        (2, 0i8, (15 + 48) / 2),
        (2, -8, (15 * 3 + 48) / 4),
        (1, 0, 48),
    ] {
        let mut s = setup();
        texture(&mut s, 0, TEX0, 1);
        texture(&mut s, 1, TEX1, 3);
        texgen(&mut s);
        s.xf(120, &[(3.0f32 / 128.0).to_bits()]);
        s.bp(0x88, 63 | (7 << 10) | (1 << 20));
        s.bp(0x30, 63).bp(0x31, 7);
        s.bp(
            0x81,
            (1 << 7) | (mip_filter << 5) | (u32::from(bias as u8) << 9),
        );
        s.bp(0x85, 16 << 8);
        // A 1.5 texel/pixel footprint gives GX LOD 8/16. The indirect
        // S shift applies to the lookup coordinate, leaving the LOD intact.
        s.bp(0x00, (1 << 4) | 1 | (1 << 16));
        s.bp(0x28, 1 << 6).bp(0x27, 1).bp(0x25, 1);
        s.bp(0x06, 512 | (2 << 22)).bp(0x07, 0).bp(0x08, 1 << 22);
        s.bp(0x10, (1 << 9) | (6 << 13) | (6 << 16));
        s.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
        s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255; 4]);
        assert_eq!(px(&g.run(&s), 12, 12), [expected, expected, expected, 255]);
    }
}

#[test]
fn gx_destination_alpha_replaces_blended_alpha() {
    let Some(mut g) = rig() else { return };
    let mut s = setup();
    s.quad(0.0, 0.0, 128.0, 64.0, 0.5, [0, 0, 0, 255]);
    s.bp(0x41, 0x18 | 1 | (4 << 8) | (5 << 5));
    s.bp(0x42, 0x100 | 0x40);
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 0, 0, 128]);
    s.bp(0x42, 0);
    s.quad(64.0, 0.0, 128.0, 64.0, 0.5, [255, 0, 0, 128]);

    let snap = g.run(&s);
    assert_eq!(
        px(&snap, 16, 16),
        [128, 0, 0, 0x40],
        "destination alpha replaces the blended alpha"
    );
    assert_eq!(
        px(&snap, 80, 16),
        [128, 0, 0, 191],
        "ordinary alpha still blends"
    );
}

#[test]
fn gx_logic_ops_match_byte_truth_tables() {
    let Some(mut g) = rig() else { return };
    let src = [0x39, 0x5a, 0x0f, 0xf0];
    let dst = [0xa5, 0xc3, 0x5a, 0xaa];
    let mut s = setup();
    s.quad(0.0, 0.0, 192.0, 128.0, 0.5, dst);
    for op in 0..16 {
        let x = ((op % 4) * 32) as f32;
        let y = ((op / 4) * 32) as f32;
        s.bp(0x41, 0x1a | (op << 12));
        s.quad(x, y, x + 24.0, y + 24.0, 0.5, src);
    }
    s.bp(0x41, 0x601a);
    s.quad(160.0, 8.0, 184.0, 32.0, 0.5, src);
    s.quad(160.0, 8.0, 184.0, 32.0, 0.5, src);

    g.gpu.feed(&s.0, &g.mem, &mut Vec::new());
    let out = g.gpu.take_output();
    assert!(
        out.cmds.iter().any(
            |cmd| matches!(cmd, gx::Cmd::Draw(d) if d.count == 12 && d.raster.blend == 0x601a)
        ),
        "both overlapping quads must be in the same draw"
    );
    g.r.render(&out, &out.vertices, true, 0, 0, 0).unwrap();
    let efb = g.r.efb_snapshot().unwrap();
    for op in 0..16 {
        let expected = [0, 1, 2, 3].map(|c| {
            let (s, d) = (src[c], dst[c]);
            [
                0,
                s & d,
                s & !d,
                s,
                !s & d,
                d,
                s ^ d,
                s | d,
                !(s | d),
                !(s ^ d),
                !d,
                s | !d,
                !s,
                !s | d,
                !(s & d),
                255,
            ][op]
        });
        assert_eq!(
            px(&efb, (op % 4) * 32 + 8, (op / 4) * 32 + 8),
            expected,
            "logic op {op}"
        );
    }
    assert_eq!(
        px(&efb, 168, 16),
        dst,
        "two overlapping XORs undo each other"
    );
}

#[test]
fn gx_clears_restore_logic_draw_state() {
    let Some(mut g) = rig() else { return };
    let clear = [77, 22, 123, 41];
    let src = [57, 90, 15, 240];
    for full in [false, true] {
        let mut s = setup();
        s.bp(0x41, 0x601a); // XOR
        s.quad(0.0, 0.0, 64.0, 64.0, 0.5, src);
        g.gpu.feed(&s.0, &g.mem, &mut Vec::new());
        let mut out = g.gpu.take_output();
        let draw = *out.cmds.last().unwrap();
        let rect = if full {
            out.cmds.push(gx::Cmd::CopyXfb {
                src: gx::Rect {
                    x: 0,
                    y: 0,
                    w: 64,
                    h: 64,
                },
                addr: 0x3000,
                height: 64,
            });
            gx::Rect {
                x: 0,
                y: 0,
                w: 640,
                h: 528,
            }
        } else {
            gx::Rect {
                x: 8,
                y: 8,
                w: 16,
                h: 16,
            }
        };
        out.cmds.push(gx::Cmd::Clear(gx::Clear {
            rect,
            color: clear,
            z: 0,
            color_update: true,
            alpha_update: true,
            z_update: false,
        }));
        // Reuse the same draw state after the full clear and copy.
        if full {
            out.cmds.push(draw);
        }
        g.r.render(&out, &out.vertices, true, 0, 0, 0).unwrap();
        let expected = if full {
            std::array::from_fn(|i| clear[i] ^ src[i])
        } else {
            clear
        };
        assert_eq!(
            px(&g.r.efb_snapshot().unwrap(), 12, 12),
            expected,
            "full clear = {full}"
        );
    }
}

#[test]
fn pulled_vertices_match_cpu_draws_through_efb_and_xfb() {
    const XFB: u32 = 0x3000;
    const POSITIONS: u32 = 0x8000_1000;
    let render = |g: &mut Rig, pull| {
        for (i, (x, y)) in [(8.0f32, 8.0f32), (32.0, 8.0), (32.0, 32.0), (8.0, 32.0)]
            .into_iter()
            .enumerate()
        {
            let addr = POSITIONS + i as u32 * 12;
            g.mem.write_u32(addr, x.to_bits()).unwrap();
            g.mem.write_u32(addr + 4, y.to_bits()).unwrap();
            g.mem.write_u32(addr + 8, 0.25f32.to_bits()).unwrap();
        }
        let mem = g.mem.view();
        g.gpu.records_next = false;
        g.gpu.take_output();
        let mut s = setup();
        s.bp(0x40, 1 | (7 << 1) | 0x10);
        s.quad(8.0, 8.0, 32.0, 32.0, 0.75, [255, 0, 0, 255]);
        g.gpu.feed(&s.0, &mem, &mut Vec::new());

        g.gpu.gpu_vertices = pull;
        let mut s = Stream(Vec::new());
        s.xf(3, &[32.0f32.to_bits()]);
        s.quad(8.0, 8.0, 32.0, 32.0, 0.5, [0, 255, 0, 255]);
        // The second pulled draw fetches its positions by index from RAM.
        s.xf(3, &[64.0f32.to_bits()]);
        s.cp(0x50, (2 << 9) | (1 << 13))
            .cp(0xA0, POSITIONS)
            .cp(0xB0, 12);
        s.0.extend([0x80, 0, 4]);
        for index in 0..4 {
            s.0.extend([index, 0, 0, 255, 255]);
        }
        g.gpu.feed(&s.0, &mem, &mut Vec::new());

        g.gpu.gpu_vertices = false;
        let mut s = Stream(Vec::new());
        s.cp(0x50, (1 << 9) | (1 << 13));
        s.xf(3, &[0]);
        s.quad(104.0, 8.0, 128.0, 32.0, 0.125, [255, 255, 0, 255]);
        s.bp(0x49, 0).bp(0x4A, 127 | (63 << 10));
        s.bp(0x4B, XFB >> 5).bp(0x52, 1 << 14);
        g.gpu.feed(&s.0, &mem, &mut Vec::new());

        let out = g.gpu.take_output();
        assert_eq!(out.pull_draws.len(), if pull { 2 } else { 0 });
        g.r.render(&out, &out.vertices, true, XFB, 128, 64).unwrap();
        let efb = g.r.efb_snapshot().unwrap();
        let xfb =
            g.r.xfb_snapshot(render::XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap();
        (efb, xfb)
    };

    let Some(mut cpu) = rig() else { return };
    let (expected, expected_xfb) = render(&mut cpu, false);
    let mut gpu = rig().expect("reference renderer was available");
    let (actual, actual_xfb) = render(&mut gpu, true);
    for x in [16, 48, 80, 112] {
        assert_eq!(px(&actual, x, 16), px(&expected, x, 16), "color at x={x}");
    }
    assert!(actual.color == expected.color, "EFB colors differ");
    assert!(actual.depth == expected.depth, "EFB depths differ");
    assert!(actual_xfb.rgba == expected_xfb.rgba, "XFB colors differ");
}

#[test]
fn prepared_draw_interpolates_position() {
    let Some(mut g) = rig() else { return };
    let mut field = |x: f32| {
        let mut s = setup();
        s.xf(3, &[x.to_bits()]);
        s.quad(8.0, 8.0, 32.0, 32.0, 0.5, [255, 0, 0, 255]);
        g.gpu.feed(&s.0, &g.mem, &mut Vec::new());
        g.gpu.take_output()
    };
    let prev = field(0.0);
    let cur = field(96.0);
    let pairs = gx::interp::pair(&prev, &cur);
    let moves = gx::interp::moves(&prev, &cur, &pairs);
    assert!(
        !moves.mats.is_empty(),
        "the fixture must pair the moving draw"
    );

    g.r.render(&cur, &cur.vertices, true, 0, 0, 0).unwrap();
    let before = g.r.efb_snapshot().unwrap();
    assert_eq!(px(&before, 64, 16), [0, 0, 0, 255]);
    assert_eq!(px(&before, 112, 16), [255, 0, 0, 255]);

    g.r.prepare((0, 1), &cur, Some(&moves)).unwrap();
    g.r.render_prepared(&cur, 0.5, 0, 0, 0).unwrap();
    let after = g.r.efb_snapshot().unwrap();
    assert_eq!(px(&after, 64, 16), [255, 0, 0, 255]);
    assert_eq!(px(&after, 16, 16), [0, 0, 0, 255]);
}

#[test]
fn gx_native_color_copy_applies_seven_tap_filter_and_clamps() {
    let opts = Options {
        scale: 1.0,
        ..Default::default()
    };
    let r = match headless(opts) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    let rows = [
        [24, 80, 160, 19],
        [68, 136, 10, 45],
        [204, 60, 90, 73],
        [17, 231, 77, 91],
        [151, 202, 37, 123],
        [250, 30, 192, 170],
    ];
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    for (i, rgba) in rows.into_iter().enumerate() {
        let y = 15.0 + i as f32;
        source.quad(12.0, y, 16.0, y + 1.0, 0.75, rgba);
    }
    let before = rig.run(&source);
    for (i, [r, g, b, _]) in rows.into_iter().enumerate() {
        assert_eq!(px(&before, 13, 15 + i), [r, g, b, 255]);
    }

    const FIRST: u32 = 0x3000;
    const XFB: u32 = 0x4000;
    let mut copies = Stream(Vec::new());
    copies
        .bp(0x49, 12 | (16 << 10))
        .bp(0x4a, 3 | (3 << 10))
        .bp(0x4d, 2);
    // The initial all-zero representation has no authored coefficients.
    copies.bp(0x4b, FIRST >> 5).bp(0x52, 6 << 4);
    // 5+7 above, 11+13+17 at center, 3+8 below. Floor after dividing by 64.
    copies.bp(0x53, 5 | (7 << 6) | (11 << 12) | (13 << 18));
    copies.bp(0x54, 17 | (3 << 6) | (8 << 12));
    for clamp in 0..4 {
        copies
            .bp(0x4b, (FIRST + 64 * (clamp + 1)) >> 5)
            .bp(0x52, (6 << 4) | clamp);
    }
    // The SDK default has all 64 parts in the center row.
    copies.bp(0x53, 0x59_5000).bp(0x54, 21);
    copies.bp(0x4b, (FIRST + 64 * 5) >> 5).bp(0x52, 6 << 4);
    // The guest explicitly overwrites the whole filter with zero weights.
    copies.bp(0x53, 0).bp(0x54, 0);
    copies.bp(0x4b, (FIRST + 64 * 6) >> 5).bp(0x52, 6 << 4);
    let after = rig.run(&copies);
    assert!(before.color == after.color && before.depth == after.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    // Independent fixtures for initial fallback, each clamp, identity, and authored zero.
    let expected = [
        [
            [68, 136, 10, 255],
            [204, 60, 90, 255],
            [17, 231, 77, 255],
            [151, 202, 37, 255],
        ],
        [
            [83, 112, 51, 255],
            [146, 103, 72, 255],
            [75, 193, 72, 255],
            [142, 177, 71, 255],
        ],
        [
            [91, 122, 23, 255],
            [146, 103, 72, 255],
            [75, 193, 72, 255],
            [142, 177, 71, 255],
        ],
        [
            [83, 112, 51, 255],
            [146, 103, 72, 255],
            [75, 193, 72, 255],
            [125, 207, 44, 255],
        ],
        [
            [91, 122, 23, 255],
            [146, 103, 72, 255],
            [75, 193, 72, 255],
            [125, 207, 44, 255],
        ],
        [
            [68, 136, 10, 255],
            [204, 60, 90, 255],
            [17, 231, 77, 255],
            [151, 202, 37, 255],
        ],
        [[0, 0, 0, 255]; 4],
    ];
    assert_eq!(writebacks.len(), expected.len());
    for (i, (writeback, rows)) in writebacks.iter().zip(expected).enumerate() {
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (FIRST + 64 * i as u32, 4, 4, gx::texture::RGBA8),
        );
        let rgba: Vec<_> = rows.into_iter().flat_map(|row| row.repeat(4)).collect();
        assert_eq!(writeback.rgba, rgba, "filter case {i}");
    }
    let packed_zero = gx::texture::encode(gx::texture::RGBA8, 4, 4, &writebacks[6].rgba);
    assert_eq!(&packed_zero[..32], [255, 0].repeat(16));
    assert_eq!(&packed_zero[32..], &[0; 32]);

    // The cache serves the filtered texture to a later GX draw without reading it back from RAM.
    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    let f = f32::to_bits;
    sample.xf(120, &[f(0.25), 0, 0, f(-6.0), 0, f(0.25), 0, f(-8.0)]);
    sample.bp(0x80, 0).bp(0x84, 0);
    sample.bp(0x88, 3 | (3 << 10) | (gx::texture::RGBA8 << 20));
    sample
        .bp(0x94, (FIRST + 64 * 4) >> 5)
        .bp(0x30, 3)
        .bp(0x31, 3);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    sample.bp(0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    sample.bp(
        0xc1,
        (7 << 13) | (7 << 10) | (7 << 7) | (4 << 4) | (1 << 19),
    );
    sample.quad(24.0, 32.0, 28.0, 36.0, 0.5, [255; 4]);
    sample.xf(120, &[f(0.25), 0, 0, f(-7.0), 0, f(0.25), 0, f(-8.0)]);
    sample.bp(0x94, (FIRST + 64 * 6) >> 5);
    sample.quad(28.0, 32.0, 32.0, 36.0, 0.5, [255; 4]);
    sample.bp(0x49, 24 | (32 << 10)).bp(0x4a, 15 | (3 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 1).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (16, 4));
    for (i, rgba) in expected[4].into_iter().enumerate() {
        assert_eq!(px(&sampled, 25, 32 + i), rgba, "sampled texture row {i}");
        assert_eq!(sampled.depth[(32 + i) * 640 + 25], 0x80_0000);
        assert_eq!(
            xfb.rgba[i * 64 + 4..i * 64 + 8],
            rgba,
            "copied sample row {i}"
        );
        assert_eq!(px(&sampled, 29, 32 + i), [0, 0, 0, 255]);
        assert_eq!(sampled.depth[(32 + i) * 640 + 29], 0x80_0000);
        assert_eq!(xfb.rgba[i * 64 + 20..i * 64 + 24], [0, 0, 0, 255]);
    }
}

#[test]
fn gx_copy_filter_uses_fixed_gain_wrap_and_saturation() {
    let r = match headless(Options {
        scale: 1.0,
        ..Default::default()
    }) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const FIRST: u32 = 0x3000;
    const WRAPPED: u32 = FIRST + 256;
    const XFB: u32 = 0x4000;
    let source_rows = [
        [255, 31, 16, 255],
        [127, 128, 254, 255],
        [40, 170, 173, 255],
        [203, 37, 121, 255],
    ];
    let wrap_rows = [
        [127, 128, 192, 255],
        [255, 255, 255, 255],
        [255, 254, 1, 255],
        [244, 240, 63, 255],
    ];
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    for (row, (rgba, wrap)) in source_rows.into_iter().zip(wrap_rows).enumerate() {
        let y = 16.0 + row as f32;
        source.quad(8.0, y, 12.0, y + 1.0, 0.75, rgba);
        source.quad(12.0, y, 16.0, y + 1.0, 0.75, wrap);
    }
    let before = rig.run(&source);
    for (row, (rgba, wrap)) in source_rows.into_iter().zip(wrap_rows).enumerate() {
        assert_eq!(px(&before, 9, 16 + row), rgba);
        assert_eq!(px(&before, 13, 16 + row), wrap);
    }

    let mut copy = Stream(Vec::new());
    copy.bp(0x4a, 3 | (3 << 10)).bp(0x4d, 2);
    let cases = [
        (8, (1 << 12) | (2 << 18), 1),   // 0 / 4 / 0
        (8, (63 << 12) | (63 << 18), 2), // 0 / 128 / 0
        (
            8,
            11 | (16 << 6) | (29 << 12) | (25 << 18),
            27 | (3 << 6) | (17 << 12),
        ), // 27 / 81 / 20
        (12, 1 | (63 << 12) | (63 << 18), 2), // 1 / 128 / 0
        (12, 0xff_ffff, 0x3_ffff),       // 126 / 189 / 126
    ];
    for (i, (x, low, high)) in cases.into_iter().enumerate() {
        copy.bp(0x49, x | (16 << 10)).bp(0x53, low).bp(0x54, high);
        copy.bp(0x4b, (FIRST + 64 * i as u32) >> 5)
            .bp(0x52, (6 << 4) | 3);
    }
    let after = rig.run(&copy);
    assert!(before.color == after.color && before.depth == after.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    // Fixed denominator 64 and floor. A doubled 127 is 254, and 128 saturates to 255.
    let expected = [
        [
            [15, 1, 1, 255],
            [7, 8, 15, 255],
            [2, 10, 10, 255],
            [12, 2, 7, 255],
        ],
        [
            [255, 62, 32, 255],
            [254, 255, 255, 255],
            [80, 255, 255, 255],
            [255, 74, 242, 255],
        ],
        [
            [255, 92, 106, 255],
            [255, 228, 255, 255],
            [167, 255, 255, 255],
            [255, 130, 255, 255],
        ],
        [
            [255, 255, 255, 255],
            [255, 0, 1, 255], // 511, 512, 513 before the nine-bit wrap.
            [1, 255, 5, 255],
            [255, 255, 126, 255],
        ],
        [
            [103, 108, 255, 255], // 1127, 1132, 1447 before the wrap.
            [255, 255, 109, 255],
            [199, 188, 117, 255],
            [166, 145, 255, 255],
        ],
    ];
    assert_eq!(writebacks.len(), expected.len());
    for (i, (writeback, rows)) in writebacks.iter().zip(expected).enumerate() {
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (FIRST + 64 * i as u32, 4, 4, gx::texture::RGBA8),
        );
        let mut packed = Vec::new();
        for [r, _, _, a] in rows {
            packed.extend([a, r].repeat(4));
        }
        for [_, g, b, _] in rows {
            packed.extend([g, b].repeat(4));
        }
        let bytes = gx::texture::encode(writeback.tex_format, 4, 4, &writeback.rgba);
        assert_eq!(bytes, packed, "packed RGBA8 case {i}");
    }

    // Sample the maximum kernel from the renderer cache while RAM remains empty.
    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    let f = f32::to_bits;
    sample.xf(120, &[f(0.25), 0, 0, f(-6.0), 0, f(0.25), 0, f(-8.0)]);
    sample.bp(0x80, 0).bp(0x84, 0);
    sample.bp(0x88, 3 | (3 << 10) | (gx::texture::RGBA8 << 20));
    sample.bp(0x94, WRAPPED >> 5).bp(0x30, 3).bp(0x31, 3);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    sample.bp(0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    sample.quad(24.0, 32.0, 28.0, 36.0, 0.5, [255; 4]);
    sample.bp(0x49, 24 | (32 << 10)).bp(0x4a, 15 | (3 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 1).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (16, 4));
    for (row, rgba) in expected[4].into_iter().enumerate() {
        assert_eq!(
            px(&sampled, 25, 32 + row),
            rgba,
            "sampled texture row {row}"
        );
        assert_eq!(sampled.depth[(32 + row) * 640 + 25], 0x80_0000);
        assert_eq!(
            xfb.rgba[row * 64 + 4..row * 64 + 8],
            rgba,
            "display copy row {row}"
        );
    }
}

#[test]
fn gx_copy_gamma_uses_measured_curves_before_packing() {
    let r = match headless(Options {
        scale: 1.0,
        ..Default::default()
    }) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const FIRST: u32 = 0x4000;
    const INTENSITY: u32 = 0x8000;
    let ramp = |x: u8| [x, 255 - x, x.rotate_left(1)];
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    for x in 0..=255u8 {
        let [r, g, b] = ramp(x);
        source.quad(
            f32::from(x),
            8.0,
            f32::from(x) + 1.0,
            12.0,
            0.75,
            [r, g, b, 255],
        );
    }
    let before = rig.run(&source);
    for x in 0..=255u8 {
        let [r, g, b] = ramp(x);
        assert_eq!(px(&before, usize::from(x), 9), [r, g, b, 255]);
    }

    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 8 << 10).bp(0x4a, 255 | (3 << 10));
    copy.bp(0x53, 0x59_5000).bp(0x54, 21); // Unit center weight.
    copy.bp(0x4d, 128);
    for mode in 0..4 {
        copy.bp(0x4b, (FIRST + 0x1000 * mode) >> 5)
            .bp(0x52, (mode << 7) | (6 << 4) | 3);
    }
    // A center weight of 189 crosses the wrap threshold on the same ramp.
    copy.bp(0x53, 0xff_f000).bp(0x54, 63);
    copy.bp(0x4d, 32).bp(0x4b, INTENSITY >> 5);
    copy.bp(0x52, 0x18000 | (1 << 7) | (1 << 4) | 3);
    let after = rig.run(&copy);
    assert!(before.color == after.color && before.depth == after.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    let [linear, g17, g22, reserved, intensity] = writebacks.as_slice() else {
        panic!("expected four RGBA8 copies and one I8 copy");
    };

    // Evaluate the measured curve independently in double precision.
    let curve = |value: u8, gamma: f64| {
        ((f64::from(value) / 255.0).powf(gamma.recip()) * 255.0).round() as u8
    };
    for (mode, (writeback, gamma)) in [(linear, 1.0), (g17, 1.7), (g22, 2.2), (reserved, 2.2)]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (FIRST + 0x1000 * mode as u32, 256, 4, gx::texture::RGBA8)
        );
        let bytes = gx::texture::encode(writeback.tex_format, 256, 4, &writeback.rgba);
        for x in 0..=255u8 {
            let [r, g, b] = ramp(x).map(|v| curve(v, gamma));
            let col = usize::from(x);
            for row in 0..4 {
                let ar = col / 4 * 64 + (row * 4 + col % 4) * 2;
                assert_eq!(bytes[ar..ar + 2], [255, r], "mode {mode} AR at {col},{row}");
                assert_eq!(
                    bytes[ar + 32..ar + 34],
                    [g, b],
                    "mode {mode} GB at {col},{row}"
                );
            }
        }
    }
    assert_eq!(
        (
            intensity.addr,
            intensity.width,
            intensity.height,
            intensity.tex_format
        ),
        (INTENSITY, 256, 4, gx::texture::I8)
    );
    let bytes = gx::texture::encode(intensity.tex_format, 256, 4, &intensity.rgba);
    for x in 0..=255u8 {
        let [r, g, b] = ramp(x).map(|v| {
            let divided = u32::from(v) * 189 / 64;
            let wrapped = (divided % 512).min(255) as u8;
            u32::from(curve(wrapped, 1.7))
        });
        let luma = (16 + (66 * r + 129 * g + 25 * b + 128) / 256) as u8;
        let col = usize::from(x);
        for row in 0..4 {
            let i = col / 8 * 32 + row * 8 + col % 8;
            assert_eq!(bytes[i], luma, "wrapped gamma intensity at {col},{row}");
        }
    }
}

fn draw_z24_rows(rig: &mut Rig, source_rows: [[u8; 3]; 4], width: f32) -> render::EfbSnapshot {
    // One 4x4 RGBA8 tile in AR and GB planes. The Z texture ignores alpha.
    let mut z_texture = Vec::new();
    for [hi, _, _] in source_rows {
        z_texture.extend([0x80, hi].repeat(4));
    }
    for [_, mid, lo] in source_rows {
        z_texture.extend([mid, lo].repeat(4));
    }
    for (offset, byte) in z_texture.into_iter().enumerate() {
        rig.mem
            .write_u8(0x8000_0000 + TEX0 + offset as u32, byte)
            .unwrap();
    }
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut source);
    let f = f32::to_bits;
    source.xf(
        120,
        &[
            f(1.0 / width),
            0,
            0,
            f(-8.0 / width),
            0,
            f(0.25),
            0,
            f(-4.0),
        ],
    );
    source.bp(0x80, 0).bp(0x84, 0);
    source.bp(0x88, 3 | (3 << 10) | (gx::texture::RGBA8 << 20));
    source.bp(0x94, TEX0 >> 5).bp(0x30, 3).bp(0x31, 3);
    source.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    source.bp(0xf4, 0).bp(0xf5, (2 << 2) | 2); // Replace depth with Z24.
    source.quad(8.0, 16.0, 8.0 + width, 20.0, 0.5, [6, 50, 100, 255]);
    let before = rig.run(&source);
    for (row, [hi, mid, lo]) in source_rows.into_iter().enumerate() {
        let z = u32::from_be_bytes([0, hi, mid, lo]);
        assert_eq!(before.depth[(16 + row) * 640 + 9], z);
        assert_eq!(px(&before, 9, 16 + row), [6, 50, 100, 255]);
    }
    before
}

#[test]
fn gx_z24_copy_filters_depth_bytes_before_packing() {
    let r = match headless(Options {
        scale: 1.0,
        ..Default::default()
    }) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const FIRST: u32 = 0x3000;
    const FILTERED: u32 = FIRST + 128;
    const XFB: u32 = 0x4000;
    let source_rows = [
        [0x12, 0xff, 0xf9],
        [0x13, 0, 4],
        [0x24, 0xa7, 0x71],
        [0xfa, 0x85, 0x0b],
    ];
    let before = draw_z24_rows(&mut rig, source_rows, 4.0);
    let mut copy = Stream(Vec::new());
    copy.bp(0x43, 3)
        .bp(0x49, 8 | (16 << 10))
        .bp(0x4a, 3 | (3 << 10))
        .bp(0x4d, 2);
    let cases = [
        (0x59_5000, 21, 0), // Unit center weight.
        (
            6 | (10 << 6) | (7 << 12) | (11 << 18),
            14 | (3 << 6) | (13 << 12),
            0,
        ), // 16 / 32 / 16.
        (0xff_ffff, 0x3_ffff, 2), // 126 / 189 / 126, gamma 2.2.
    ];
    for (i, (low, high, gamma)) in cases.into_iter().enumerate() {
        copy.bp(0x53, low).bp(0x54, high);
        copy.bp(0x4b, (FIRST + 64 * i as u32) >> 5)
            .bp(0x52, (gamma << 7) | (6 << 4) | 3);
    }
    let after = rig.run(&copy);
    assert!(before.color == after.color && before.depth == after.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    let expected = [
        source_rows.map(|[hi, mid, lo]| [hi, mid, lo, 255]),
        // Filtering the adjacent 0xff and 0x00 middle bytes cannot carry into red.
        [
            [18, 191, 187, 255],
            [23, 105, 92, 255],
            [85, 116, 60, 255],
            [196, 141, 36, 255],
        ],
        // First shifted depth bytes are 126, 1255, 1233, and wrap to 126, 231, 209.
        [
            [185, 244, 233, 255],
            [207, 255, 234, 255],
            [183, 249, 255, 255],
            [255, 255, 255, 255],
        ],
    ];
    assert_eq!(writebacks.len(), expected.len());
    for (i, (writeback, rows)) in writebacks.iter().zip(expected).enumerate() {
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (FIRST + 64 * i as u32, 4, 4, gx::texture::RGBA8)
        );
        let mut packed = Vec::new();
        for [hi, _, _, _] in rows {
            packed.extend([255, hi].repeat(4));
        }
        for [_, mid, lo, _] in rows {
            packed.extend([mid, lo].repeat(4));
        }
        let bytes = gx::texture::encode(writeback.tex_format, 4, 4, &writeback.rgba);
        assert_eq!(bytes, packed, "Z24X8 copy case {i}");
    }

    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    let f = f32::to_bits;
    sample.xf(120, &[f(0.25), 0, 0, f(-6.0), 0, f(0.25), 0, f(-8.0)]);
    sample.bp(0x80, 0).bp(0x84, 0);
    sample.bp(0x88, 3 | (3 << 10) | (gx::texture::RGBA8 << 20));
    sample.bp(0x94, FILTERED >> 5).bp(0x30, 3).bp(0x31, 3);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    sample.bp(0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    sample.quad(24.0, 32.0, 28.0, 36.0, 0.5, [255; 4]);
    sample.bp(0x49, 24 | (32 << 10)).bp(0x4a, 15 | (3 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 1).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (16, 4));
    for (row, rgba) in expected[2].into_iter().enumerate() {
        assert_eq!(
            px(&sampled, 25, 32 + row),
            rgba,
            "cached depth texture row {row}"
        );
        assert_eq!(sampled.depth[(32 + row) * 640 + 25], 0x80_0000);
        assert_eq!(&xfb.rgba[row * 64 + 4..row * 64 + 8], &rgba);
    }
}

#[test]
fn gx_depth_component_copies_match_packed_and_sampled_bytes() {
    let r = match headless(Options {
        scale: 1.0,
        ..Default::default()
    }) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const FIRST: u32 = 0x3000;
    const RAM: u32 = 0x5000;
    const XFB: u32 = 0x6000;
    let depths = [[32, 127, 254], [64, 255, 1], [129, 0, 215], [254, 128, 2]];
    let before = draw_z24_rows(&mut rig, depths, 8.0);
    let formats = [
        (0x18, gx::texture::I8, 1),
        (0x28, gx::texture::I8, 1),
        (0x48, gx::texture::IA8, 2),
    ];
    let states = [
        (0x59_5000, 21, 0, depths.map(|[_, mid, lo]| [mid, lo])),
        (
            6 | (10 << 6) | (7 << 12) | (11 << 18),
            14 | (3 << 6) | (13 << 12),
            1,
            [[193, 214], [193, 161], [143, 154], [144, 103]],
        ), // 16 / 32 / 16, gamma 1.7.
    ];
    let mut copy = Stream(Vec::new());
    copy.bp(0x43, 3)
        .bp(0x49, 8 | (16 << 10))
        .bp(0x4a, 7 | (3 << 10));
    for (state, (low, high, gamma, _)) in states.into_iter().enumerate() {
        copy.bp(0x53, low).bp(0x54, high);
        for (i, (format, _, stride)) in formats.into_iter().enumerate() {
            let addr = FIRST + 64 * (state * 3 + i) as u32;
            copy.bp(0x4b, addr >> 5).bp(0x4d, stride);
            copy.bp(0x52, 0x10000 | (gamma << 7) | format | 3);
        }
    }
    let after = rig.run(&copy);
    assert!(before.color == after.color && before.depth == after.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    assert_eq!(writebacks.len(), 6);
    for (i, writeback) in writebacks.iter().enumerate() {
        let format = formats[i % 3].1;
        let addr = FIRST + 64 * i as u32;
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (addr, 8, 4, format)
        );
        let rows = states[i / 3].3;
        let expected: Vec<u8> = match i % 3 {
            0 => rows.into_iter().flat_map(|[mid, _]| [mid; 8]).collect(),
            1 => rows.into_iter().flat_map(|[_, lo]| [lo; 8]).collect(),
            _ => rows
                .into_iter()
                .flat_map(|[mid, lo]| [lo, mid].repeat(4))
                .collect::<Vec<_>>()
                .repeat(2),
        };
        let bytes = gx::texture::encode(format, 8, 4, &writeback.rgba);
        assert_eq!(bytes, expected, "depth component copy {i}");
        if i >= 3 {
            // Write the independent expected bytes elsewhere. Original addresses
            // still use the EFB cache, and the other reads must decode ordinary RAM.
            for (offset, byte) in expected.into_iter().enumerate() {
                rig.mem
                    .write_u8(
                        0x8000_0000 + RAM + 64 * (i - 3) as u32 + offset as u32,
                        byte,
                    )
                    .unwrap();
            }
        }
    }

    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    sample.bp(0x80, 0).bp(0x84, 0).bp(0x30, 7).bp(0x31, 3);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    let f = f32::to_bits;
    for (group, addr) in [FIRST + 3 * 64, RAM].into_iter().enumerate() {
        for (column, (texture, channel)) in [(0, 8), (1, 8), (2, 8), (2, 9)].into_iter().enumerate()
        {
            let x = 24.0 + 8.0 * column as f32;
            let y = 32.0 + 4.0 * group as f32;
            sample.xf(
                120,
                &[f(0.125), 0, 0, f(-x / 8.0), 0, f(0.25), 0, f(-y / 4.0)],
            );
            sample.bp(0x88, 7 | (3 << 10) | (formats[texture].1 << 20));
            sample.bp(0x94, (addr + 64 * texture as u32) >> 5);
            sample.bp(
                0xc0,
                (15 << 12) | (15 << 8) | (15 << 4) | channel | (1 << 19),
            );
            sample.quad(x, y, x + 8.0, y + 4.0, 0.5, [255; 4]);
        }
    }
    sample.bp(0x49, 24 | (32 << 10)).bp(0x4a, 31 | (7 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 2).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (32, 8));
    for (row, [mid, lo]) in states[1].3.into_iter().enumerate() {
        for (column, v) in [mid, lo, mid, lo].into_iter().enumerate() {
            let x = 25 + 8 * column;
            let rgba = [v, v, v, 255];
            for y in [32 + row, 36 + row] {
                assert_eq!(px(&sampled, x, y), rgba);
                assert_eq!(sampled.depth[y * 640 + x], 0x80_0000);
                let at = ((y - 32) * 32 + (x - 24)) * 4;
                assert_eq!(&xfb.rgba[at..at + 4], &rgba);
            }
        }
    }
}

#[test]
fn gx_z4_copy_packs_nibbles_after_filter_and_gamma() {
    let r = match headless(Options {
        scale: 1.0,
        ..Default::default()
    }) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const FIRST: u32 = 0x3000;
    const FILTERED: u32 = FIRST + 32;
    const RAM: u32 = 0x5000;
    const XFB: u32 = 0x6000;
    let columns = [[15, 31], [46, 17], [116, 157], [190, 250]];
    // A 4x4 planar AR/GB tile with two distinguishable Z24 samples per row.
    let mut z_texture = Vec::new();
    for [even, odd] in columns {
        z_texture.extend([0x80, even, 0x80, odd].repeat(2));
    }
    z_texture.extend([0x93, 0x4c].repeat(16));
    for (offset, byte) in z_texture.into_iter().enumerate() {
        rig.mem
            .write_u8(0x8000_0000 + TEX0 + offset as u32, byte)
            .unwrap();
    }
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut source);
    let f = f32::to_bits;
    source.xf(120, &[f(0.25), 0, 0, f(-2.0), 0, f(0.125), 0, f(-2.0)]);
    source.bp(0x80, 1).bp(0x84, 0); // Repeat four source columns across eight EFB columns.
    source.bp(0x88, 3 | (3 << 10) | (gx::texture::RGBA8 << 20));
    source.bp(0x94, TEX0 >> 5).bp(0x30, 3).bp(0x31, 3);
    source.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    source.bp(0xf4, 0).bp(0xf5, (2 << 2) | 2);
    source.quad(8.0, 16.0, 16.0, 24.0, 0.5, [6, 50, 100, 255]);
    let before = rig.run(&source);
    for row in 0..8 {
        for x in 0..8 {
            let hi = columns[row / 2][x % 2];
            assert_eq!(
                before.depth[(16 + row) * 640 + 8 + x],
                u32::from_be_bytes([0, hi, 0x93, 0x4c])
            );
        }
    }

    let mut copy = Stream(Vec::new());
    copy.bp(0x43, 3)
        .bp(0x49, 8 | (16 << 10))
        .bp(0x4a, 7 | (7 << 10))
        .bp(0x4d, 1);
    copy.bp(0x53, 0x59_5000).bp(0x54, 21);
    copy.bp(0x4b, FIRST >> 5).bp(0x52, 0x10000 | 3); // Z4, clamp both.
    copy.bp(0x53, 6 | (10 << 6) | (7 << 12) | (11 << 18));
    copy.bp(0x54, 14 | (3 << 6) | (13 << 12)); // 16 / 32 / 16.
    copy.bp(0x4b, FILTERED >> 5)
        .bp(0x52, 0x10000 | (1 << 7) | 3);
    let after = rig.run(&copy);
    assert!(before.color == after.color && before.depth == after.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    let raw_rows = [0x01, 0x01, 0x21, 0x21, 0x79, 0x79, 0xbf, 0xbf];
    // Top filtered pair uses full bytes 15 and 31. Gamma makes them 48 and 74
    // before reduction, so the output is 0x34 even without a vertical change.
    let filtered_rows = [0x34, 0x34, 0x53, 0x76, 0x9a, 0xad, 0xce, 0xdf];
    assert_eq!(writebacks.len(), 2);
    for (i, (writeback, rows)) in writebacks.iter().zip([raw_rows, filtered_rows]).enumerate() {
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (FIRST + i as u32 * 32, 8, 8, gx::texture::I4)
        );
        let expected: Vec<_> = rows.into_iter().flat_map(|pair| [pair; 4]).collect();
        let bytes = gx::texture::encode(writeback.tex_format, 8, 8, &writeback.rgba);
        assert_eq!(bytes, expected, "packed Z4 case {i}");
        if i == 1 {
            for (offset, byte) in expected.into_iter().enumerate() {
                rig.mem
                    .write_u8(0x8000_0000 + RAM + offset as u32, byte)
                    .unwrap();
            }
        }
    }

    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    sample.bp(0x80, 0).bp(0x84, 0).bp(0x30, 7).bp(0x31, 7);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    sample.bp(0x88, 7 | (7 << 10) | (gx::texture::I4 << 20));
    sample.bp(0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    for (i, address) in [FILTERED, RAM].into_iter().enumerate() {
        let x = 24.0 + 8.0 * i as f32;
        sample.xf(120, &[f(0.125), 0, 0, f(-x / 8.0), 0, f(0.125), 0, f(-4.0)]);
        sample.bp(0x94, address >> 5);
        sample.quad(x, 32.0, x + 8.0, 40.0, 0.5, [255; 4]);
    }
    sample.bp(0x49, 24 | (32 << 10)).bp(0x4a, 15 | (7 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 1).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (16, 8));
    for (row, pair) in filtered_rows.into_iter().enumerate() {
        for col in 0..16 {
            let nibble = if col % 2 == 0 { pair >> 4 } else { pair & 15 };
            let v = nibble * 17;
            let rgba = [v, v, v, 255];
            assert_eq!(px(&sampled, 24 + col, 32 + row), rgba);
            assert_eq!(sampled.depth[(32 + row) * 640 + 24 + col], 0x80_0000);
            let at = (row * 16 + col) * 4;
            assert_eq!(&xfb.rgba[at..at + 4], &rgba);
        }
    }
}

#[test]
fn gx_yuva8_copy_converts_signed_chroma_after_filter_and_gamma() {
    let r = match headless(Options {
        scale: 1.0,
        ..Default::default()
    }) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const FIRST: u32 = 0x7000;
    const FILTERED: u32 = FIRST + 4 * 128;
    const XFB: u32 = 0x8000;
    let columns = [
        [[255, 0, 0], [0, 255, 0], [0, 0, 255], [32, 32, 32]],
        [[0, 0, 8], [0, 64, 0], [14, 133, 235], [240, 110, 19]],
    ];
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    for (column, rows) in columns.into_iter().enumerate() {
        let x = 8.0 + 4.0 * column as f32;
        for (row, [r, g, b]) in rows.into_iter().enumerate() {
            let y = 16.0 + row as f32;
            source.quad(x, y, x + 4.0, y + 1.0, 0.75, [r, g, b, 31]);
        }
    }
    let before = rig.run(&source);
    for (column, rows) in columns.into_iter().enumerate() {
        for (row, rgb) in rows.into_iter().enumerate() {
            assert_eq!(px(&before, 9 + 4 * column, 16 + row)[..3], rgb);
        }
    }

    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 8 | (16 << 10))
        .bp(0x4a, 7 | (3 << 10))
        .bp(0x4d, 4);
    copy.bp(0x53, 0x59_5000).bp(0x54, 21); // Unit center weight.
    for bits in 0..4 {
        copy.bp(0x4b, (FIRST + bits * 128) >> 5)
            .bp(0x52, (bits << 15) | (6 << 4) | 3);
    }
    copy.bp(0x53, 6 | (10 << 6) | (7 << 12) | (11 << 18));
    copy.bp(0x54, 14 | (3 << 6) | (13 << 12)); // 16 / 32 / 16.
    copy.bp(0x4b, FILTERED >> 5)
        .bp(0x52, 0x18000 | (1 << 7) | (6 << 4) | 3); // YUVA8, gamma 1.7.
    let after = rig.run(&copy);
    assert!(before.color == after.color && before.depth == after.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();

    let raw = columns.map(|rows| rows.map(|[r, g, b]| [r, g, b, 255]));
    let converted = [
        [
            [82, 90, 240, 255],
            [144, 54, 34, 255],
            [41, 240, 110, 255],
            [44, 128, 128, 255],
        ],
        // B=8 gives U=131.5. G=64 gives V=104.5 from a negative contribution.
        [
            [17, 132, 127, 255],
            [48, 110, 105, 255],
            [110, 190, 69, 255],
            [135, 69, 191, 255],
        ],
    ];
    let filtered = [
        // The first RGB sample becomes [191, 63, 0], then [215, 112, 0] after gamma.
        [
            [128, 64, 181, 255],
            [141, 112, 107, 255],
            [102, 165, 86, 255],
            [78, 159, 123, 255],
        ],
        [
            [44, 126, 108, 255],
            [89, 140, 87, 255],
            [141, 138, 110, 255],
            [163, 104, 153, 255],
        ],
    ];
    let expected = [raw, raw, raw, converted, filtered];
    assert_eq!(writebacks.len(), expected.len());
    for (i, (writeback, tiles)) in writebacks.iter().zip(expected).enumerate() {
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (FIRST + 128 * i as u32, 8, 4, gx::texture::RGBA8)
        );
        let mut packed = Vec::new();
        for rows in tiles {
            for [y, _, _, a] in rows {
                packed.extend([a, y].repeat(4));
            }
            for [_, u, v, _] in rows {
                packed.extend([u, v].repeat(4));
            }
        }
        let bytes = gx::texture::encode(writeback.tex_format, 8, 4, &writeback.rgba);
        assert_eq!(bytes, packed, "RGBA8/YUVA8 copy case {i}");
    }

    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    let f = f32::to_bits;
    sample.xf(120, &[f(0.125), 0, 0, f(-3.0), 0, f(0.25), 0, f(-8.0)]);
    sample.bp(0x80, 0).bp(0x84, 0);
    sample.bp(0x88, 7 | (3 << 10) | (gx::texture::RGBA8 << 20));
    sample.bp(0x94, FILTERED >> 5).bp(0x30, 7).bp(0x31, 3);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    sample.bp(0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    sample.quad(24.0, 32.0, 32.0, 36.0, 0.5, [255; 4]);
    sample.bp(0x49, 24 | (32 << 10)).bp(0x4a, 15 | (3 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 1).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (16, 4));
    for (column, rows) in filtered.into_iter().enumerate() {
        let x = 25 + 4 * column;
        for (row, yuva) in rows.into_iter().enumerate() {
            assert_eq!(px(&sampled, x, 32 + row), yuva);
            assert_eq!(sampled.depth[(32 + row) * 640 + x], 0x80_0000);
            let offset = row * 64 + (x - 24) * 4;
            assert_eq!(&xfb.rgba[offset..offset + 4], &yuva);
        }
    }
}

#[test]
fn gx_filtered_copy_packs_rgb565_after_filtering() {
    assert_gx_filtered_opaque_copy(gx::texture::RGB565, 0);
}

#[test]
fn gx_filtered_copy_packs_opaque_rgb5a3_after_filtering_and_gamma() {
    assert_gx_filtered_opaque_copy(gx::texture::RGB5A3, 0);
    assert_gx_filtered_opaque_copy(gx::texture::RGB5A3, 2);
}

fn assert_gx_filtered_opaque_copy(format: u32, gamma: u32) {
    use gx::texture::{RGB565, RGB5A3};

    let opts = Options {
        scale: 1.0,
        ..Default::default()
    };
    let r = match headless(opts) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const TEXTURE: u32 = 0x3000;
    const XFB: u32 = 0x4000;
    let source_columns = [
        [
            [7, 3, 7, 0],
            [11, 7, 11, 8],
            [208, 153, 222, 64],
            [99, 221, 100, 255],
        ],
        [
            [110, 157, 246, 255],
            [77, 218, 43, 128],
            [222, 96, 25, 16],
            [181, 47, 167, 0],
        ],
    ];
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    for (column, rows) in source_columns.into_iter().enumerate() {
        let x = 12.0 + 4.0 * column as f32;
        for (row, rgba) in rows.into_iter().enumerate() {
            let y = 16.0 + row as f32;
            source.quad(x, y, x + 4.0, y + 1.0, 0.75, rgba);
        }
    }
    let before = rig.run(&source);
    assert_eq!(px(&before, 13, 16), [7, 3, 7, 255]);

    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 12 | (16 << 10)).bp(0x4a, 7 | (3 << 10));
    copy.bp(0x4b, TEXTURE >> 5).bp(0x4d, 2); // Two 32-byte tiles in one row of blocks.
    copy.bp(0x53, 6 | (10 << 6) | (7 << 12) | (11 << 18));
    copy.bp(0x54, 14 | (3 << 6) | (13 << 12)); // 16 above, 32 center, 16 below.
    let conversion_off = if format == RGB5A3 { 1 << 16 } else { 0 };
    copy.bp(0x52, conversion_off | (gamma << 7) | (format << 4) | 3);
    let after = rig.run(&copy);
    assert!(after.color == before.color && after.depth == before.depth);
    rig.r.finish().unwrap();
    let copies = rig.r.take_writebacks();
    let [writeback] = copies.as_slice() else {
        panic!("expected one color writeback")
    };
    assert_eq!(
        (
            writeback.addr,
            writeback.width,
            writeback.height,
            writeback.tex_format
        ),
        (TEXTURE, 8, 4, format)
    );

    // The clamped first left sample is (3 * [7, 3, 7] + [11, 7, 11]) / 4
    // = [8, 4, 8]. Packing before filtering would leave it black.
    let (tile_rows, colors) = match (format, gamma) {
        (RGB565, 0) => (
            [
                [0x0821u16, 0x3947, 0x8431, 0x7e70],
                [0x6578, 0x7d6b, 0xab88, 0xb9d0],
            ],
            [
                [
                    [8, 4, 8, 255],
                    [57, 40, 57, 255],
                    [132, 134, 140, 255],
                    [123, 207, 132, 255],
                ],
                [
                    [99, 174, 198, 255],
                    [123, 174, 90, 255],
                    [173, 113, 66, 255],
                    [189, 56, 132, 255],
                ],
            ],
        ),
        (RGB5A3, 0) => (
            [
                [0x8401, 0x9ca7, 0xc211, 0xbf30],
                [0xb2b8, 0xbeab, 0xd5c8, 0xdcf0],
            ],
            [
                [
                    [8, 0, 8, 255],
                    [57, 41, 57, 255],
                    [132, 132, 140, 255],
                    [123, 206, 132, 255],
                ],
                [
                    [99, 173, 198, 255],
                    [123, 173, 90, 255],
                    [173, 115, 66, 255],
                    [189, 57, 132, 255],
                ],
            ],
        ),
        (RGB5A3, 2) => (
            [
                [0x9886, 0xc1d0, 0xdef8, 0xdf97],
                [0xd35c, 0xdb53, 0xead1, 0xf217],
            ],
            [
                [
                    [49, 33, 49, 255],
                    [132, 115, 132, 255],
                    [189, 189, 198, 255],
                    [189, 231, 189, 255],
                ],
                [
                    [165, 214, 231, 255],
                    [181, 214, 156, 255],
                    [214, 181, 140, 255],
                    [231, 132, 189, 255],
                ],
            ],
        ),
        _ => unreachable!(),
    };
    let expected_bytes: Vec<_> = tile_rows
        .into_iter()
        .flatten()
        .flat_map(|word| word.to_be_bytes().repeat(4))
        .collect();
    let bytes = gx::texture::encode(writeback.tex_format, 8, 4, &writeback.rgba);
    assert_eq!(
        bytes, expected_bytes,
        "format {format}, gamma {gamma}: tile bytes"
    );

    // Texgen addresses the cached GPU copy directly. RAM still contains zeroes.
    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    let f = f32::to_bits;
    sample.xf(120, &[f(0.125), 0, 0, f(-4.0), 0, f(0.25), 0, f(-12.0)]);
    sample.bp(0x80, 0).bp(0x84, 0);
    sample.bp(0x88, 7 | (3 << 10) | (format << 20));
    sample.bp(0x94, TEXTURE >> 5).bp(0x30, 7).bp(0x31, 3);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    sample.bp(0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    sample.quad(32.0, 48.0, 40.0, 52.0, 0.5, [255; 4]);
    sample.bp(0x49, 32 | (48 << 10)).bp(0x4a, 15 | (3 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 1).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (16, 4));
    for (column, rows) in colors.into_iter().enumerate() {
        let x = 33 + column * 4;
        for (row, rgba) in rows.into_iter().enumerate() {
            assert_eq!(
                px(&sampled, x, 48 + row),
                rgba,
                "cached tile {column} row {row}"
            );
            assert_eq!(sampled.depth[(48 + row) * 640 + x], 0x80_0000);
            let offset = row * 64 + (x - 32) * 4;
            assert_eq!(
                xfb.rgba[offset..offset + 4],
                rgba,
                "display copy tile {column} row {row}"
            );
        }
    }
    let ram = rig.mem.ram_mut(0x8000_0000 + TEXTURE, bytes.len()).unwrap();
    assert_eq!(ram, &[0; 64], "cached sampling ran before RAM writeback");
    ram.copy_from_slice(&bytes);
    assert_eq!(ram, expected_bytes);
}

#[test]
fn gx_filtered_i8_copy_converts_rgb_after_filtering() {
    let opts = Options {
        scale: 1.0,
        ..Default::default()
    };
    let r = match headless(opts) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const INTENSITY: u32 = 0x3000;
    const RED: u32 = 0x3020;
    const XFB: u32 = 0x4000;
    let columns = [
        [
            [63, 0, 0, 255],
            [67, 0, 0, 255],
            [220, 15, 84, 255],
            [80, 220, 160, 255],
        ],
        [[255; 4], [255; 4], [0, 0, 0, 255], [0, 0, 0, 255]],
    ];
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    for (column, rows) in columns.into_iter().enumerate() {
        let x = 8.0 + 4.0 * column as f32;
        for (row, rgba) in rows.into_iter().enumerate() {
            let y = 16.0 + row as f32;
            source.quad(x, y, x + 4.0, y + 1.0, 0.75, rgba);
        }
    }
    let before = rig.run(&source);

    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 8 | (16 << 10))
        .bp(0x4a, 7 | (3 << 10))
        .bp(0x4d, 1);
    copy.bp(0x53, 6 | (10 << 6) | (7 << 12) | (11 << 18));
    copy.bp(0x54, 14 | (3 << 6) | (13 << 12)); // 16 above, 32 center, 16 below.
                                               // SDK GX_TF_I8 selects the Y conversion and clamps at both ends.
    copy.bp(0x4b, INTENSITY >> 5)
        .bp(0x52, 0x18000 | (1 << 4) | 3);
    // SDK center-only filter and GX_CTF_R8 select the original red channel.
    copy.bp(0x53, 0x59_5000).bp(0x54, 21);
    copy.bp(0x4b, RED >> 5).bp(0x52, 0x10000 | (1 << 3) | 3);
    let after = rig.run(&copy);
    assert!(after.color == before.color && after.depth == before.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    // Filtering the clamped first left row gives (3 * 63 + 67) / 4 = 64 red.
    // Its scaled luma is exactly 32.5, which rounds up. Converting before
    // filtering gives (3 * 32 + 33) / 4, truncated to 32.
    let y_rows = [[33, 235], [46, 180], [93, 70], [144, 16]];
    let red_rows = [[63, 255], [67, 255], [220, 0], [80, 0]];
    assert_eq!(writebacks.len(), 2);
    for (copy, (addr, rows)) in writebacks
        .iter()
        .zip([(INTENSITY, y_rows), (RED, red_rows)])
    {
        assert_eq!(
            (copy.addr, copy.width, copy.height, copy.tex_format),
            (addr, 8, 4, gx::texture::I8)
        );
        let expected: Vec<_> = rows
            .into_iter()
            .flat_map(|[left, right]| [[left; 4], [right; 4]].into_iter().flatten())
            .collect();
        assert_eq!(
            gx::texture::encode(copy.tex_format, 8, 4, &copy.rgba),
            expected
        );
    }

    // The later draw samples the cached I8 surface while RAM is still empty.
    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    let f = f32::to_bits;
    sample.xf(120, &[f(0.125), 0, 0, f(-3.0), 0, f(0.25), 0, f(-8.0)]);
    sample.bp(0x80, 0).bp(0x84, 0);
    sample.bp(0x88, 7 | (3 << 10) | (gx::texture::I8 << 20));
    sample.bp(0x94, INTENSITY >> 5).bp(0x30, 7).bp(0x31, 3);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    sample.bp(0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    sample.quad(24.0, 32.0, 32.0, 36.0, 0.5, [255; 4]);
    sample.bp(0x49, 24 | (32 << 10)).bp(0x4a, 15 | (3 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 1).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (16, 4));
    for (row, values) in y_rows.into_iter().enumerate() {
        for (column, v) in values.into_iter().enumerate() {
            let x = 25 + column * 4;
            let rgba = [v, v, v, 255];
            assert_eq!(px(&sampled, x, 32 + row), rgba);
            assert_eq!(sampled.depth[(32 + row) * 640 + x], 0x80_0000);
            let offset = row * 64 + (x - 24) * 4;
            assert_eq!(xfb.rgba[offset..offset + 4], rgba);
        }
    }
}

#[test]
fn gx_intensity_copy_rounds_luma_before_packing() {
    let r = match headless(Options {
        scale: 1.0,
        ..Default::default()
    }) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const UNKNOWN: u32 = 0x3000;
    const FIRST: u32 = 0x3100;
    const FILTERED_IA8: u32 = FIRST + 7 * 128;
    const XFB: u32 = 0x5000;
    let source_rows = [
        [[64, 0, 0], [0, 0, 0]],
        [[0, 255, 0], [0, 64, 0]],
        [[31, 31, 31], [128, 111, 77]],
        [[0, 0, 255], [255, 255, 255]],
    ];
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    for (row, pair) in source_rows.into_iter().enumerate() {
        let y = 16.0 + 2.0 * row as f32;
        for col in 0..8 {
            let x = 8.0 + col as f32;
            let [r, g, b] = pair[col % 2];
            source.quad(x, y, x + 1.0, y + 2.0, 0.75, [r, g, b, 31]);
        }
    }
    let before = rig.run(&source);
    for (row, [even, odd]) in source_rows.into_iter().enumerate() {
        assert_eq!(px(&before, 8, 16 + 2 * row)[..3], even);
        assert_eq!(px(&before, 9, 16 + 2 * row)[..3], odd);
    }

    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 8 | (16 << 10)).bp(0x4a, 7 | (7 << 10));
    copy.bp(0x4d, 1)
        .bp(0x4b, UNKNOWN >> 5)
        .bp(0x52, 0x18000 | (1 << 4) | 3);
    let formats = [
        gx::texture::I8,
        gx::texture::I4,
        gx::texture::IA4,
        gx::texture::IA8,
    ];
    let kernels = [
        (0x59_5000, 21, 0), // Programmed single-line filter.
        (
            6 | (10 << 6) | (7 << 12) | (11 << 18),
            14 | (3 << 6) | (13 << 12),
            1,
        ), // 16 / 32 / 16, gamma 1.7.
    ];
    for (kernel, (low, high, gamma)) in kernels.into_iter().enumerate() {
        copy.bp(0x53, low).bp(0x54, high);
        for (i, format) in formats.into_iter().enumerate() {
            let addr = FIRST + (4 * kernel + i) as u32 * 128;
            let stride = if format == gx::texture::IA8 { 2 } else { 1 };
            copy.bp(0x4b, addr >> 5)
                .bp(0x4d, stride)
                .bp(0x52, 0x18000 | (gamma << 7) | (format << 4) | 3);
        }
    }
    let after = rig.run(&copy);
    assert!(before.color == after.color && before.depth == after.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    assert_eq!(writebacks.len(), 9);
    let unknown = &writebacks[0];
    assert_eq!(
        (unknown.addr, unknown.tex_format),
        (UNKNOWN, gx::texture::I8)
    );
    assert_eq!(
        &gx::texture::encode(unknown.tex_format, 8, 8, &unknown.rgba)[..2],
        &[32, 16]
    );

    // R=64, G=B=0 gives Y=32.5 before rounding. A known single-line filter
    // copies Y=33. In the second pass gamma is applied to RGB before conversion.
    let rows = [
        [
            [33, 16],
            [33, 16],
            [144, 48],
            [144, 48],
            [43, 112],
            [43, 112],
            [41, 235],
            [41, 235],
        ],
        [
            [45, 16],
            [97, 41],
            [137, 64],
            [138, 103],
            [106, 137],
            [76, 174],
            [61, 216],
            [41, 235],
        ],
    ];
    for (i, writeback) in writebacks[1..].iter().enumerate() {
        let format = formats[i % 4];
        let y = rows[i / 4];
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (FIRST + i as u32 * 128, 8, 8, format)
        );
        let packed: Vec<u8> = match format {
            gx::texture::I4 => y
                .into_iter()
                .flat_map(|[even, odd]| [(even & 0xf0) | (odd >> 4); 4])
                .collect(),
            gx::texture::I8 => y.into_iter().flat_map(|pair| pair.repeat(4)).collect(),
            gx::texture::IA4 => y
                .into_iter()
                .flat_map(|pair| pair.map(|v| 0xf0 | (v >> 4)).repeat(4))
                .collect(),
            gx::texture::IA8 => y
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|tile| {
                    let bytes: Vec<_> = tile
                        .iter()
                        .flat_map(|&[even, odd]| [255, even, 255, odd].repeat(2))
                        .collect();
                    bytes.repeat(2)
                })
                .collect(),
            _ => unreachable!(),
        };
        let bytes = gx::texture::encode(format, 8, 8, &writeback.rgba);
        assert_eq!(bytes, packed, "intensity copy {i} (format {format})");
    }

    // IA8 uses the GPU copy directly while guest RAM still contains zeroes.
    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    let f = f32::to_bits;
    sample.xf(120, &[f(0.125), 0, 0, f(-3.0), 0, f(0.125), 0, f(-4.0)]);
    sample.bp(0x80, 0).bp(0x84, 0);
    sample.bp(0x88, 7 | (7 << 10) | (gx::texture::IA8 << 20));
    sample.bp(0x94, FILTERED_IA8 >> 5).bp(0x30, 7).bp(0x31, 7);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    sample.bp(0xc0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    sample.quad(24.0, 32.0, 32.0, 40.0, 0.5, [255; 4]);
    sample.bp(0x49, 24 | (32 << 10)).bp(0x4a, 15 | (7 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 1).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (16, 8));
    for (row, pair) in rows[1].into_iter().enumerate() {
        for (col, v) in pair.into_iter().enumerate() {
            let rgba = [v, v, v, 255];
            assert_eq!(px(&sampled, 24 + col, 32 + row), rgba);
            assert_eq!(sampled.depth[(32 + row) * 640 + 24 + col], 0x80_0000);
            let at = (row * 16 + col) * 4;
            assert_eq!(&xfb.rgba[at..at + 4], &rgba);
        }
    }
}

#[test]
fn gx_filtered_raw_channel_copies_preserve_packed_components() {
    let opts = Options {
        scale: 1.0,
        ..Default::default()
    };
    let r = match headless(opts) {
        Ok(r) => r,
        Err(error) => {
            eprintln!("skipped: no device ({error})");
            return;
        }
    };
    let mut rig = Rig {
        mem: Mem::new(Box::new(NullMmio)),
        gpu: Gpu::default(),
        r,
    };
    const FIRST_COPY: u32 = 0x3000;
    const XFB: u32 = 0x4000;
    let columns = [
        [
            [12, 60, 210, 255],
            [78, 24, 17, 255],
            [129, 241, 75, 255],
            [202, 108, 148, 255],
        ],
        [
            [190, 240, 26, 255],
            [17, 100, 180, 255],
            [80, 64, 26, 255],
            [124, 200, 251, 255],
        ],
    ];
    let mut source = setup();
    source.bp(0x43, 0).bp(0x40, 0x1f);
    for (column, rows) in columns.into_iter().enumerate() {
        let x = 8.0 + 4.0 * column as f32;
        for (row, rgba) in rows.into_iter().enumerate() {
            let y = 16.0 + row as f32;
            source.quad(x, y, x + 4.0, y + 1.0, 0.75, rgba);
        }
    }
    let before = rig.run(&source);

    // BP format bits, native texture format, and channels available to TEV.
    let formats = [
        (0x08, gx::texture::I8, 0, None),     // R8
        (0x18, gx::texture::I8, 1, None),     // G8
        (0x28, gx::texture::I8, 2, None),     // B8
        (0x38, gx::texture::IA8, 0, Some(1)), // RG8
        (0x48, gx::texture::IA8, 1, Some(2)), // GB8
    ];
    let addr = |i: usize| FIRST_COPY + i as u32 * 64;
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 8 | (16 << 10)).bp(0x4a, 7 | (3 << 10));
    copy.bp(0x53, 6 | (10 << 6) | (7 << 12) | (11 << 18));
    copy.bp(0x54, 14 | (3 << 6) | (13 << 12)); // 16 above, 32 center, 16 below.
    for (i, (control, _, _, alpha)) in formats.into_iter().enumerate() {
        let stride = if alpha.is_some() { 2 } else { 1 };
        copy.bp(0x4b, addr(i) >> 5).bp(0x4d, stride);
        copy.bp(0x52, 0x10000 | control | 3); // Raw color conversion, clamp both.
    }
    let after = rig.run(&copy);
    assert!(after.color == before.color && after.depth == before.depth);
    rig.r.finish().unwrap();
    let writebacks = rig.r.take_writebacks();
    // Full RGB8 after filtering. The first left red, for instance, is (3 * 12 + 78) / 4 = 28.
    let filtered = [
        [[28, 51, 161], [74, 87, 79], [134, 153, 78], [183, 141, 129]],
        [
            [146, 205, 64],
            [76, 126, 103],
            [75, 107, 120],
            [113, 166, 194],
        ],
    ];
    assert_eq!(writebacks.len(), formats.len());
    for (i, (writeback, (_, format, color, alpha))) in writebacks.iter().zip(formats).enumerate() {
        assert_eq!(
            (
                writeback.addr,
                writeback.width,
                writeback.height,
                writeback.tex_format
            ),
            (addr(i), 8, 4, format)
        );
        let mut packed = Vec::new();
        if let Some(alpha) = alpha {
            // Two 4x4 tiles. The bytes of a texel are G,R for RG8 and B,G for GB8.
            for rows in filtered {
                for rgb in rows {
                    packed.extend([rgb[alpha], rgb[color]].repeat(4));
                }
            }
        } else {
            // One 8x4 tile, with both colored stripes in each row.
            let [left, right] = filtered;
            for (left, right) in left.into_iter().zip(right) {
                packed.extend([left[color]; 4]);
                packed.extend([right[color]; 4]);
            }
        }
        assert_eq!(
            gx::texture::encode(format, 8, 4, &writeback.rgba),
            packed,
            "copy format {}",
            i + 8
        );
    }

    // Sample each cached copy, displaying the second byte plane via TEV's texture-alpha input.
    let panels = [
        (0, false),
        (1, false),
        (2, false),
        (3, false),
        (3, true),
        (4, false),
        (4, true),
    ];
    let mut sample = setup();
    sample.bp(0x43, 0).bp(0x40, 0x1f);
    texgen(&mut sample);
    sample.bp(0x80, 0).bp(0x84, 0).bp(0x30, 7).bp(0x31, 3);
    sample.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    let f = f32::to_bits;
    for (panel, (i, use_alpha)) in panels.into_iter().enumerate() {
        let x = 32.0 + 8.0 * panel as f32;
        sample.xf(120, &[f(0.125), 0, 0, f(-x / 8.0), 0, f(0.25), 0, f(-12.0)]);
        sample.bp(0x88, 7 | (3 << 10) | (formats[i].1 << 20));
        sample.bp(0x94, addr(i) >> 5);
        let tev_input = if use_alpha { 9 } else { 8 };
        sample.bp(
            0xc0,
            (15 << 12) | (15 << 8) | (15 << 4) | tev_input | (1 << 19),
        );
        sample.quad(x, 48.0, x + 8.0, 52.0, 0.5, [255; 4]);
    }
    sample.bp(0x49, 32 | (48 << 10)).bp(0x4a, 63 | (3 << 10));
    sample.bp(0x4b, XFB >> 5).bp(0x4d, 4).bp(0x52, 1 << 14);
    let sampled = rig.run(&sample);
    let xfb = rig
        .r
        .xfb_snapshot(render::XfbSelection::Exact(XFB))
        .unwrap()
        .unwrap();
    assert_eq!((xfb.width, xfb.height), (64, 4));
    for (panel, (i, use_alpha)) in panels.into_iter().enumerate() {
        let (_, _, color, alpha) = formats[i];
        let component = if use_alpha { alpha.unwrap() } else { color };
        for (column, rows) in filtered.into_iter().enumerate() {
            let x = 33 + 8 * panel + 4 * column;
            for (row, rgb) in rows.into_iter().enumerate() {
                let v = rgb[component];
                let rgba = [v, v, v, 255];
                assert_eq!(
                    px(&sampled, x, 48 + row),
                    rgba,
                    "cached component panel {panel}"
                );
                assert_eq!(sampled.depth[(48 + row) * 640 + x], 0x80_0000);
                let offset = row * 64 * 4 + (x - 32) * 4;
                assert_eq!(
                    xfb.rgba[offset..offset + 4],
                    rgba,
                    "XFB component panel {panel}"
                );
            }
        }
    }
}

#[test]
fn gx_depth_before_alpha_retains_rejected_raster_depth() {
    let Some(mut rig) = rig() else { return };
    let blue = [0, 0, 255, 255];
    let red = [255, 0, 0, 255];
    let rejected_red = [255, 0, 0, 64];
    let green = [0, 255, 0, 255];
    let lanes = [
        ("depth after alpha", 0x01, 0x13, 0x18, red, false),
        ("depth before alpha", 0x41, 0x13, 0x18, red, true),
        ("depth updates disabled", 0x41, 0x03, 0x18, red, false),
        (
            "logic XOR after alpha",
            0x01,
            0x13,
            0x601a,
            [255, 0, 255, 0],
            false,
        ),
        (
            "logic XOR before alpha",
            0x41,
            0x13,
            0x601a,
            [255, 0, 255, 0],
            true,
        ),
        (
            "source alpha blend before alpha",
            0x41,
            0x13,
            0x4b9,
            red,
            true,
        ),
    ];
    let mut stream = setup();
    stream
        .bp(0x40, 0x1f) // Depth always, updates enabled.
        .quad(16.0, 16.0, 208.0, 40.0, 0.75, blue)
        .quad(16.0, 32.0, 208.0, 40.0, 0.125, blue);
    stream.bp(0xf3, (4 << 16) | (7 << 19) | 128); // Alpha > 128.
    for (index, &(_, pe, z, blend, _, _)) in lanes.iter().enumerate() {
        let x = 16.0 + index as f32 * 32.0;
        stream
            .bp(0x43, pe)
            .bp(0x40, z)
            .bp(0x41, blend)
            .quad(x, 16.0, x + 28.0, 24.0, 0.25, rejected_red)
            .quad(x, 24.0, x + 28.0, 40.0, 0.25, red);
    }
    let depth = |s: &render::EfbSnapshot, x: usize, y: usize| s.depth[y * 640 + x];
    let result = rig.run(&stream);
    for (index, &(label, _, z, _, accepted, writes_rejected)) in lanes.iter().enumerate() {
        let x = 28 + index * 32;
        assert_eq!(px(&result, x, 20), blue, "{label}: rejected color");
        assert_eq!(
            depth(&result, x, 20),
            if writes_rejected {
                0x40_0000
            } else {
                0xc0_0000
            },
            "{label}: rejected depth",
        );
        assert_eq!(px(&result, x, 28), accepted, "{label}: accepted color");
        assert_eq!(
            depth(&result, x, 28),
            if z & 0x10 != 0 { 0x40_0000 } else { 0xc0_0000 },
            "{label}: accepted depth",
        );
        assert_eq!(px(&result, x, 36), blue, "{label}: occluded color");
        assert_eq!(depth(&result, x, 36), 0x20_0000, "{label}: occluded depth");
    }

    // A later, fully opaque draw passes only where alpha rejection left the old depth.
    let mut probe = Stream(Vec::new());
    probe
        .bp(0x43, 1)
        .bp(0x41, 0x18)
        .bp(0x40, 0x13)
        .bp(0xf3, (7 << 16) | (7 << 19))
        .quad(16.0, 16.0, 208.0, 24.0, 0.5, green);
    let result = rig.run(&probe);
    for (index, &(label, _, _, _, _, writes_rejected)) in lanes.iter().enumerate() {
        let x = 28 + index * 32;
        let (color, z) = if writes_rejected {
            (blue, 0x40_0000)
        } else {
            (green, 0x80_0000)
        };
        assert_eq!(px(&result, x, 20), color, "{label}: subsequent color");
        assert_eq!(depth(&result, x, 20), z, "{label}: subsequent depth");
    }
}

#[test]
fn gx_field_mask_gates_native_efb_rows_and_raster_depth_after_restore() {
    use guest_mem::snap::{Snap, Snapshot};
    use gx::thread::GpuPort;

    let Some(mut rig) = rig() else { return };
    let mut port = GpuPort::default();
    let draw = |rig: &mut Rig, port: &mut GpuPort, stream: &Stream| {
        port.feed(&stream.0, &rig.mem, &mut Vec::new());
        port.request_output();
        let output = port.finish_output();
        rig.r
            .render(&output, &output.vertices, true, 0, 0, 0)
            .unwrap();
        rig.r.efb_snapshot().unwrap()
    };
    let blue = [0, 0, 255, 255];
    let red = [255, 0, 0, 255];
    let green = [0, 255, 0, 255];
    let white = [255; 4];
    let depth = |s: &render::EfbSnapshot, x, y| s.depth[y * 640 + x];
    let mut stream = setup();
    stream
        .bp(0x40, 0x1f)
        .quad(16.0, 31.0, 48.0, 39.0, 0.75, blue);
    let base = draw(&mut rig, &mut port, &stream);
    for y in 31..39 {
        assert_eq!(px(&base, 32, y), blue);
        assert_eq!(depth(&base, 32, y), 0xc0_0000);
    }

    // A legacy register packet without an active field mask still renders both
    // fields. A partial BP update then clears just the odd enable bit.
    let mut save = Snap::saver();
    port.snap(&mut save);
    let mut load = Snap::loader(save.into_bytes());
    port.snap(&mut load);
    load.finish().unwrap();
    stream.0.clear();
    stream
        .bp(0xfe, 1)
        .bp(0x44, 0)
        .quad(16.0, 31.0, 48.0, 39.0, 0.5, red);
    let even = draw(&mut rig, &mut port, &stream);
    for y in 31..39 {
        let (color, z) = if y % 2 == 0 {
            (red, 0x80_0000)
        } else {
            (blue, 0xc0_0000)
        };
        assert_eq!(px(&even, 32, y), color, "even-mask color at y={y}");
        assert_eq!(depth(&even, 32, y), z, "even-mask depth at y={y}");
    }
    assert_eq!(px(&even, 15, 34), px(&base, 15, 34));
    assert_eq!(depth(&even, 15, 34), depth(&base, 15, 34));

    stream.0.clear();
    stream
        .bp(0x44, 1)
        .quad(16.0, 31.0, 48.0, 39.0, 0.375, green);
    let odd = draw(&mut rig, &mut port, &stream);
    for y in 31..39 {
        let (color, z) = if y % 2 == 0 {
            (red, 0x80_0000)
        } else {
            (green, 0x60_0000)
        };
        assert_eq!(px(&odd, 32, y), color, "odd-mask color at y={y}");
        assert_eq!(depth(&odd, 32, y), z, "odd-mask depth at y={y}");
    }

    // Save the enabled field before submitting a depth-writing draw, then
    // restore into the threaded decoder.
    stream.0.clear();
    stream.bp(0x44, 2).bp(0x43, 0x41);
    port.feed(&stream.0, &rig.mem, &mut Vec::new());
    let mut save = Snap::saver();
    port.snap(&mut save);
    let mut resumed = GpuPort::default();
    resumed.start_thread(rig.mem.view(), || {});
    let mut load = Snap::loader(save.into_bytes());
    resumed.snap(&mut load);
    load.finish().unwrap();
    stream.0.clear();
    stream.quad(16.0, 31.0, 48.0, 39.0, 0.25, white);
    let restored = draw(&mut rig, &mut resumed, &stream);
    for y in 31..39 {
        let (color, z) = if y % 2 == 0 {
            (white, 0x40_0000)
        } else {
            (green, 0x60_0000)
        };
        assert_eq!(px(&restored, 32, y), color, "restored field color at y={y}");
        assert_eq!(depth(&restored, 32, y), z, "restored field depth at y={y}");
    }

    // Early depth still writes on alpha rejection, but the field scissor
    // must suppress even that hardware write on the disabled rows.
    stream.0.clear();
    stream.bp(0xf3, 0).quad(16.0, 31.0, 48.0, 39.0, 0.125, red);
    let early = draw(&mut rig, &mut resumed, &stream);
    assert!(
        early.color == restored.color,
        "alpha rejection must preserve color"
    );
    for y in 31..39 {
        let z = if y % 2 == 0 { 0x20_0000 } else { 0x60_0000 };
        assert_eq!(depth(&early, 32, y), z, "early field depth at y={y}");
    }

    stream.0.clear();
    stream
        .bp(0x44, 0)
        .bp(0x43, 1)
        .bp(0xf3, (7 << 16) | (7 << 19));
    stream.quad(16.0, 31.0, 48.0, 39.0, 0.0625, white);
    let neither = draw(&mut rig, &mut resumed, &stream);
    assert!(neither.color == early.color && neither.depth == early.depth);
    stream.0.clear();
    stream
        .bp(0x44, 3)
        .quad(16.0, 31.0, 48.0, 39.0, 0.125, white);
    let both = draw(&mut rig, &mut resumed, &stream);
    for y in 31..39 {
        assert_eq!(px(&both, 32, y), white);
        assert_eq!(depth(&both, 32, y), 0x20_0000);
    }
}

#[test]
fn gx_field_mask_clips_native_layout_rows() {
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{Raster, Rect};

    let Some(mut rig) = rig() else { return };
    let archive_bytes = host_picture::solid_picture_archive();
    let archive = U8::parse(&archive_bytes).unwrap();
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let clip = Rect {
        x: 64,
        y: 65,
        w: 24,
        h: 23,
    };
    let mut port = GpuPort::default();
    port.start_thread(rig.mem.view(), || {});
    let layout = port
        .load_rlyt_layout(
            &archive,
            b"pack/blyt/plate.brlyt",
            b"pack",
            Raster {
                blend: 8,
                zmode: 0x1f,
                cull: 0,
                efb_alpha: true,
            },
        )
        .unwrap();
    let output = |rig: &mut Rig, port: &mut GpuPort| {
        port.request_output();
        let output = port.finish_output();
        rig.r
            .render(&output, &output.vertices, true, 0, 0, 0)
            .unwrap();
        rig.r.efb_snapshot().unwrap()
    };
    let mut background = setup();
    background
        .bp(0x44, 3)
        .bp(0x40, 0x1f)
        .quad(64.0, 65.0, 88.0, 88.0, 0.75, [0, 0, 255, 255]);
    port.feed(&background.0, &rig.mem, &mut Vec::new());
    let base = output(&mut rig, &mut port);
    assert!(port.submit_rlyt_layout(&layout, efb, clip, 0.375).unwrap());
    let reference = output(&mut rig, &mut port);
    for y in 65..88usize {
        assert_ne!(px(&base, 72, y), px(&reference, 72, y));
    }
    // Repaint the same background, then apply the current FIFO mask to a
    // native packet submitted between complete FIFO commands.
    port.feed(&background.0, &rig.mem, &mut Vec::new());
    let reset = output(&mut rig, &mut port);
    assert!(reset.color == base.color && reset.depth == base.depth);
    let mut mask = Stream(Vec::new());
    mask.bp(0x44, 1);
    port.feed(&mask.0, &rig.mem, &mut Vec::new());
    assert!(port.submit_rlyt_layout(&layout, efb, clip, 0.375).unwrap());
    let masked = output(&mut rig, &mut port);
    for y in 0..528 {
        let expected = if y % 2 == 1 { &reference } else { &base };
        let depth_row = y * 640..(y + 1) * 640;
        let color_row = y * 640 * 4..(y + 1) * 640 * 4;
        assert!(
            masked.color[color_row.clone()] == expected.color[color_row],
            "row {y} color"
        );
        assert!(
            masked.depth[depth_row.clone()] == expected.depth[depth_row],
            "row {y} depth"
        );
    }
}

#[test]
fn gx_field_mask_blends_once_per_reduced_scale_pixel() {
    let Ok(mut renderer) = headless(Options {
        scale: 0.25,
        ..Default::default()
    }) else {
        eprintln!("skipped: no device");
        return;
    };
    let mem = Mem::new(Box::new(NullMmio));
    let mut gpu = Gpu::default();
    let snapshot = |renderer: &mut Renderer, gpu: &mut Gpu, mask| {
        let mut stream = setup();
        stream
            .bp(0x44, 3)
            .quad(0.0, 0.0, 16.0, 16.0, 0.75, [0, 0, 0, 255])
            .bp(0x44, mask)
            .bp(0x41, 1 | 8 | (1 << 5) | (1 << 8))
            .quad(0.0, 0.0, 16.0, 16.0, 0.5, [32, 0, 0, 255]);
        gpu.feed(&stream.0, &mem, &mut Vec::new());
        let out = gpu.take_output();
        renderer.render(&out, &out.vertices, true, 0, 0, 0).unwrap();
        renderer.efb_snapshot().unwrap()
    };
    let reference = snapshot(&mut renderer, &mut gpu, 3);
    assert!(near(px(&reference, 8, 8), [32, 0, 0, 255]));
    // At quarter scale the established round-to-nearest edge mapping gives
    // representative output rows to native rows 1, 5, 9, and 13.
    let odd = snapshot(&mut renderer, &mut gpu, 1);
    assert!(
        odd.color == reference.color,
        "collapsed odd rows must not blend twice"
    );
    let even = snapshot(&mut renderer, &mut gpu, 2);
    for y in 0..16 {
        assert_eq!(px(&even, 8, y), [0, 0, 0, 255], "collapsed even row {y}");
    }
}

#[test]
fn native_layout_and_mesh_match_textured_fifo_pixels() {
    use gx::host_layout::{Quad, Viewport};
    use gx::host_mesh::{MeshVertex, Transform};
    use gx::{Cmd, Output, Rect};

    let Some(mut fifo) = rig() else { return };
    let crop = Rect {
        x: 8,
        y: 16,
        w: 64,
        h: 56,
    };
    // One 8x8 I8 texture with two vertical bands, repeated across its rows.
    let row = [40, 40, 40, 40, 220, 220, 220, 220];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&row.repeat(8));

    let mut stream = setup();
    texture(&mut stream, 0, TEX0, 1);
    texgen(&mut stream);
    stream.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    stream.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    stream.bp(0x40, 1 | (7 << 1) | 0x10); // Always pass depth testing and write depth.
    stream.bp(0x20, (crop.y + 342) | ((crop.x + 342) << 12));
    stream.bp(
        0x21,
        (crop.y + crop.h - 1 + 342) | ((crop.x + crop.w - 1 + 342) << 12),
    );
    stream.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255; 4]);
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let output = fifo.gpu.take_output();
    let [Cmd::Draw(draw)] = output.cmds.as_slice() else {
        panic!("expected one reference draw")
    };
    assert_eq!(draw.scissor, crop);
    fifo.r
        .render(&output, &output.vertices, true, 0, 0, 0)
        .unwrap();
    let reference = fifo.r.efb_snapshot().unwrap();
    assert_eq!(px(&reference, 20, 20), [40, 40, 40, 255]);
    assert_eq!(px(&reference, 44, 20), [220, 220, 220, 255]);
    assert_eq!(px(&reference, 7, 20), [0, 0, 0, 255]);
    assert_eq!(px(&reference, 64, 20), [0, 0, 0, 255]);
    assert_eq!(reference.depth[20 * 640 + 20], 0x80_0000);
    assert_eq!(reference.depth[20 * 640 + 7], 0xff_ffff);

    let new_output = || Output {
        new_textures: output.new_textures.clone(),
        ..Output::default()
    };
    let same_pixels = |label: &str, host: &Output| {
        let mut renderer = headless(Options {
            scale: 2.0,
            ..Default::default()
        })
        .unwrap();
        renderer
            .render(host, &host.vertices, true, 0, 0, 0)
            .unwrap();
        let actual = renderer.efb_snapshot().unwrap();
        assert!(
            actual.color == reference.color,
            "{label} and FIFO color readbacks differ"
        );
        assert!(
            actual.depth == reference.depth,
            "{label} and FIFO depth readbacks differ"
        );
    };

    let shading = output.shadings[draw.shading as usize];
    let mut layout = new_output();
    layout
        .append_layout_quad(
            Viewport {
                logical_size: [640.0, 528.0],
                pixels: Rect {
                    x: 0,
                    y: 0,
                    w: 640,
                    h: 528,
                },
            },
            Quad {
                bounds: [[0.0, 0.0], [64.0, 64.0]],
                uv: [[0.0, 0.0], [1.0, 1.0]],
                color: [1.0; 4],
                depth: 0.5,
            },
            shading,
            draw.raster,
            crop,
        )
        .unwrap();
    same_pixels("native layout", &layout);

    let vertices = [
        ([1.0, 2.0, 1.0], [0.0, 0.0, 1.0]),
        ([1.0, 0.0, 1.0], [1.0, 0.0, 1.0]),
        ([5.0, 0.0, 1.0], [1.0, 1.0, 1.0]),
        ([5.0, 2.0, 1.0], [0.0, 1.0, 1.0]),
    ]
    .map(|(position, uv)| {
        let mut tex = [[0.0; 3]; 8];
        tex[0] = uv;
        MeshVertex {
            position,
            color: [[1.0; 4], [0.0; 4]],
            tex,
        }
    });
    // (x, y, z) becomes (64 - 32y, 16x - 16, 0.75z - 0.25).
    // The projection maps those EFB pixels into homogeneous clip space with w = 2.
    let transform = Transform {
        model_to_view: [
            [0.0, -32.0, 0.0, 64.0],
            [16.0, 0.0, 0.0, -16.0],
            [0.0, 0.0, 0.75, -0.25],
        ],
        view_to_clip: [
            [1.0 / 160.0, 0.0, 0.0, -2.0],
            [0.0, 1.0 / 132.0, 0.0, -2.0],
            [0.0, 0.0, 2.0, 0.0],
            [0.0, 0.0, 0.0, 2.0],
        ],
    };
    let mut mesh = new_output();
    mesh.append_host_mesh(
        &vertices,
        &[[0, 1, 2], [0, 2, 3]],
        &transform,
        shading,
        draw.raster,
        crop,
    )
    .unwrap();
    assert!(mesh.vertices.iter().all(|vertex| vertex.pos[3] == 2.0));
    same_pixels("native mesh", &mesh);
}

#[test]
fn mixed_native_and_fifo_draws_reach_the_copy_in_order() {
    use gx::host_layout::{Quad, Viewport};
    use gx::{Cmd, Raster, Rect};

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const BLACK: [u8; 4] = [0, 0, 0, 255];
    const COPY_ADDR: u32 = 0x3000;
    const COPY_WIDTH: u32 = 32;
    const COPY_HEIGHT: u32 = 16;
    const FOREGROUND_ZMODE: u32 = 1 | (7 << 1) | 0x10;

    let Some(mut fifo) = rig() else { return };
    let background = || {
        let mut s = setup();
        s.quad(0.0, 0.0, 16.0, 16.0, 0.5, RED);
        s
    };
    let copy = |s: &mut Stream| {
        s.bp(0x49, 0)
            .bp(0x4A, (COPY_WIDTH - 1) | ((COPY_HEIGHT - 1) << 10))
            .bp(0x4B, COPY_ADDR >> 5)
            .bp(0x52, 4 << 4); // RGB565
    };
    let mut stream = background();
    stream.bp(0x40, FOREGROUND_ZMODE);
    stream.quad(8.0, 0.0, 24.0, 16.0, 0.25, BLUE);
    copy(&mut stream);
    let reference = fifo.run(&stream);
    assert_eq!(px(&reference, 2, 2), RED);
    assert_eq!(
        px(&reference, 10, 2),
        BLUE,
        "blue overwrites red in the overlap"
    );
    assert_eq!(px(&reference, 20, 2), BLUE);
    assert_eq!(px(&reference, 26, 2), BLACK);
    fifo.r.finish().unwrap();
    let fifo_copies = fifo.r.take_writebacks();
    let [expected] = fifo_copies.as_slice() else {
        panic!("expected one FIFO writeback")
    };
    assert_eq!(
        (
            expected.addr,
            expected.tex_format,
            expected.width,
            expected.height,
            expected.stride
        ),
        (COPY_ADDR, gx::texture::RGB565, COPY_WIDTH, COPY_HEIGHT, 0)
    );
    let expected_row: Vec<u8> = (0..COPY_WIDTH)
        .flat_map(|x| {
            if x < 8 {
                RED
            } else if x < 24 {
                BLUE
            } else {
                BLACK
            }
        })
        .collect();
    assert_eq!(expected.rgba, expected_row.repeat(COPY_HEIGHT as usize));

    let mut mixed = rig().expect("initialize mixed draw renderer");
    let mut stream = background();
    copy(&mut stream);
    mixed.gpu.feed(&stream.0, &mixed.mem, &mut Vec::new());
    let mut candidate = mixed.gpu.take_output();
    let [Cmd::Draw(background), Cmd::CopyTex(_)] = candidate.cmds.as_slice() else {
        panic!("expected one decoded draw and one decoded copy")
    };
    let shading = candidate.shadings[background.shading as usize];
    let raster = Raster {
        zmode: FOREGROUND_ZMODE,
        ..background.raster
    };
    let scissor = background.scissor;
    let original_copy = candidate.cmds.pop().unwrap();
    candidate
        .append_layout_quad(
            Viewport {
                logical_size: [gx::EFB_WIDTH, gx::EFB_HEIGHT],
                pixels: Rect {
                    x: 0,
                    y: 0,
                    w: render::EFB_W,
                    h: render::EFB_H,
                },
            },
            Quad {
                bounds: [[8.0, 0.0], [24.0, 16.0]],
                uv: [[0.0, 0.0], [1.0, 1.0]],
                color: [0.0, 0.0, 1.0, 1.0],
                depth: 0.25,
            },
            shading,
            raster,
            scissor,
        )
        .unwrap();
    candidate.cmds.push(original_copy);
    mixed
        .r
        .render(&candidate, &candidate.vertices, true, 0, 0, 0)
        .unwrap();
    let actual = mixed.r.efb_snapshot().unwrap();
    assert_eq!(px(&actual, 10, 2), BLUE);
    assert!(
        actual.color == reference.color,
        "mixed and FIFO color differ"
    );
    assert!(
        actual.depth == reference.depth,
        "mixed and FIFO depth differ"
    );

    mixed.r.finish().unwrap();
    let mixed_copies = mixed.r.take_writebacks();
    let [actual] = mixed_copies.as_slice() else {
        panic!("expected one mixed writeback")
    };
    assert_eq!(
        (
            actual.addr,
            actual.tex_format,
            actual.width,
            actual.height,
            actual.stride,
            actual.ram_hash
        ),
        (
            expected.addr,
            expected.tex_format,
            expected.width,
            expected.height,
            expected.stride,
            expected.ram_hash
        )
    );
    let overlap = ((2 * COPY_WIDTH + 10) * 4) as usize;
    assert_eq!(
        &actual.rgba[overlap..overlap + 4],
        &BLUE,
        "the copy must see the native draw in the overlap"
    );
    assert!(actual.rgba == expected.rgba, "mixed and FIFO copies differ");
}

#[test]
fn native_panes_match_fifo_clip_order_and_visibility() {
    use gx::host_layout::{Pane, PaneQuad, Quad, Viewport};
    use gx::{Cmd, Draw, Output, Rect};

    let Some(mut fifo) = rig() else { return };
    let row = [40, 40, 40, 40, 220, 220, 220, 220];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&row.repeat(8));

    let mut stream = setup();
    texture(&mut stream, 0, TEX0, 1);
    texgen(&mut stream);
    stream.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    stream.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    stream.bp(0x40, 1 | (7 << 1) | 0x10);
    // Ancestor clips intersect at [16, 20]..[56, 48] in EFB pixels.
    stream.bp(0x20, (20 + 342) | ((16 + 342) << 12));
    stream.bp(0x21, (47 + 342) | ((55 + 342) << 12));
    stream.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255; 4]);
    stream
        .bp(0x28, 0)
        .bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 10 | (1 << 19));
    stream.quad(28.0, 28.0, 48.0, 40.0, 0.25, [255, 0, 0, 255]);
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(textured), Cmd::Draw(solid)] = reference.cmds.as_slice() else {
        panic!("expected a textured draw followed by a solid draw")
    };
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();

    let viewport = Viewport {
        logical_size: [gx::EFB_WIDTH, gx::EFB_HEIGHT],
        pixels: Rect {
            x: 0,
            y: 0,
            w: render::EFB_W,
            h: render::EFB_H,
        },
    };
    let root = Pane {
        parent: None,
        offset: [8.0, 12.0],
        clip: Some([[0.0, 4.0], [48.0, 36.0]]),
        visible: true,
        content: None,
    };
    let content = |draw: &Draw, size, color, depth| PaneQuad {
        quad: Quad {
            bounds: [[0.0; 2], size],
            uv: [[0.0; 2], [1.0; 2]],
            color,
            depth,
        },
        shading: &reference.shadings[draw.shading as usize],
        raster: draw.raster,
    };
    let panes = [
        root,
        Pane {
            parent: Some(0),
            offset: [12.0, 4.0],
            clip: Some([[-4.0, 4.0], [44.0, 40.0]]),
            ..root
        },
        Pane {
            parent: Some(1),
            offset: [-20.0, -16.0],
            clip: None,
            content: Some(content(textured, [64.0; 2], [1.0; 4], 0.5)),
            ..root
        },
        Pane {
            parent: Some(1),
            offset: [8.0, 12.0],
            clip: None,
            content: Some(content(solid, [20.0, 12.0], [1.0, 0.0, 0.0, 1.0], 0.25)),
            ..root
        },
        Pane {
            parent: Some(1),
            offset: [24.0, 4.0],
            clip: None,
            visible: false,
            content: Some(content(solid, [12.0, 8.0], [0.0, 1.0, 0.0, 1.0], 0.125)),
        },
    ];
    let mut output = Output {
        new_textures: reference.new_textures.clone(),
        ..Output::default()
    };
    output
        .append_layout_panes(viewport, &panes, viewport.pixels)
        .unwrap();
    let mut native = rig().expect("initialize native pane renderer");
    native
        .r
        .render(&output, &output.vertices, true, 0, 0, 0)
        .unwrap();
    let actual = native.r.efb_snapshot().unwrap();
    for (x, y, color, depth) in [
        (12, 24, [0, 0, 0, 255], 0xff_ffff),    // outside the inner clip
        (56, 22, [0, 0, 0, 255], 0xff_ffff),    // outside the outer clip
        (20, 22, [40, 40, 40, 255], 0x80_0000), // dark texture band
        (31, 22, [40, 40, 40, 255], 0x80_0000), // original texture seam, left side
        (32, 22, [220, 220, 220, 255], 0x80_0000), // original texture seam, right side
        (44, 22, [220, 220, 220, 255], 0x80_0000), // hidden green leaves the bright band
        (36, 32, [255, 0, 0, 255], 0x40_0000),  // later sibling covers texture
    ] {
        for snapshot in [&expected, &actual] {
            assert_eq!(px(snapshot, x, y), color, "color at ({x}, {y})");
            assert_eq!(
                snapshot.depth[y * render::EFB_W as usize + x],
                depth,
                "depth at ({x}, {y})"
            );
        }
    }
    assert!(
        actual.color == expected.color,
        "native pane and FIFO color differ"
    );
    assert!(
        actual.depth == expected.depth,
        "native pane and FIFO depth differ"
    );
}

#[test]
fn native_atlas_batch_matches_fifo_clip_and_overlap() {
    use gx::host_layout::{Quad, Viewport};
    use gx::{Cmd, Output, Rect};

    let Some(mut fifo) = rig() else { return };
    let crop = Rect {
        x: 16,
        y: 16,
        w: 48,
        h: 32,
    };
    let row = [32, 64, 96, 128, 160, 192, 224, 255];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&row.repeat(8));
    let mut stream = setup();
    texture(&mut stream, 0, TEX0, 1);
    texgen(&mut stream);
    stream.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    stream.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    stream.bp(0x40, 1 | (7 << 1) | 0x10);
    stream.bp(0x20, (crop.y + 342) | ((crop.x + 342) << 12));
    stream.bp(
        0x21,
        (crop.y + crop.h - 1 + 342) | ((crop.x + crop.w - 1 + 342) << 12),
    );
    stream.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255; 4]);
    // The foreground samples just the first two atlas columns.
    let f = f32::to_bits;
    stream.xf(
        120,
        &[
            f(1.0 / 128.0),
            0,
            0,
            f(-40.0 / 128.0),
            0,
            f(1.0 / 16.0),
            0,
            f(-24.0 / 16.0),
        ],
    );
    stream.quad(40.0, 24.0, 72.0, 40.0, 0.25, [255; 4]);
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let Some(Cmd::Draw(draw)) = reference.cmds.first() else {
        panic!("expected a FIFO draw")
    };
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();

    let viewport = Viewport {
        logical_size: [gx::EFB_WIDTH, gx::EFB_HEIGHT],
        pixels: Rect {
            x: 0,
            y: 0,
            w: render::EFB_W,
            h: render::EFB_H,
        },
    };
    let background = Quad {
        bounds: [[0.0; 2], [64.0; 2]],
        uv: [[0.0; 2], [1.0; 2]],
        color: [1.0; 4],
        depth: 0.5,
    };
    let foreground = Quad {
        bounds: [[40.0, 24.0], [72.0, 40.0]],
        uv: [[0.0; 2], [0.25, 1.0]],
        depth: 0.25,
        ..background
    };
    let mut batch = Output {
        new_textures: reference.new_textures.clone(),
        ..Output::default()
    };
    batch
        .append_layout_quads(
            viewport,
            &[background, foreground],
            reference.shadings[draw.shading as usize],
            draw.raster,
            crop,
        )
        .unwrap();
    let [Cmd::Draw(draw)] = batch.cmds.as_slice() else {
        panic!("expected one batched draw")
    };
    assert_eq!((draw.count, draw.scissor, batch.draw_ops), (12, crop, 1));
    let mut native = rig().expect("initialize atlas batch renderer");
    native
        .r
        .render(&batch, &batch.vertices, true, 0, 0, 0)
        .unwrap();
    let actual = native.r.efb_snapshot().unwrap();

    for (x, y, value, depth) in [
        (15, 20, 0, 0xff_ffff),
        (31, 20, 128, 0x80_0000),
        (32, 20, 160, 0x80_0000),
        (55, 32, 32, 0x40_0000),
        (56, 32, 64, 0x40_0000),
        (64, 32, 0, 0xff_ffff),
    ] {
        for snapshot in [&expected, &actual] {
            assert_eq!(
                px(snapshot, x, y),
                [value, value, value, 255],
                "color at ({x}, {y})"
            );
            assert_eq!(
                snapshot.depth[y * render::EFB_W as usize + x],
                depth,
                "depth at ({x}, {y})"
            );
        }
    }
    assert!(
        actual.color == expected.color,
        "atlas batch and FIFO color differ"
    );
    assert!(
        actual.depth == expected.depth,
        "atlas batch and FIFO depth differ"
    );
}

#[test]
fn xfb_readback_preserves_copy_and_vi_selection_after_efb_clear() {
    use render::{XfbSelection, XfbSnapshot};

    const FIRST: u32 = 0x3000;
    const SECOND: u32 = 0x4000;
    const MISSING: u32 = 0x5000;
    const RED: [u8; 4] = [255, 0, 0, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const YELLOW: [u8; 4] = [255, 255, 0, 255];

    let Some(mut g) = rig() else { return };
    for mode in [XfbSelection::Exact(FIRST), XfbSelection::Presented(FIRST)] {
        assert!(g.r.xfb_snapshot(mode).unwrap().is_none());
    }
    let stream = |addr, left, right| {
        let mut s = setup();
        s.bp(0x40, 1 | (7 << 1) | 0x10);
        s.quad(16.0, 24.0, 40.0, 48.0, 0.5, left);
        s.quad(40.0, 24.0, 64.0, 48.0, 0.25, right);
        s.bp(0x49, 16 | (24 << 10)).bp(0x4A, 47 | (23 << 10));
        s.bp(0x4B, addr >> 5);
        s.bp(0x4F, 0xff00).bp(0x50, 0).bp(0x51, 0xff_ffff);
        s.bp(0x52, (1 << 14) | (1 << 11)); // Copy to XFB, then clear EFB.
        s
    };
    let pixel = |s: &XfbSnapshot, x: usize, y: usize| {
        let index = (y * s.width as usize + x) * 4;
        <[u8; 4]>::try_from(&s.rgba[index..index + 4]).unwrap()
    };
    let first_efb = g.run(&stream(FIRST, RED, GREEN));
    let first =
        g.r.xfb_snapshot(XfbSelection::Exact(FIRST))
            .unwrap()
            .unwrap();
    let second_efb = g.run(&stream(SECOND, BLUE, YELLOW));
    let second =
        g.r.xfb_snapshot(XfbSelection::Exact(SECOND))
            .unwrap()
            .unwrap();
    assert_eq!(px(&first_efb, 20, 30), [0, 0, 0, 255]);
    assert_eq!(first_efb.depth[30 * render::EFB_W as usize + 20], 0xff_ffff);
    assert!(first_efb.color == second_efb.color);
    assert!(first_efb.depth == second_efb.depth);

    for (image, addr, left, right) in [(&first, FIRST, RED, GREEN), (&second, SECOND, BLUE, YELLOW)]
    {
        assert_eq!(
            (image.addr, image.used_fallback, image.width, image.height),
            (addr, false, 96, 48)
        );
        assert_eq!(image.rgba.len(), 96 * 48 * 4);
        assert_eq!(pixel(image, 8, 8), left);
        assert_eq!(pixel(image, 47, 24), left);
        assert_eq!(pixel(image, 48, 24), right);
        assert_eq!(pixel(image, 70, 30), right);
    }
    assert_ne!(first.rgba, second.rgba);

    let selected =
        g.r.xfb_snapshot(XfbSelection::Presented(FIRST))
            .unwrap()
            .unwrap();
    assert_eq!((selected.addr, selected.used_fallback), (FIRST, false));
    assert_eq!(selected.rgba, first.rgba);
    assert!(g
        .r
        .xfb_snapshot(XfbSelection::Exact(MISSING))
        .unwrap()
        .is_none());
    let fallback =
        g.r.xfb_snapshot(XfbSelection::Presented(MISSING))
            .unwrap()
            .unwrap();
    assert_eq!((fallback.addr, fallback.used_fallback), (SECOND, true));
    assert_eq!(fallback.rgba, second.rgba);
}

#[test]
fn native_position_palette_matches_indexed_fifo_pixels() {
    use gx::host_mesh::{MeshVertex, PositionPalette};
    use gx::{Cmd, Output};

    let Some(mut fifo) = rig() else { return };
    let matrices = [
        [
            [1.0f32, 0.0, 0.0, 16.0],
            [0.0, 2.0, 0.0, 16.0],
            [0.0, 0.0, 1.0, 0.5],
        ],
        [
            [0.0, -1.0, 0.0, 80.0],
            [2.0, 0.0, 0.0, 16.0],
            [0.0, 0.0, 0.5, 0.5],
        ],
    ];
    let mut stream = setup();
    stream.cp(0x50, 1 | (1 << 9) | (1 << 13));
    stream.xf(
        0,
        matrices[0].map(|row| row.map(f32::to_bits)).as_flattened(),
    );
    stream.xf(
        12,
        matrices[1].map(|row| row.map(f32::to_bits)).as_flattened(),
    );
    stream.bp(0x40, 1 | (7 << 1) | 0x10);

    // Two triangles over (16, 16)..(80, 80). The first and second corners
    // have identical model coordinates and different XF position rows.
    stream.0.extend([0x90, 0x00, 0x06]);
    for (xf_row, position) in [
        (0, [0.0f32, 0.0, 0.0]),
        (3, [0.0, 0.0, 0.0]),
        (3, [32.0, 0.0, 0.0]),
        (0, [0.0, 0.0, 0.0]),
        (3, [32.0, 0.0, 0.0]),
        (0, [0.0, 32.0, 0.0]),
    ] {
        stream.0.push(xf_row);
        for coord in position {
            stream.0.extend(coord.to_be_bytes());
        }
        stream.0.extend([0, 255, 0, 255]);
    }
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let output = fifo.gpu.take_output();
    let [Cmd::Draw(draw)] = output.cmds.as_slice() else {
        panic!("expected one FIFO position palette draw");
    };
    fifo.r
        .render(&output, &output.vertices, true, 0, 0, 0)
        .unwrap();
    let reference = fifo.r.efb_snapshot().unwrap();
    for (x, y) in [(60, 28), (24, 60)] {
        assert_eq!(px(&reference, x, y), [0, 255, 0, 255]);
        assert_eq!(reference.depth[y * 640 + x], 0x80_0000);
    }
    assert_eq!(px(&reference, 15, 28), [0, 0, 0, 255]);
    assert_eq!(reference.depth[28 * 640 + 15], 0xff_ffff);

    // Read only the FIFO material and scissor. The host path builds its own
    // four vertices and indexed triangles, using dense matrix slots 0 and 1.
    let vertices = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [32.0, 0.0, 0.0],
        [0.0, 32.0, 0.0],
    ]
    .map(|position| MeshVertex {
        position,
        color: [[0.0, 1.0, 0.0, 1.0], [0.0; 4]],
        tex: [[0.0; 3]; 8],
    });
    let render_palette = |matrix_indices: &[usize]| {
        let mut native = Output::default();
        native
            .append_host_mesh_with_palette(
                &vertices,
                &[[0, 1, 2], [0, 2, 3]],
                &PositionPalette {
                    model_to_view: &matrices,
                    matrix_indices,
                    view_to_clip: [
                        [1.0 / 320.0, 0.0, 0.0, -1.0],
                        [0.0, 1.0 / 264.0, 0.0, -1.0],
                        [0.0, 0.0, 1.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ],
                },
                output.shadings[draw.shading as usize],
                draw.raster,
                draw.scissor,
            )
            .unwrap();
        assert_eq!(native.draw_ops, 1);
        let mut host = rig().expect("reference renderer was available");
        host.r
            .render(&native, &native.vertices, true, 0, 0, 0)
            .unwrap();
        host.r.efb_snapshot().unwrap()
    };
    let actual = render_palette(&[0, 1, 1, 0]);
    assert!(
        actual.color == reference.color,
        "palette and FIFO colors differ"
    );
    assert!(
        actual.depth == reference.depth,
        "palette and FIFO depths differ"
    );

    // Selecting slot 0 for the second corner collapses the first triangle.
    let wrong = render_palette(&[0, 0, 1, 0]);
    assert_eq!(px(&wrong, 60, 28), [0, 0, 0, 255]);
    assert_eq!(wrong.depth[28 * 640 + 60], 0xff_ffff);
    assert_eq!(px(&wrong, 24, 60), [0, 255, 0, 255]);
}

#[test]
fn u8_brres_mesh_and_tex0_match_fifo_pixels() {
    check_model_archive_texture(gx::texture::I8, false);
}

#[test]
fn u8_brres_mesh_and_named_palette_match_fifo_tlut() {
    for format in [gx::texture::C4, gx::texture::C8, gx::texture::C14X2] {
        check_model_archive_texture(format, false);
    }
}

#[test]
fn u8_brres_material_sampler_matches_fifo_tlut() {
    check_model_archive_texture(gx::texture::C4, true);
    check_model_archive_texture(gx::texture::I8, true);
}

#[test]
fn authored_pat0_keys_and_constant_match_fifo_tlut_and_xfb() {
    check_authored_pat0(false);
}

#[test]
fn authored_pat0_direct_texture_matches_fifo_and_xfb() {
    check_authored_pat0(true);
}

fn check_authored_pat0(direct: bool) {
    use gx::brres::{Archive as Brres, Error, ModelDrawMaterial, ModelDrawPose};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive as U8;
    use gx::{
        sh,
        texture::{C4, I8},
        Cmd, Output,
    };
    use render::XfbSelection;

    const COPY: u32 = 0x7000;
    let Some(mut fifo) = rig() else { return };
    let format = if direct { I8 } else { C4 };
    let pixels = if direct {
        [64, 64, 224, 224, 64, 64, 224, 224].repeat(8)
    } else {
        [0x00, 0x11, 0x00, 0x11].repeat(8)
    };
    let replacement = [32, 32, 160, 160, 32, 32, 160, 160].repeat(8);
    let palettes = [[0xfc, 0, 0x80, 0x1f], [0x83, 0xe0, 0xff, 0xe0]];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, pixels.len())
        .unwrap()
        .copy_from_slice(&pixels);
    if direct {
        fifo.mem
            .ram_mut(0x8000_0000 + TEX1, replacement.len())
            .unwrap()
            .copy_from_slice(&replacement);
    } else {
        for (index, palette) in palettes.iter().enumerate() {
            fifo.mem
                .ram_mut(0x8000_0000 + TEX1 + index as u32 * 32, 32)
                .unwrap()[..4]
                .copy_from_slice(palette);
        }
    }
    let mut background = setup();
    background
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 104.0, 104.0, 0.875, [8, 36, 128, 255]);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 47 | (47 << 10))
        .bp(0x4b, COPY >> 5)
        .bp(0x52, 1 << 14);
    let capture = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, COPY, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(COPY))
                .unwrap()
                .unwrap(),
        )
    };

    let bytes = model_archive(&pixels, format, &palettes[0], true);
    let u8 = U8::parse(&bytes).unwrap();
    let mut packed = u8.file(b"shapes.brres").unwrap().unwrap().to_vec();
    if direct {
        add_pat0_fixture_texture(&mut packed, &replacement);
    }
    let model = Brres::parse(&packed).unwrap();
    let plan = model.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let transform = brres_transform(0.0, 0.0);
    let pose = ModelDrawPose {
        visible_bones: &[false, true],
        model_to_view: &[transform.model_to_view; 2],
        view_to_clip: transform.view_to_clip,
    };
    let keyed = pat0_fixture(0xd, b"ink-\xfe");
    let constant = if direct {
        pat0_fixture(7, b"dye-\xff")
    } else {
        pat0_fixture(0xb, b"ink-\xfe")
    };
    let mut unmatched = keyed.clone();
    let track_name = 0xe4 + u32::from_be_bytes(keyed[0xe4..0xe8].try_into().unwrap()) as usize;
    unmatched[track_name..track_name + 6].copy_from_slice(b"echo-\xfa");
    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    let upload = |port: &mut GpuPort, model: &Brres<'_>, clip: &[u8], frame| {
        let animation = Brres::parse(clip).unwrap();
        port.upload_mdl0_pat0_sampler(
            model,
            b"fin-\xff",
            b"coat-\xfd",
            &animation,
            b"switch-\xfc",
            frame,
        )
    };
    if !direct {
        let animation = Brres::parse(&keyed).unwrap();
        assert!(port
            .upload_mdl0_pat0_sampler(
                &model,
                b"fin-\xff",
                b"coat-\xfd",
                &animation,
                b"switch",
                3.5
            )
            .unwrap()
            .is_none());
        let mut wrong_palette = keyed.clone();
        let material_name = 0xe4 + u32::from_be_bytes(keyed[0xe4..0xe8].try_into().unwrap());
        set_archive_words(&mut wrong_palette, 0x118, &[material_name - 0x114]);
        let mut bad_model = packed.clone();
        let decoy = 0xb0 + u32::from_be_bytes(packed[0xd4..0xd8].try_into().unwrap()) as usize;
        set_archive_words(&mut bad_model, decoy + 0x1c, &[0x0001_0000]);
        let bad_model = Brres::parse(&bad_model).unwrap();
        for (result, expected) in [
            (
                upload(&mut port, &model, &pat0_fixture(0xd, b"dye-\xff"), 3.5),
                Error::MissingTexture,
            ),
            (
                upload(&mut port, &model, &wrong_palette, 3.5),
                Error::MissingPalette,
            ),
            (
                upload(&mut port, &bad_model, &keyed, 3.5),
                Error::PaletteIndexOutOfBounds,
            ),
        ] {
            assert!(matches!(result, Err(HostPortError::Resource(err)) if err == expected));
        }
        for (at, value) in [
            (0x88, 3),                 // Wrong revision.
            (0x98, 0x90),              // Aliased texture and palette tables.
            (0xe8, 0x50d),             // Unsupported TEXMAP2 track.
            (0xf4, 8.0f32.to_bits()),  // Out-of-range initial search estimate.
            (0x108, 3.5f32.to_bits()), // Duplicate key time.
            (0x10c, 2),                // Last key uses a missing palette index.
            (0x11c, 0x8000_0000),      // Unexpected cached pointer in file.
        ] {
            let mut bad = keyed.clone();
            set_archive_words(&mut bad, at, &[value]);
            assert!(
                matches!(
                    upload(&mut port, &model, &bad, 0.0),
                    Err(HostPortError::Resource(_))
                ),
                "PAT0 offset {at:#x}"
            );
        }
        assert!(upload(&mut port, &model, &keyed, f32::NAN).is_err());
        let declined = port.take_output();
        assert!(
            declined.cmds.is_empty()
                && declined.new_textures.is_empty()
                && declined.evicted.is_empty()
        );
        port.recycle(declined);
    }
    let cases: &[(&[u8], f32, u32)] = if direct {
        &[(&constant, 8.0, 1)]
    } else {
        &[
            (&keyed, -2.0, 0),
            (&keyed, 3.25, 0),
            (&keyed, 3.5, 1),
            (&keyed, 6.25, 1),
            (&keyed, 6.5, 0),
            (&keyed, 8.0, 0),
            (&unmatched, 3.5, 0),
            (&constant, 0.0, 1),
            (&constant, 8.0, 1),
        ]
    };
    for (sample, &(clip, frame, index)) in cases.iter().enumerate() {
        let mut draw_fifo = Stream(Vec::new());
        texture(&mut draw_fifo, 0, if direct { TEX1 } else { TEX0 }, format);
        texgen(&mut draw_fifo);
        if !direct {
            draw_fifo
                .bp(0x64, (TEX1 + index * 32) >> 5)
                .bp(0x65, 0x100 | (1 << 10))
                .bp(0x98, 0x100 | (2 << 10));
        }
        draw_fifo
            .bp(0x80, 0x102)
            .bp(0x00, 0x11)
            .bp(0x28, 0x40)
            .bp(0xc0, 0x8_fff8);
        draw_fifo.0.extend([0x90, 0, 3]);
        for point in [
            [64.0_f32, 64.0, 0.25],
            [96.0, 64.0, 0.5],
            [64.0, 96.0, 0.75],
        ] {
            draw_fifo
                .0
                .extend(point.map(f32::to_be_bytes).as_flattened());
            draw_fifo.0.extend([255; 4]);
        }
        for stream in [&background, &draw_fifo, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let [Cmd::Draw(_), Cmd::Draw(draw), Cmd::CopyXfb { .. }] = reference.cmds.as_slice() else {
            panic!("expected the authored FIFO mesh immediately before the copy");
        };
        let (expected, expected_xfb) = capture(&mut fifo, &reference);
        let [left, right] = if direct {
            [[160, 160, 160, 255], [32, 32, 32, 255]]
        } else if index == 0 {
            [[0, 0, 255, 255], [255, 0, 0, 255]]
        } else {
            [[255, 255, 0, 255], [0, 255, 0, 255]]
        };
        assert_eq!(px(&expected, 68, 68), left);
        assert_eq!(px(&expected, 80, 68), right);
        assert_eq!(expected.depth[99 * 640 + 99], 0xe0_0000);

        let sampler = upload(&mut port, &model, clip, frame).unwrap().unwrap();
        let mut shading = reference.shadings[draw.shading as usize];
        for word in [sh::TEX, sh::TEX_SIZE, sh::SU_SIZE, sh::SAMPLER] {
            shading.0[word] = 0;
        }
        let materials = [
            None,
            Some(ModelDrawMaterial {
                sampler: &sampler,
                shading,
                raster: draw.raster,
            }),
        ];
        port.feed(&background.0, &host.mem, &mut Vec::new());
        port.submit_model_draws(&plan, &pose, &materials, draw.scissor)
            .unwrap();
        port.feed(&copy.0, &host.mem, &mut Vec::new());
        let out = port.take_output();
        assert_eq!(out.draw_ops, 2);
        assert_eq!(out.new_textures.len(), 1);
        let id = out.new_textures[0].id;
        assert_eq!(id, 1 + sample as u32);
        port.release_mdl0_sampler(sampler);
        assert!(port.take_output().evicted.is_empty());
        let (actual, actual_xfb) = capture(&mut host, &out);
        assert_eq!(px(&actual, 68, 68), left, "PAT0 frame {frame}");
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!(
            (actual_xfb.width, actual_xfb.height),
            (expected_xfb.width, expected_xfb.height)
        );
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        port.recycle(out);
        let retired = port.take_output();
        assert_eq!(retired.evicted, [id]);
        host.r.evict(&retired.evicted);
        port.recycle(retired);
    }
}

fn add_pat0_fixture_texture(model: &mut [u8], pixels: &[u8]) {
    const TEX_GROUP: usize = 0x88;
    const PLT_GROUP: usize = 0xb0;
    let delta = |at| u32::from_be_bytes(model[at..at + 4].try_into().unwrap()) as usize;
    let old = TEX_GROUP + delta(0xac);
    let name = PLT_GROUP + delta(0xe0);
    let alt = PLT_GROUP + delta(0xe4);
    let len = delta(old + 4);
    // Replace the unused palette directory with a second TEX0 using the
    // old palette's name. The original model binding still names the first.
    model.copy_within(old..old + len, alt);
    model[alt + 0x40..alt + len].copy_from_slice(pixels);
    set_archive_words(
        model,
        alt + 0x0c,
        &[(0u32).wrapping_sub(alt as u32), 0x40, (name - alt) as u32],
    );
    set_archive_words(model, 12, &[0x0010_0004]);
    set_archive_words(model, 0x18, &[56, 2]);
    set_archive_words(model, TEX_GROUP, &[56, 2]);
    set_archive_words(
        model,
        TEX_GROUP + 48,
        &[(name - TEX_GROUP) as u32, (alt - TEX_GROUP) as u32],
    );
}

fn pat0_fixture(flags: u32, texture_name: &[u8]) -> Vec<u8> {
    const CLIP: usize = 0x80;
    const DIR: usize = 0xbc;
    const TRACK: usize = 0xe4;
    const KEYS: usize = 0xf0;
    const TEX_NAMES: usize = 0x110;
    const PLT_NAMES: usize = 0x114;
    const TEX_CACHE: usize = 0x11c;
    const PLT_CACHE: usize = 0x120;
    const END: usize = 0x128;
    let mut bytes = vec![0; END];
    let mut name = |raw: &[u8]| {
        let at = bytes.len() + 4;
        bytes.extend((raw.len() as u32).to_be_bytes());
        bytes.extend(raw);
        bytes.push(0);
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        at
    };
    let folder = name(b"AnmTexPat(NW4R)");
    let clip = name(b"switch-\xfc");
    let material = name(b"coat-\xfd");
    let tex = name(texture_name);
    let palettes = [name(b"dye-\xff"), name(b"ink-\xfe")];
    let len = bytes.len() as u32;
    set_archive_words(&mut bytes, 0, &[0x6272_6573, 0xfeff_0000, len, 0x0010_0002]);
    set_archive_words(&mut bytes, 0x10, &[0x726f_6f74, 0x58]);
    for (dir, name, target) in [
        (0x18, folder, 0x40),
        (0x40, clip, CLIP),
        (DIR, material, TRACK),
    ] {
        set_archive_words(&mut bytes, dir, &[40, 1, 0xffff_0000, 0x0001_0000]);
        set_archive_words(
            &mut bytes,
            dir + 32,
            &[(name - dir) as u32, (target - dir) as u32],
        );
    }
    let tex_count = u32::from(flags & 4 != 0);
    let plt_count = 2 * u32::from(flags & 8 != 0);
    set_archive_words(
        &mut bytes,
        CLIP,
        &[
            0x5041_5430,
            (END - CLIP) as u32,
            4,
            0xffff_ff80,
            (DIR - CLIP) as u32,
            (TEX_NAMES - CLIP) as u32 * tex_count,
            (PLT_NAMES - CLIP) as u32 * (plt_count / 2),
            (TEX_CACHE - CLIP) as u32 * tex_count,
            (PLT_CACHE - CLIP) as u32 * (plt_count / 2),
            0,
            (clip - CLIP) as u32,
            0,
            0x0008_0001,
            (tex_count << 16) | plt_count,
            1,
        ],
    );
    set_archive_words(
        &mut bytes,
        TRACK,
        &[
            (material - TRACK) as u32,
            flags,
            if flags & 2 != 0 {
                1
            } else {
                (KEYS - TRACK) as u32
            },
        ],
    );
    set_archive_words(
        &mut bytes,
        KEYS,
        &[
            0x0003_0000,
            (1.0f32 / 6.5).to_bits(),
            1.5f32.to_bits(),
            0,
            3.5f32.to_bits(),
            1,
            6.5f32.to_bits(),
            0,
        ],
    );
    set_archive_words(&mut bytes, TEX_NAMES, &[(tex - TEX_NAMES) as u32]);
    set_archive_words(
        &mut bytes,
        PLT_NAMES,
        &palettes.map(|at| (at - PLT_NAMES) as u32),
    );
    bytes
}

#[test]
fn authored_pat0_two_map_mips_match_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, Error, ModelDrawMaterial, ModelDrawPose};
    use gx::texture::C4;
    use gx::thread::{GpuPort, HostPortError};
    use gx::{sh, Cmd};
    use render::XfbSelection;

    const COPY: u32 = 0x7000;
    const BASE: u32 = 0x8000;
    const ALT: u32 = 0x9000;
    const TLUT: u32 = 0xa000;
    let Some(mut fifo) = rig() else { return };
    // The base image chooses index 1 at LOD 1. The replacement needs
    // LOD 2 to choose index 0 instead of the first two levels' index 1.
    let base = [vec![0; 512], vec![0x11; 128]].concat();
    let alt = [vec![0x11; 2048 + 512], vec![0; 128]].concat();
    let palettes = [[0xfc, 0, 0x83, 0xe0], [0xfc, 0, 0x80, 0x1f]];
    for (addr, data) in [(BASE, &base), (ALT, &alt)] {
        fifo.mem
            .ram_mut(0x8000_0000 + addr, data.len())
            .unwrap()
            .copy_from_slice(data);
    }
    for (index, palette) in palettes.iter().enumerate() {
        fifo.mem
            .ram_mut(0x8000_0000 + TLUT + index as u32 * 32, 32)
            .unwrap()[..4]
            .copy_from_slice(palette);
    }
    let packed = pat0_mip_model_fixture(&base, &alt, palettes);
    let model = Brres::parse(&packed).unwrap();
    let plan = model.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let transform = brres_transform(0.0, 0.0);
    let pose = ModelDrawPose {
        visible_bones: &[false, true],
        model_to_view: &[transform.model_to_view; 2],
        view_to_clip: transform.view_to_clip,
    };
    let dual = pat0_two_slot_fixture(false);
    let sparse = pat0_two_slot_fixture(true);
    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    let upload = |port: &mut GpuPort, model: &Brres<'_>, clip: &[u8], frame| {
        let animation = Brres::parse(clip).unwrap();
        port.upload_mdl0_pat0_sampler(
            model,
            b"fin-\xff",
            b"coat-\xfd",
            &animation,
            b"switch-\xfc",
            frame,
        )
    };
    let mut bad_clip = dual.clone();
    set_archive_words(&mut bad_clip, 0x120, &[0x0002_0000]);
    assert!(matches!(
        upload(&mut port, &model, &bad_clip, 5.0),
        Err(HostPortError::Resource(Error::Malformed))
    ));
    let alt_tex = 0x88 + u32::from_be_bytes(packed[0xbc..0xc0].try_into().unwrap()) as usize;
    for (edits, expected) in [
        (
            &[(alt_tex + 0x40 + 2048 + 512, 0x2200_0000)][..],
            Error::PaletteIndexOutOfBounds,
        ),
        (
            &[
                (alt_tex + 4, 0x840),
                (alt_tex + 0x24, 1),
                (alt_tex + 0x2c, 0),
            ],
            Error::UnsupportedTexturePattern("PAT0 mip filter without sampled mip levels"),
        ),
        (
            &[(BRRES_TWO_MAP_MATERIAL_AT + 0x418 + 0x34 + 0x20, 4)],
            Error::UnsupportedMaterial("MDL0 indexed mip-level interpolation"),
        ),
        (
            &[(BRRES_TWO_MAP_MATERIAL_AT + 0x2c, 1)],
            Error::UnsupportedTexturePattern("PAT0 texture slot is absent from the material"),
        ),
    ] {
        let mut bad = packed.clone();
        for &(at, word) in edits {
            set_archive_words(&mut bad, at, &[word]);
        }
        let bad = Brres::parse(&bad).unwrap();
        assert!(
            matches!(upload(&mut port, &bad, &dual, 5.0), Err(HostPortError::Resource(err)) if err == expected)
        );
        let declined = port.take_output();
        assert!(
            declined.cmds.is_empty()
                && declined.new_textures.is_empty()
                && declined.evicted.is_empty()
        );
        port.recycle(declined);
    }
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 104.0, 104.0, 0.875, [8, 36, 128, 255]);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 47 | (47 << 10))
        .bp(0x4b, COPY >> 5)
        .bp(0x52, 1 << 14);
    let capture = |rig: &mut Rig, out: &gx::Output| {
        rig.r.render(out, &out.vertices, true, COPY, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(COPY))
                .unwrap()
                .unwrap(),
        )
    };
    for (sample, (clip, frame, new_palette, new_texture, color)) in [
        (&dual, 1.0, false, false, [0, 255, 255, 255]),
        (&dual, 3.5, true, false, [0, 0, 255, 255]),
        (&dual, 4.75, true, false, [0, 0, 255, 255]),
        (&dual, 5.0, true, true, [255, 0, 255, 255]),
        (&dual, 8.0, true, true, [255, 0, 255, 255]),
        (&sparse, 5.0, false, true, [255, 255, 0, 255]),
    ]
    .into_iter()
    .enumerate()
    {
        let mut mesh = Stream(Vec::new());
        mesh.cp(0x60, 5)
            .cp(0x70, 9 | (5 << 14) | (9 << 21) | (1 << 30))
            .cp(0x80, 9)
            .xf(0x103f, &[2])
            .xf(0x1040, &[5 << 7, 6 << 7])
            .bp(0x00, 0x412)
            .bp(0x28, 0x4_9040)
            .bp(0xc0, 0x8_fff8)
            .bp(0xc1, 0x8_ffe0)
            .bp(0xc2, 0x8_f8c0)
            .bp(0xc3, 0x8_ff80);
        let size1 = if new_texture { 64 } else { 32 };
        let lod1 = if new_texture { 2 } else { 1 };
        for (slot, (addr, size, last_lod, palette, mode0)) in [
            (BASE, 32, 1, u32::from(new_palette), 0x122),
            (if new_texture { ALT } else { BASE }, size1, lod1, 1, 0x2121),
        ]
        .into_iter()
        .enumerate()
        {
            let slot = slot as u8;
            let tlut = 0x100 + u32::from(slot);
            mesh.bp(0x64, (TLUT + palette * 32) >> 5)
                .bp(0x65, tlut | (1 << 10))
                .bp(0x98 + slot, tlut | (2 << 10))
                .bp(0x80 + slot, mode0)
                .bp(0x84 + slot, last_lod << 12)
                .bp(0x88 + slot, (size - 1) | ((size - 1) << 10) | (C4 << 20))
                .bp(0x94 + slot, addr >> 5)
                .bp(0x30 + slot * 2, size - 1)
                .bp(0x31 + slot * 2, size - 1);
        }
        mesh.0.extend([0x90, 0, 3]);
        for (point, st) in [
            ([64.0_f32, 64.0, 0.25], [0.0_f32, 0.0, 0.0, 0.0]),
            ([96.0, 64.0, 0.50], [4.0, 0.0, 4.0, 0.0]),
            ([64.0, 96.0, 0.75], [0.0, 4.0, 0.0, 0.0]),
        ] {
            mesh.0.extend(point.map(f32::to_be_bytes).as_flattened());
            mesh.0.extend([255; 4]);
            mesh.0.extend(st.map(f32::to_be_bytes).as_flattened());
        }
        for stream in [&prefix, &mesh, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let [Cmd::Draw(_), Cmd::Draw(draw), Cmd::CopyXfb { .. }] = reference.cmds.as_slice() else {
            panic!("expected the FIFO mesh before XFB at frame {frame}");
        };
        let (expected, expected_xfb) = capture(&mut fifo, &reference);
        assert_eq!(px(&expected, 68, 68), color, "FIFO PAT0 frame {frame}");
        assert!(expected.depth[68 * 640 + 68] < 0xe0_0000);

        let sampler = upload(&mut port, &model, clip, frame).unwrap().unwrap();
        let mut shading = reference.shadings[draw.shading as usize];
        for field in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
            shading.0[field..field + 2].fill(0);
        }
        let materials = [
            None,
            Some(ModelDrawMaterial {
                sampler: &sampler,
                shading,
                raster: draw.raster,
            }),
        ];
        port.feed(&prefix.0, &host.mem, &mut Vec::new());
        port.submit_model_draws(&plan, &pose, &materials, draw.scissor)
            .unwrap();
        port.feed(&copy.0, &host.mem, &mut Vec::new());
        let out = port.take_output();
        assert_eq!(out.draw_ops, 2);
        assert_eq!(out.new_textures.len(), 2);
        let ids = [1 + 2 * sample as u32, 2 + 2 * sample as u32];
        let [Cmd::Draw(_), Cmd::Draw(native), Cmd::CopyXfb { .. }] = out.cmds.as_slice() else {
            panic!("expected the native mesh before XFB");
        };
        let words = &out.shadings[native.shading as usize].0;
        assert_eq!(&words[sh::TEX..sh::TEX + 2], &ids);
        assert_eq!(
            &words[sh::TEX_SIZE..sh::TEX_SIZE + 2],
            &[0x0020_0020, size1 | (size1 << 16)]
        );
        assert_eq!(
            &words[sh::SAMPLER..sh::SAMPLER + 2],
            &[0x10_0122, 0x2121 | (lod1 << 20)]
        );
        port.release_mdl0_sampler(sampler);
        let (actual, actual_xfb) = capture(&mut host, &out);
        assert_eq!(px(&actual, 68, 68), color, "native PAT0 frame {frame}");
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!(
            (actual_xfb.width, actual_xfb.height),
            (expected_xfb.width, expected_xfb.height)
        );
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        port.recycle(out);
        let retired = port.take_output();
        assert_eq!(retired.evicted, ids);
        host.r.evict(&retired.evicted);
        port.recycle(retired);
    }
}

fn pat0_mip_model_fixture(base: &[u8], alt: &[u8], palettes: [[u8; 4]; 2]) -> Vec<u8> {
    use gx::u8_archive::Archive as U8;
    const TEX_DIR: usize = 0x88;
    const OLD_PLT_DIR: usize = 0xb0;
    const PLT_DIR: usize = 0xc0;
    const OBJECT: usize = BRRES_MODEL_AT + MDL_SHAPE_1;
    let mut pixels = base.to_vec();
    pixels.resize(pixels.len() + 0x40, 0);
    pixels.extend(alt);
    let bytes = model_archive_with_arrays(
        &pixels,
        gx::texture::C4,
        &palettes[0],
        true,
        None,
        Some([[0, 0], [32, 0]]),
        Some(palettes[1]),
        false,
    );
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    let delta = |at| u32::from_be_bytes(packed[at..at + 4].try_into().unwrap()) as usize;
    let tex = TEX_DIR + delta(TEX_DIR + 36);
    let alt_tex = tex + 0x40 + base.len();
    let palette_words = [32, 36, 48, 52].map(|offset| delta(OLD_PLT_DIR + offset) as u32 - 16);
    let alt_name = packed.len() + 4;
    packed.extend(7u32.to_be_bytes());
    packed.extend(b"mip-alt\0");
    let size = packed.len() as u32;
    set_archive_words(&mut packed, 8, &[size, 0x0010_0006]);
    set_archive_words(&mut packed, 0x14, &[0xe8]);
    set_archive_words(&mut packed, 0x5c, &[(PLT_DIR - 0x18) as u32]);
    packed.copy_within(OLD_PLT_DIR..OLD_PLT_DIR + 56, PLT_DIR);
    set_archive_words(&mut packed, PLT_DIR + 32, &palette_words[..2]);
    set_archive_words(&mut packed, PLT_DIR + 48, &palette_words[2..]);
    set_archive_words(&mut packed, TEX_DIR, &[56, 2]);
    set_archive_words(&mut packed, TEX_DIR + 40, &[0; 2]);
    set_archive_words(
        &mut packed,
        TEX_DIR + 48,
        &[(alt_name - TEX_DIR) as u32, (alt_tex - TEX_DIR) as u32],
    );
    set_archive_words(&mut packed, tex + 4, &[(0x40 + base.len()) as u32]);
    set_archive_words(
        &mut packed,
        tex + 0x1c,
        &[0x0020_0020, gx::texture::C4, 2, 0, 1.0f32.to_bits()],
    );
    set_archive_words(
        &mut packed,
        alt_tex,
        &[
            0x5445_5830,
            (0x40 + alt.len()) as u32,
            3,
            0u32.wrapping_sub(alt_tex as u32),
            0x40,
            (alt_name - alt_tex) as u32,
            1,
            0x0040_0040,
            gx::texture::C4,
            3,
            0,
            2.0f32.to_bits(),
        ],
    );
    let sampler = BRRES_TWO_MAP_MATERIAL_AT + 0x418;
    set_archive_words(&mut packed, sampler + 0x20, &[2]);
    set_archive_words(
        &mut packed,
        sampler + 0x34 + 0x20,
        &[2, 0, 0.5f32.to_bits()],
    );
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x2c0,
        &[0.0f32, 0.0, 4.0, 0.0, 0.0, 4.0].map(f32::to_bits),
    );
    // One authored triangle uses independent XYZ, ST0 and signed ST1 indices.
    set_archive_words(&mut packed, OBJECT + 0x10, &[10, 0x20]);
    set_archive_words(&mut packed, OBJECT + 0x1c, &[33]);
    set_archive_words(&mut packed, OBJECT + 0x28, &[12]);
    set_archive_words(&mut packed, OBJECT + 0x30, &[0x6200]);
    packed[OBJECT + 0x52..OBJECT + 0x54].copy_from_slice(&1u16.to_be_bytes());
    set_archive_words(&mut packed, OBJECT + 0x78, &[10]);
    set_archive_words(&mut packed, OBJECT + 0x7e, &[9 | (9 << 21) | (1 << 30)]);
    set_archive_words(&mut packed, OBJECT + 0x87, &[0x20]);
    packed[OBJECT + 0x8b..OBJECT + 0x8d].copy_from_slice(&[0x08, 0x80]);
    set_archive_words(&mut packed, OBJECT + 0x8d, &[0x37]);
    packed[OBJECT + 0xb0..OBJECT + 0xbc].copy_from_slice(&[0x90, 0, 3, 0, 0, 0, 1, 1, 1, 2, 2, 0]);
    packed
}

fn pat0_two_slot_fixture(sparse: bool) -> Vec<u8> {
    const CLIP: usize = 0x80;
    const TRACK: usize = 0xe4;
    const PALETTE_KEYS: usize = 0xf4;
    const TEXTURE_KEYS: usize = 0x10c;
    const TEX_NAMES: usize = 0x124;
    const PLT_NAMES: usize = 0x12c;
    const TEX_CACHE: usize = 0x134;
    const PLT_CACHE: usize = 0x13c;
    const END: usize = 0x144;
    let old = pat0_fixture(0xd, b"ink-\xfe");
    const OLD_END: usize = 0x128;
    let mut bytes = old[..OLD_END].to_vec();
    bytes.resize(END, 0);
    bytes.extend_from_slice(&old[OLD_END..]);
    let shift = (END - OLD_END) as u32;
    for at in [0x38, 0x60, 0xa8, 0xdc, TRACK] {
        let prior = u32::from_be_bytes(old[at..at + 4].try_into().unwrap());
        set_archive_words(&mut bytes, at, &[prior + shift]);
    }
    let tex_name = 0x110 + u32::from_be_bytes(old[0x110..0x114].try_into().unwrap()) + shift;
    let palette = 0x114 + u32::from_be_bytes(old[0x114..0x118].try_into().unwrap()) + shift;
    let other_palette = 0x114 + u32::from_be_bytes(old[0x118..0x11c].try_into().unwrap()) + shift;
    let alt_name = (bytes.len() + 4) as u32;
    bytes.extend(7u32.to_be_bytes());
    bytes.extend(b"mip-alt\0");
    let len = bytes.len() as u32;
    set_archive_words(&mut bytes, 8, &[len]);
    set_archive_words(&mut bytes, CLIP + 4, &[(END - CLIP) as u32]);
    set_archive_words(
        &mut bytes,
        CLIP + 0x14,
        &[
            (TEX_NAMES - CLIP) as u32,
            if sparse { 0 } else { (PLT_NAMES - CLIP) as u32 },
            (TEX_CACHE - CLIP) as u32,
            if sparse { 0 } else { (PLT_CACHE - CLIP) as u32 },
        ],
    );
    set_archive_words(
        &mut bytes,
        CLIP + 0x34,
        &[if sparse { 0x0002_0000 } else { 0x0002_0002 }],
    );
    let flags = if sparse { 0x50 } else { 0x59 };
    let first = if sparse { TEXTURE_KEYS } else { PALETTE_KEYS };
    set_archive_words(
        &mut bytes,
        TRACK + 4,
        &[flags, (first - TRACK) as u32, (TEXTURE_KEYS - TRACK) as u32],
    );
    set_archive_words(
        &mut bytes,
        PALETTE_KEYS,
        &[
            0x0002_0000,
            0.25f32.to_bits(),
            1.5f32.to_bits(),
            0,
            3.5f32.to_bits(),
            1,
        ],
    );
    set_archive_words(
        &mut bytes,
        TEXTURE_KEYS,
        &[
            0x0002_0000,
            0.25f32.to_bits(),
            1.5f32.to_bits(),
            0,
            5.0f32.to_bits(),
            0x0001_0000,
        ],
    );
    set_archive_words(
        &mut bytes,
        TEX_NAMES,
        &[tex_name - TEX_NAMES as u32, alt_name - TEX_NAMES as u32],
    );
    set_archive_words(
        &mut bytes,
        PLT_NAMES,
        &[palette - PLT_NAMES as u32, other_palette - PLT_NAMES as u32],
    );
    set_archive_words(&mut bytes, TEX_CACHE, &[0; 4]);
    bytes
}

const BRRES_MODEL_AT: usize = 0x100;
const BRRES_MATERIAL_DIR: usize = BRRES_MODEL_AT + 0x2e0;
const BRRES_DECOY_MATERIAL_AT: usize = BRRES_MODEL_AT + 0x320;
const BRRES_MATERIAL_AT: usize = BRRES_MODEL_AT + 0x900;
const MDL_DEFS: usize = 0xee0;
const MDL_BONES: usize = 0xf40;
const MDL_SHAPES: usize = 0xf80;
const MDL_NODE_TREE: usize = 0xfc0;
const MDL_DRAW_OPA: usize = 0xfcb;
const MDL_BONE_0: usize = 0xfe0;
const MDL_BONE_1: usize = 0x10b0;
const MDL_SHAPE_1: usize = 0x1180;
const MDL_DRAW_XLU: usize = 0x1240;
const MDL_SECOND_UV: usize = 0x1260;
const BRRES_TWO_MAP_MATERIAL_AT: usize = BRRES_MODEL_AT + MDL_SECOND_UV + 0x60;
const MDL_POSE_ROOT: usize = 0x1260;
const MDL_COMPOUND_TREE: usize = MDL_POSE_ROOT + 0xd0;

#[test]
fn mdl0_mixed_triangle_packets_match_culled_fifo_and_xfb() {
    assert_mdl0_mixed_packets(ModelArrays::Float);
}

#[test]
fn mdl0_quads_and_fans_match_culled_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, Error, ModelDrawMaterial, ModelDrawPose};
    use gx::host_draw::DisplayListSequence;
    use gx::texture::RGB565;
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd};
    use render::XfbSelection;

    const FIRST: u32 = 0x7000;
    const SECOND: u32 = 0x9000;
    let Some(mut fifo) = rig() else { return };
    let pixels = [[0xf8, 0].repeat(16), [0x07, 0xe0].repeat(16)]
        .concat()
        .repeat(2);
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, pixels.len())
        .unwrap()
        .copy_from_slice(&pixels);
    let copy = |stream: &mut Stream, addr: u32| {
        stream
            .bp(0x49, 56 | (56 << 10))
            .bp(0x4a, 111 | (47 << 10))
            .bp(0x4b, addr >> 5)
            .bp(0x52, 1 << 14);
    };
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 168.0, 104.0, 0.875, [0, 0, 255, 255]);
    copy(&mut prefix, FIRST);
    let mut state = Stream(Vec::new());
    texture(&mut state, 0, TEX0, RGB565);
    state
        .cp(0x60, 1)
        .cp(0x70, 9 | (5 << 14) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x80, 0x102)
        .bp(0x00, 0x4011)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_fff8);
    // The fan lies to the right of the quad. Its last triangle reverses
    // winding and has a contrasting UV at vertex 2.
    let points = [
        [64.0f32, 64.0, 0.25],
        [96.0, 64.0, 0.50],
        [64.0, 96.0, 0.75],
        [96.0, 96.0, 0.25],
        [80.0, 80.0, 0.50],
    ];
    let mut triangles = vec![0x90, 0, 21];
    for (dx, face, uv) in [
        (56.0, [4, 0, 1], [1, 1, 1]),
        (56.0, [4, 1, 3], [1, 1, 1]),
        (56.0, [4, 3, 2], [1, 1, 1]),
        (56.0, [4, 2, 0], [1, 1, 1]),
        (56.0, [4, 0, 2], [1, 1, 0]),
        (0.0, [0, 1, 3], [0, 0, 0]),
        (0.0, [0, 3, 2], [0, 0, 0]),
    ] {
        for (index, texcoord) in face.into_iter().zip(uv) {
            let [x, y, z] = points[index];
            for value in [x + dx, y, z] {
                triangles.extend(value.to_be_bytes());
            }
            triangles.extend([255; 4]);
            for value in [[0.125f32, 0.125], [0.875, 0.125]][texcoord] {
                triangles.extend(value.to_be_bytes());
            }
        }
    }
    let mut suffix = Stream(Vec::new());
    copy(&mut suffix, SECOND);
    for bytes in [&prefix.0, &state.0, &triangles, &suffix.0] {
        fifo.gpu.feed(bytes, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let [_, Cmd::CopyXfb { .. }, Cmd::Draw(draw), Cmd::CopyXfb { .. }] = reference.cmds.as_slice()
    else {
        panic!("expected FIFO triangles between copies");
    };
    let load_pixels = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, SECOND, 0, 0)
            .unwrap();
        let efb = rig.r.efb_snapshot().unwrap();
        let copies = [FIRST, SECOND].map(|addr| {
            rig.r
                .xfb_snapshot(XfbSelection::Exact(addr))
                .unwrap()
                .unwrap()
                .rgba
        });
        (efb, copies)
    };
    let (expected, copies) = load_pixels(&mut fifo, &reference);
    assert_eq!(px(&expected, 78, 78), [255, 0, 0, 255]);
    assert!(expected.depth[78 * 640 + 78] < 0x50_0000);
    for (x, y) in [(136, 68), (148, 78), (136, 92), (124, 84), (126, 92)] {
        assert_eq!(px(&expected, x, y), [0, 255, 0, 255], "fan at {x}, {y}");
        assert!(expected.depth[y * 640 + x] < 0xe0_0000);
    }
    assert_eq!(px(&expected, 104, 78), [0, 0, 255, 255]);
    assert_ne!(copies[0], copies[1]);

    let bytes = model_archive(&pixels, RGB565, &[0; 4], true);
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    const QUAD: usize = BRRES_MODEL_AT + 0x180;
    const FAN: usize = BRRES_MODEL_AT + MDL_SHAPE_1;
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x5c, &[11, 7]);
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x100, &[0x7c]);
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x11c, &[0x000c_0005]);
    let model_points = [
        [2.0f32, 3.0, 0.25],
        [6.0, 3.0, 0.50],
        [2.0, 7.0, 0.75],
        [6.0, 7.0, 0.25],
        [4.0, 5.0, 0.50],
    ];
    for (i, point) in model_points.into_iter().enumerate() {
        set_archive_words(
            &mut packed,
            BRRES_MODEL_AT + 0x140 + i * 12,
            &point.map(f32::to_bits),
        );
    }
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x2c0,
        &[0.125f32, 0.125, 0.875, 0.125].map(f32::to_bits),
    );
    set_archive_words(&mut packed, FAN + 8, &[1]);
    packed[BRRES_MODEL_AT + MDL_DRAW_OPA + 10] = 1;
    let quad = [0x80, 0, 4, 0, 0, 1, 0, 3, 0, 2, 0];
    let fan = [0xa0, 0, 7, 4, 1, 0, 1, 1, 1, 3, 1, 2, 1, 0, 1, 2, 0];
    for (at, packet, points, faces) in [(QUAD, quad.as_slice(), 4, 2), (FAN, &fan, 7, 5)] {
        set_archive_words(&mut packed, at + 0x24, &[0x20, packet.len() as u32, 0x7c]);
        set_archive_words(&mut packed, at + 0x40, &[points, faces]);
        packed[at + 0xa0..at + 0xa0 + packet.len()].copy_from_slice(packet);
    }
    let archive = Brres::parse(&packed).unwrap();
    let name = b"fin-\xff";
    let plan = archive.opaque_draw_plan(name).unwrap().unwrap();
    for (at, count) in [(QUAD, 3), (FAN, 2)] {
        let mut malformed = packed.clone();
        malformed[at + 0xa2] = count;
        assert!(matches!(
            Brres::parse(&malformed).unwrap().opaque_draw_plan(name),
            Err(Error::Geometry(gx::host_mdl::Error::Malformed))
        ));
    }
    let mut host = rig().unwrap();
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    for bytes in [&prefix.0, &state.0] {
        port.feed(bytes, &host.mem, &mut Vec::new());
    }
    let sampler = port
        .upload_mdl0_sampler(&archive, name, b"coat-\xfd")
        .unwrap()
        .unwrap();
    let mut shading = reference.shadings[draw.shading as usize];
    for field in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
        shading.0[field] = 0;
    }
    let materials = [
        None,
        Some(ModelDrawMaterial {
            sampler: &sampler,
            shading,
            raster: draw.raster,
        }),
    ];
    let transform = brres_transform(0.0, 0.0);
    let matrices = [
        brres_transform(56.0, 0.0).model_to_view,
        transform.model_to_view,
    ];
    let pose = ModelDrawPose {
        visible_bones: &[true, true],
        model_to_view: &matrices,
        view_to_clip: transform.view_to_clip,
    };
    assert_eq!(
        port.replace_pure_model_fifo(&triangles, &plan, &pose, &materials, draw.scissor),
        Ok(false)
    );
    let list_size = triangles.len().next_multiple_of(32);
    triangles.resize(list_size, 0);
    let mut calls = vec![0x40];
    calls.extend(0x8000_a000u32.to_be_bytes());
    calls.extend((list_size as u32).to_be_bytes());
    let sequence = DisplayListSequence::parse(&calls, 1).unwrap();
    host.mem
        .ram_mut(0x8000_a000, list_size)
        .unwrap()
        .copy_from_slice(&triangles);
    assert_eq!(
        port.replace_model_fifo_with_setup(
            &host.mem,
            &sequence,
            &[&triangles],
            &plan,
            &pose,
            &materials,
            draw.scissor
        ),
        Ok(false)
    );
    port.submit_opaque_draws(&plan, &pose, &materials, draw.scissor)
        .unwrap();
    port.feed(&suffix.0, &host.mem, &mut Vec::new());
    let observed = port.take_output();
    assert_eq!(observed.draw_ops, 3);
    let (actual, captured) = load_pixels(&mut host, &observed);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert!(captured == copies);
}

#[test]
fn mdl0_signed_fixed_point_arrays_match_indexed_fifo_and_xfb() {
    assert_mdl0_mixed_packets(ModelArrays::Signed);
}

#[test]
fn mdl0_byte_and_unsigned_arrays_match_indexed_fifo_and_xfb() {
    assert_mdl0_mixed_packets(ModelArrays::Byte);
    assert_mdl0_mixed_packets(ModelArrays::Unsigned);
}

#[test]
fn mdl0_rigid_indexed_normals_match_lit_fifo_and_xfb() {
    assert_mdl0_rigid_indexed_normals(false);
}

#[test]
fn mdl0_rigid_normal_texgen_matches_explicit_st_fifo_and_xfb() {
    assert_mdl0_rigid_indexed_normals(true);
}

#[test]
fn authored_clr0_channel_animation_matches_lit_fifo_and_xfb() {
    assert_clr0_lit_material(false);
}

#[test]
fn authored_clr0_mixed_animation_matches_lit_fifo_and_xfb() {
    assert_clr0_lit_material(true);
}

fn assert_clr0_lit_material(mixed: bool) {
    use gx::brres::{Archive as Brres, Error};
    use gx::xf::{Screen, Xf};
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const XFB: u32 = 0x9000;
    let Some(mut fifo) = rig() else { return };
    let mut packed = clr0_channel_model_fixture();
    if mixed {
        let mut base = Stream(Vec::new());
        base.bp(0xe2, 0x1f016);
        for _ in 0..3 {
            base.bp(0xe3, 0x501a);
        }
        base.0.resize(64, 0);
        base.bp(0xe0, 0x8c_8011).bp(0xe1, 0x82_1031);
        let at = BRRES_MATERIAL_AT + 0x480;
        packed[at..at + base.0.len()].copy_from_slice(&base.0);
    }
    let model = Brres::parse(&packed).unwrap();
    let mesh = model.rigid_normal_mesh(b"fin-\xff", 0).unwrap().unwrap();
    let mut clip = clr0_tev_fixture();
    set_archive_words(
        &mut clip,
        0xd4,
        &[
            3 | (1 << 4) | (3 << 6),
            0x00ff_ffff,
            0x4000_0000, // Constant CLR0 red.
            0xff00_ff00,
            12, // Animated AMB0 green and alpha.
            0xff00_ffff,
            0x0037_0000, // Constant AMB1 green.
        ],
    );
    set_archive_words(&mut clip, 0xf0, &[0x0028_0060, 0x00a1_0014, 0x00a1_0014]);
    if mixed {
        set_archive_words(
            &mut clip,
            0xd4,
            &[
                3 | (3 << 8) | (1 << 14),
                0x00ff_ffff,
                0x4000_0000, // CLR0 red.
                0x00ff_0000,
                0x0300_0700, // TEV C0 uses authored green 5.
                0xffff_ff00,
                4, // K0 alpha, relative to the final offset word.
            ],
        );
        set_archive_words(&mut clip, 0xf0, &[96, 20, 20]);
    }
    let animation = Brres::parse(&clip).unwrap();
    let mut malformed = clip.clone();
    let (offset, out_of_bounds) = if mixed { (0xec, 8) } else { (0xe4, 16) };
    set_archive_words(&mut malformed, offset, &[out_of_bounds]);
    let malformed = Brres::parse(&malformed).unwrap();
    let sample = |animation: &Brres<'_>, frame| {
        model.mdl0_clr0_channel_colors(b"fin-\xff", b"coat-\xfd", animation, b"pulse-\xfa", frame)
    };
    let sample_mixed = |animation: &Brres<'_>, frame| {
        model.mdl0_clr0_material_colors(b"fin-\xff", b"coat-\xfd", animation, b"pulse-\xfa", frame)
    };
    let tev_clip = clr0_tev_fixture();
    assert_eq!(
        sample(&Brres::parse(&tev_clip).unwrap(), 0.0),
        Err(Error::UnsupportedColorAnimation("CLR0 target register")),
    );
    if mixed {
        assert_eq!(
            sample(&animation, 0.0),
            Err(Error::UnsupportedColorAnimation("CLR0 target register"))
        );
        assert_eq!(
            model.mdl0_clr0_tev_colors(b"fin-\xff", b"coat-\xfd", &animation, b"pulse-\xfa", 0.0),
            Err(Error::UnsupportedColorAnimation("CLR0 target register")),
        );
        let mut bad_material = packed.clone();
        bad_material[BRRES_MATERIAL_AT + 0x480] = 0x62;
        assert_eq!(
            Brres::parse(&bad_material)
                .unwrap()
                .mdl0_clr0_material_colors(
                    b"fin-\xff",
                    b"coat-\xfd",
                    &animation,
                    b"pulse-\xfa",
                    0.0
                ),
            Err(Error::UnsupportedMaterial("MDL0 TEV color commands")),
        );
    } else {
        let mut bad_material = packed.clone();
        set_archive_words(&mut bad_material, BRRES_MATERIAL_AT + 0x404, &[0x40]);
        assert_eq!(
            Brres::parse(&bad_material)
                .unwrap()
                .mdl0_clr0_channel_colors(
                    b"fin-\xff",
                    b"coat-\xfd",
                    &animation,
                    b"pulse-\xfa",
                    0.0
                ),
            Err(Error::UnsupportedMaterial("MDL0 channel color flags")),
        );
    }
    let mut host = rig().expect("reference renderer was available");
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 255]);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 55 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let capture = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let view = brres_transform(0.0, 0.0);
    let mut xf = Xf::default();
    for (i, value) in view.model_to_view.iter().flatten().enumerate() {
        xf.write(i as u32, value.to_bits());
    }
    let mut lighting = Stream(Vec::new());
    let one = 1.0f32.to_bits();
    for (address, words) in [
        (0x0400u16, &[one, 0, 0, 0, one, 0, 0, 0, one][..]),
        (0x0603, &[0x8040_20ff]),
        (0x060a, &[80.0f32, 80.0, 10000.0].map(f32::to_bits)),
        (0x1009, &[2]),
        (0x100e, &[0x106, 2, 2, 2]), // Diffuse light 0 on C0 RGB. Register colors throughout.
        (
            0x101a,
            &[320.0f32, 264.0, 16_777_216.0, 662.0, 606.0, 0.0].map(f32::to_bits),
        ),
        (
            0x1020,
            &[
                (1.0f32 / 320.0).to_bits(),
                (-1.0f32).to_bits(),
                (1.0f32 / 264.0).to_bits(),
                (-1.0f32).to_bits(),
                one,
                0,
                1,
            ],
        ),
    ] {
        lighting.xf(address, words);
        for (offset, &word) in words.iter().enumerate() {
            xf.write(u32::from(address) + offset as u32, word);
        }
    }
    lighting
        .cp(0x50, (1 << 9) | (1 << 11))
        .cp(0x70, 9 | (4 << 10))
        .xf(0x1008, &[4])
        .bp(0x00, 0x20);
    xf.write(0x100a, 0x2014_4840);
    xf.write(0x100b, 0x0a1e_3c80);
    xf.write(0x100c, 0xa070_40ff);
    xf.write(0x100d, 0xffff_ffff); // The material's channel 1 color write is disabled.
    let mut triangle = Stream(vec![0x90, 0, 6]);
    for (index, pos) in [
        [64.0f32, 64.0, 0.25],
        [96.0, 64.0, 0.5],
        [64.0, 96.0, 0.75],
        [64.0, 96.0, 0.75],
        [96.0, 64.0, 0.5],
        [96.0, 96.0, 0.875],
    ]
    .into_iter()
    .enumerate()
    {
        let nz = if index < 3 { 1.0f32 } else { -1.0 };
        for value in pos.into_iter().chain([0.0, 0.0, nz]) {
            triangle.0.extend(value.to_be_bytes());
        }
    }
    let channel_frames = [
        (
            -1.0,
            0,
            0x200a_4860,
            [40, 33, 26, 96],
            [8, 4, 18, 96],
            false,
        ),
        (
            0.5,
            0,
            0x2019_483a,
            [40, 39, 26, 58],
            [8, 11, 18, 58],
            false,
        ),
        (
            3.0,
            0,
            0x2028_4814,
            [40, 46, 26, 20],
            [8, 18, 18, 20],
            false,
        ),
        (
            0.5,
            1,
            0x2019_483a,
            [10, 55, 60, 128],
            [10, 55, 60, 128],
            false,
        ),
        (0.5, 0, 0x2019_483a, [40, 39, 26, 58], [8, 11, 18, 58], true),
    ];
    let mixed_frames = [
        (
            -1.0,
            0,
            0x2014_4840,
            [43, 42, 33, 96],
            [11, 14, 25, 96],
            false,
        ),
        (
            0.5,
            0,
            0x2014_4840,
            [43, 42, 33, 58],
            [11, 14, 25, 58],
            false,
        ),
        (
            3.0,
            0,
            0x2014_4840,
            [43, 42, 33, 20],
            [11, 14, 25, 20],
            false,
        ),
        (
            0.5,
            0,
            0x2014_4840,
            [43, 42, 33, 58],
            [11, 14, 25, 58],
            true,
        ),
    ];
    let frames = if mixed {
        &mixed_frames[..]
    } else {
        &channel_frames[..]
    };
    for &(frame, channel, ambient0, mut lit, mut shaded, fallback) in frames {
        let mut colors = Stream(Vec::new());
        // Independent words include the scene product of AMB0 with
        // [128, 64, 192, 255], and full RGBA despite single-component flags.
        let ambient1 = if mixed { 0x0a1e_3c80 } else { 0x0a37_3c80 };
        colors
            .xf(0x100a, &[ambient0, ambient1, 0x4070_40ff, 0xffff_ffff])
            .bp(0x28, channel << 7);
        let rejected = mixed && lit[3] <= 50;
        if mixed {
            // C0 + lit raster RGB, K0 alpha. PREV is initialized independently.
            colors
                .bp(0xe0, 0x10001)
                .bp(0xe1, 0x2003)
                .bp(0xe2, 3)
                .bp(0xe3, 0x5007)
                .bp(0xe0, 0x80_0011 | (u32::from(lit[3]) << 12))
                .bp(0xe1, 0x82_1031)
                .bp(0xf3, (4 << 16) | (7 << 19) | 50)
                .bp(0xf6, 4 | (28 << 9) | (14 << 14))
                .bp(0xc0, 0x8_aff2)
                .bp(0xc1, 0x8_ffe0);
            if rejected {
                lit = [0, 0, 255, 255];
                shaded = lit;
            }
        }
        for stream in [&prefix, &lighting, &colors, &triangle, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let [Cmd::Draw(_), Cmd::Draw(draw), last @ Cmd::CopyXfb { .. }] = reference.cmds.as_slice()
        else {
            panic!("expected lit mesh before XFB");
        };
        let (expected, expected_xfb) = capture(&mut fifo, &reference);
        assert!(
            near(px(&expected, 68, 68), lit),
            "FIFO CLR0 frame {frame} channel {channel}: {:?}",
            px(&expected, 68, 68)
        );
        assert!(
            near(px(&expected, 88, 88), shaded),
            "FIFO CLR0 frame {frame} channel {channel}: {:?}",
            px(&expected, 88, 88)
        );
        assert_eq!(expected.depth[68 * 640 + 68] < 0xe0_0000, !rejected);
        assert_eq!(expected.depth[88 * 640 + 88] < 0xe0_0000, !rejected);
        host.gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        let output = if fallback {
            if mixed {
                let incoming_regs = xf.regs;
                let incoming_gen = xf.setup_gen;
                assert_eq!(sample_mixed(&malformed, frame), Err(Error::Malformed));
                assert_eq!(xf.regs, incoming_regs);
                assert_eq!(xf.setup_gen, incoming_gen);
            } else {
                assert_eq!(sample(&malformed, frame), Err(Error::Malformed));
            }
            for stream in [&lighting, &colors, &triangle, &copy] {
                host.gpu.feed(&stream.0, &host.mem, &mut Vec::new());
            }
            host.gpu.take_output()
        } else {
            let mut output = host.gpu.take_output();
            let fifo_shading = reference.shadings[draw.shading as usize];
            let mut shading = fifo_shading;
            let scene_ambient = [128, 64, 192, 255];
            if mixed {
                for field in [sh::TEV_COLOR + 2, sh::TEV_KONST] {
                    shading.0[field..field + 2].fill(0x8a_1040);
                }
                let colors = sample_mixed(&animation, frame).unwrap().unwrap();
                let incoming_regs = xf.regs;
                let incoming_gen = xf.setup_gen;
                let incoming_shading = shading;
                let prefix_digest = output.digest();
                assert_eq!(
                    colors.apply(&mut xf, scene_ambient, 0xff_fffe, &mut shading),
                    Err(Error::UnsupportedMaterial(
                        "MDL0 TEV color incoming BP mask"
                    )),
                );
                assert_eq!(shading.0, incoming_shading.0);
                assert_eq!(xf.regs, incoming_regs);
                assert_eq!(xf.setup_gen, incoming_gen);
                xf.write(0x1009, 1);
                let wrong_count = xf.regs;
                assert_eq!(
                    colors.apply(&mut xf, scene_ambient, 0xff_ffff, &mut shading),
                    Err(Error::UnsupportedColorAnimation("CLR0 XF channel count")),
                );
                assert_eq!(shading.0, incoming_shading.0);
                assert_eq!(xf.regs, wrong_count);
                assert_eq!(xf.setup_gen, incoming_gen + 1);
                assert_eq!(output.digest(), prefix_digest);
                xf.write(0x1009, 2);
                colors
                    .apply(&mut xf, scene_ambient, 0xff_ffff, &mut shading)
                    .unwrap();
                assert_eq!(shading.0, fifo_shading.0);
                assert_eq!(
                    &xf.regs[0x0a..0x0e],
                    &[ambient0, ambient1, 0x4070_40ff, 0xffff_ffff]
                );
                assert_eq!(&xf.regs[0x0e..0x12], &[0x106, 2, 2, 2]);
                assert_eq!(xf.setup_gen, incoming_gen + 5);
            } else {
                let patch = sample(&animation, frame).unwrap().unwrap();
                xf.write(0x1009, 1);
                let incoming_regs = xf.regs;
                let incoming_gen = xf.setup_gen;
                let prefix_digest = output.digest();
                assert_eq!(
                    patch.apply(&mut xf, scene_ambient),
                    Err(Error::UnsupportedColorAnimation("CLR0 XF channel count")),
                );
                assert_eq!(xf.regs, incoming_regs);
                assert_eq!(xf.setup_gen, incoming_gen);
                assert_eq!(output.digest(), prefix_digest);
                xf.write(0x1009, 2);
                patch.apply(&mut xf, scene_ambient).unwrap();
                assert_eq!(
                    &xf.regs[0x0a..0x0e],
                    &[ambient0, 0x0a37_3c80, 0x4070_40ff, 0xffff_ffff]
                );
                assert_eq!(&xf.regs[0x0e..0x12], &[0x106, 2, 2, 2]);
                assert_eq!(xf.setup_gen, incoming_gen + 4);
            }
            mesh.append_to(
                &mut output,
                &xf,
                Screen {
                    offset_x: 342.0,
                    offset_y: 342.0,
                },
                shading,
                draw.raster,
                draw.scissor,
            )
            .unwrap();
            output.cmds.push(*last);
            output
        };
        let (actual, actual_xfb) = capture(&mut host, &output);
        assert_eq!(
            px(&actual, 68, 68),
            px(&expected, 68, 68),
            "native CLR0 frame {frame} channel {channel}"
        );
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!((expected_xfb.width, expected_xfb.height), (56 * 2, 48 * 2));
        let lit_xfb = (24 * expected_xfb.width as usize + 24) * 4;
        assert!(near(
            expected_xfb.rgba[lit_xfb..lit_xfb + 4].try_into().unwrap(),
            lit
        ));
        assert_eq!(
            (actual_xfb.width, actual_xfb.height),
            (expected_xfb.width, expected_xfb.height)
        );
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        host.gpu.recycle(output);
    }
}

fn clr0_channel_model_fixture() -> Vec<u8> {
    use gx::u8_archive::Archive as U8;
    const NRM: usize = BRRES_MODEL_AT + MDL_SECOND_UV + 0x40;
    const OBJ: usize = BRRES_MODEL_AT + 0x180;
    let bytes = model_archive_with_arrays(
        &[0; 64],
        gx::texture::I8,
        &[0; 4],
        true,
        Some([[0; 4]; 2]),
        None,
        None,
        false,
    );
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x1c,
        &[MDL_SECOND_UV as u32, 0],
    );
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x100, &[0x70]);
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x11c, &[0x000c_0004]);
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x164,
        &[6.0f32, 7.0, 0.875].map(f32::to_bits),
    );
    set_archive_words(&mut packed, NRM + 0x14, &[0, 4, 0x000c_0002]);
    set_archive_words(
        &mut packed,
        NRM + 0x20,
        &[0.0f32, 0.0, 1.0, 0.0, 0.0, -1.0].map(f32::to_bits),
    );
    set_archive_words(&mut packed, OBJ + 0x0c, &[0x1400, 0, 4]);
    set_archive_words(&mut packed, OBJ + 0x30, &[0x600]);
    packed[OBJ + 0x4a..OBJ + 0x4c].fill(0);
    packed[OBJ + 0x50..OBJ + 0x52].fill(0xff);
    set_archive_words(&mut packed, OBJ + 0x40, &[6, 2]);
    let data = [0x90, 0, 6, 0, 0, 1, 0, 2, 0, 2, 1, 1, 1, 3, 1];
    set_archive_words(&mut packed, OBJ + 0x24, &[0x20, data.len() as u32, 0x7c]);
    packed[OBJ + 0xa0..OBJ + 0xa0 + data.len()].copy_from_slice(&data);
    let mut defs = Stream(Vec::new());
    defs.cp(0x50, 0x1400)
        .cp(0x60, 0)
        .cp(0x70, 9 | (4 << 10))
        .xf(0x1008, &[4]);
    set_archive_words(&mut packed, OBJ + 0x18, &[0x30, defs.0.len() as u32, 0x58]);
    packed[OBJ + 0x70..OBJ + 0x70 + defs.0.len()].copy_from_slice(&defs.0);
    packed[BRRES_MATERIAL_AT + 0x15] = 2;
    set_archive_words(
        &mut packed,
        BRRES_MATERIAL_AT + 0x3f0,
        &[
            9,
            0xa070_40ff,
            0x4050_6040,
            0x106,
            2, // MAT RGB and AMB alpha each write RGBA.
            4,
            0x1020_3040,
            0x0a1e_3c80,
            2,
            2, // AMB only, no scene product on channel 1.
        ],
    );
    packed
}

fn assert_mdl0_rigid_indexed_normals(textured: bool) {
    use gx::brres::{Archive as Brres, Error};
    use gx::host_mdl::{Error as GeometryError, RigidXfDrawError};
    use gx::texture::RGB565;
    use gx::u8_archive::Archive as U8;
    use gx::xf::{Screen, Xf};
    use gx::{sh, Cmd, Output, NO_TEXTURE};
    use render::XfbSelection;

    const FIRST: u32 = 0x7000;
    const SECOND: u32 = 0x9000;
    let Some(mut fifo) = rig() else { return };
    let texels = [[0xf8, 0].repeat(16), [0x07, 0xe0].repeat(16)]
        .concat()
        .repeat(2);
    if textured {
        fifo.mem
            .ram_mut(0x8000_0000 + TEX0, texels.len())
            .unwrap()
            .copy_from_slice(&texels);
    }
    let copy = |addr: u32, stream: &mut Stream| {
        stream
            .bp(0x49, 56 | (56 << 10))
            .bp(0x4a, 55 | (47 << 10))
            .bp(0x4b, addr >> 5)
            .bp(0x52, 1 << 14);
    };
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 255]);
    copy(FIRST, &mut prefix);
    let mut suffix = Stream(Vec::new());
    copy(SECOND, &mut suffix);

    let mut lit = Stream(Vec::new());
    let mut xf = Xf::default();
    let normal = if textured {
        [0.0f32, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let normal_matrix = if textured {
        // Invert the normal used for lighting so the brighter triangle
        // selects the opposite texture region from a transformed NRM.
        [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]
    } else {
        [0.0f32, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0]
    };
    let records: [(u16, &[u32]); 7] = [
        (0x0400, &normal_matrix.map(f32::to_bits)),
        (0x0603, &[0x8040_20ff]),
        (0x060a, &[80.0f32, 80.0, 10000.0].map(f32::to_bits)),
        (0x1009, &[1, 0x1020_30ff, 0, 0xffff_ffff]),
        (0x100e, &[0x106, 0, 0]), // Clamped diffuse, light 0, register RGB/alpha.
        (
            0x101a,
            &[320.0f32, 264.0, 16_777_216.0, 662.0, 606.0, 0.0].map(f32::to_bits),
        ),
        (
            0x1020,
            &[
                (1.0f32 / 320.0).to_bits(),
                (-1.0f32).to_bits(),
                (1.0f32 / 264.0).to_bits(),
                (-1.0f32).to_bits(),
                1.0f32.to_bits(),
                0,
                1,
            ],
        ),
    ];
    for (addr, words) in records {
        lit.xf(addr, words);
        for (i, &word) in words.iter().enumerate() {
            xf.write(u32::from(addr) + i as u32, word);
        }
    }
    let transform = brres_transform(0.0, 0.0);
    for (i, &value) in transform.model_to_view.as_flattened().iter().enumerate() {
        xf.write(i as u32, value.to_bits());
    }
    let vat = 9 | (4 << 10);
    lit.cp(0x50, (1 << 9) | (1 << 11))
        .cp(0x70, vat)
        .xf(0x1008, &[4]);
    if textured {
        // The oracle supplies precomputed ST directly. XF uses a separate
        // identity texture transform rather than deriving ST from NRM.
        let one = 1.0f32.to_bits();
        lit.cp(0x60, 1)
            .cp(0x70, vat | (1 << 21) | (4 << 22))
            .xf(0x1018, &[30 << 6])
            .xf(120, &[one, 0, 0, 0, 0, one, 0, 0])
            .xf(0x103f, &[1])
            .xf(0x1040, &[5 << 7])
            .bp(0x00, 0x11)
            .bp(0x28, 0x40)
            .bp(0xc0, 0x8_f8af)
            .bp(0xc1, 0x8_f2f0);
        texture(&mut lit, 0, TEX0, RGB565);
        for (i, value) in [0.0f32, 0.0, 0.375, 0.5, 0.0, 0.0, 0.0, 0.5]
            .into_iter()
            .enumerate()
        {
            xf.write(120 + i as u32, value.to_bits());
        }
        xf.write(0x1018, 30 << 6);
        xf.write(0x1040, 0x84);
    }
    lit.0.extend([0x90, 0, 6]);
    for (index, pos) in [
        [64.0f32, 64.0, 0.25],
        [96.0, 64.0, 0.5],
        [64.0, 96.0, 0.75],
        [64.0, 96.0, 0.75],
        [96.0, 64.0, 0.5],
        [96.0, 96.0, 0.875],
    ]
    .into_iter()
    .enumerate()
    {
        let nrm = if index < 3 {
            normal
        } else {
            normal.map(|x| -x)
        };
        for value in pos.into_iter().chain(nrm) {
            lit.0.extend(value.to_be_bytes());
        }
        if textured {
            let s = if index < 3 { 0.875f32 } else { 0.125 };
            lit.0.extend(s.to_be_bytes());
            lit.0.extend(0.5f32.to_be_bytes());
        }
    }
    for stream in [&prefix, &lit, &suffix] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let [_, Cmd::CopyXfb { .. }, Cmd::Draw(draw), last @ Cmd::CopyXfb { .. }] =
        reference.cmds.as_slice()
    else {
        panic!("expected one lit draw between copies");
    };
    let shading = reference.shadings[draw.shading as usize];
    let snapshot = |rig: &mut Rig, output: &Output| {
        rig.r
            .render(output, &output.vertices, true, SECOND, 0, 0)
            .unwrap();
        let efb = rig.r.efb_snapshot().unwrap();
        let xfb = [FIRST, SECOND].map(|addr| {
            rig.r
                .xfb_snapshot(XfbSelection::Exact(addr))
                .unwrap()
                .unwrap()
        });
        (efb, xfb)
    };
    let (expected, xfb) = snapshot(&mut fifo, &reference);
    let (left, right) = if textured {
        ([0, 32, 0, 255], [144, 0, 0, 255])
    } else {
        ([144, 96, 80, 255], [16, 32, 48, 255])
    };
    assert!(near(px(&expected, 68, 68), left));
    assert!(near(px(&expected, 88, 88), right));
    assert!((0x58_0000..0x5c_0000).contains(&expected.depth[68 * 640 + 68]));
    assert!(expected.depth[88 * 640 + 88] < 0xe0_0000);
    for copy in &xfb {
        assert_eq!((copy.width, copy.height), (112, 96));
    }
    let pixel = (24 * 112 + 24) * 4;
    assert_eq!(&xfb[0].rgba[pixel..pixel + 4], &[0, 0, 255, 255]);
    assert!(near(
        xfb[1].rgba[pixel..pixel + 4].try_into().unwrap(),
        left
    ));

    let model = model_archive_with_arrays(
        &texels,
        RGB565,
        &[0; 4],
        true,
        Some([[0; 4]; 2]),
        None,
        None,
        false,
    );
    let mut packed = U8::parse(&model)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    // The synthetic model builder reserves a directory and two-entry array
    // here. Author it as an NRM directory with a 0x20-byte array header.
    const NRM: usize = BRRES_MODEL_AT + MDL_SECOND_UV + 0x40;
    const OBJ: usize = BRRES_MODEL_AT + 0x180;
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x1c,
        &[MDL_SECOND_UV as u32, 0],
    );
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x100, &[0x70]);
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x11c, &[0x000c_0004]);
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x164,
        &[6.0f32, 7.0, 0.875].map(f32::to_bits),
    );
    set_archive_words(&mut packed, NRM + 0x14, &[0]);
    set_archive_words(&mut packed, OBJ + 0x0c, &[0x1400, 0, 4]);
    set_archive_words(&mut packed, OBJ + 0x30, &[0x600]);
    packed[OBJ + 0x4a..OBJ + 0x4c].fill(0);
    packed[OBJ + 0x50..OBJ + 0x52].fill(0xff);
    set_archive_words(&mut packed, OBJ + 0x40, &[6, 2]);
    let data = [0x90, 0, 6, 0, 0, 1, 0, 2, 0, 2, 1, 1, 1, 3, 1];
    set_archive_words(&mut packed, OBJ + 0x24, &[0x20, data.len() as u32, 0x7c]);
    packed[OBJ + 0xa0..OBJ + 0xa0 + data.len()].copy_from_slice(&data);
    let mut f32_normals = Vec::new();
    for x in normal.into_iter().chain(normal.map(|x| -x)) {
        f32_normals.extend(x.to_be_bytes());
    }
    for (format, divisor, stride, values) in [
        (1, 6, 3, &[64, 0, 0, 192, 0, 0][..]),
        (3, 14, 6, &[0x40, 0, 0, 0, 0, 0, 0xc0, 0, 0, 0, 0, 0][..]),
        (4, 0, 12, &f32_normals),
    ] {
        if textured && format != 4 {
            continue;
        }
        set_archive_words(
            &mut packed,
            NRM + 0x18,
            &[format, (divisor << 24) | (stride << 16) | 2],
        );
        packed[NRM + 0x20..NRM + 0x20 + values.len()].copy_from_slice(values);
        let vat = 9 | (format << 10);
        let mut defs = Stream(Vec::new());
        defs.cp(0x50, 0x1400)
            .cp(0x60, 0)
            .cp(0x70, vat)
            .xf(0x1008, &[4]);
        set_archive_words(&mut packed, OBJ + 0x18, &[0x30, defs.0.len() as u32, 0x58]);
        packed[OBJ + 0x70..OBJ + 0x70 + defs.0.len()].copy_from_slice(&defs.0);
        let brres = Brres::parse(&packed).unwrap();
        let name = b"fin-\xff";
        let model = brres.rigid_model(name).unwrap().unwrap();
        assert!(model.mesh(0).is_err());
        assert!(model.mesh(1).is_ok());
        let normal_mesh = brres.rigid_normal_mesh(name, 0).unwrap().unwrap();
        assert_eq!(normal_mesh.bind_matrix(), 0);
        for (at, word, error) in [
            (
                OBJ + 0x7e,
                vat | (1 << 9),
                GeometryError::Unsupported("VCD/VAT normal format"),
            ),
            (
                NRM + 0x1c,
                ((divisor ^ 1) << 24) | (stride << 16) | 2,
                GeometryError::Unsupported("normal array format"),
            ),
            (NRM, 0x20 + 2 * stride - 1, GeometryError::Malformed),
            (
                NRM + 0x1c,
                (divisor << 24) | (stride << 16) | 1,
                GeometryError::IndexOutOfBounds {
                    attribute: "NRM",
                    index: 1,
                },
            ),
        ] {
            let mut invalid = packed.clone();
            set_archive_words(&mut invalid, at, &[word]);
            assert_eq!(
                Brres::parse(&invalid)
                    .unwrap()
                    .rigid_normal_mesh(name, 0)
                    .err(),
                Some(Error::Geometry(error))
            );
        }
        let mut host = rig().unwrap();
        host.gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        let mut shading = shading;
        let uploaded = if textured {
            let uploaded = brres
                .upload_tex0(b"ink-\xfe", &mut host.gpu)
                .unwrap()
                .unwrap();
            shading.0[sh::TEX] = uploaded.binding().id;
            Some(uploaded)
        } else {
            None
        };
        let mut output = host.gpu.take_output();
        let before = output.digest();
        let screen = Screen {
            offset_x: 342.0,
            offset_y: 342.0,
        };
        if textured {
            xf.write(0x103f, 1);
            for (reg, allowed, rejected) in [
                (0x1040, 0x84, 0x86),
                (0x1040, 0x84, 5 << 7),
                (0x1012, 0, 1),
                (0x103f, 1, 2),
            ] {
                xf.write(reg, rejected);
                assert_eq!(
                    normal_mesh.append_to(
                        &mut output,
                        &xf,
                        screen,
                        shading,
                        draw.raster,
                        draw.scissor
                    ),
                    Err(RigidXfDrawError::UnsupportedXfState)
                );
                xf.write(reg, allowed);
            }
            for (word, bad) in [
                (sh::GENMODE, 0x10),
                (sh::GENMODE, 0x11 | (1 << 10)),
                (sh::GENMODE, 0x11 | (1 << 16)),
                (sh::TREF, 0x48),
                (sh::TREF, 0x41),
                (sh::TEX, NO_TEXTURE),
            ] {
                let mut invalid = shading;
                invalid.0[word] = bad;
                assert_eq!(
                    normal_mesh.append_to(
                        &mut output,
                        &xf,
                        screen,
                        invalid,
                        draw.raster,
                        draw.scissor
                    ),
                    Err(RigidXfDrawError::UnsupportedXfState)
                );
            }
            xf.write(122, f32::NAN.to_bits());
            assert_eq!(
                normal_mesh.append_to(&mut output, &xf, screen, shading, draw.raster, draw.scissor),
                Err(RigidXfDrawError::NonFiniteVertex { index: 0 })
            );
            xf.write(122, 0.375f32.to_bits());
        } else {
            xf.write(0x103f, 1);
            assert_eq!(
                normal_mesh.append_to(&mut output, &xf, screen, shading, draw.raster, draw.scissor),
                Err(RigidXfDrawError::UnsupportedXfState)
            );
            xf.write(0x103f, 0);
        }
        assert_eq!(output.digest(), before);
        assert_eq!(output.new_textures.len(), usize::from(textured));
        assert!(output.evicted.is_empty());
        normal_mesh
            .append_to(&mut output, &xf, screen, shading, draw.raster, draw.scissor)
            .unwrap();
        output.cmds.push(*last);
        let (actual, copies) = snapshot(&mut host, &output);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert!(copies
            .iter()
            .zip(&xfb)
            .all(|(got, want)| got.rgba == want.rgba));
        if let Some(uploaded) = uploaded {
            uploaded.release(&mut host.gpu);
            assert_eq!(host.gpu.take_output().evicted, [shading.0[sh::TEX]]);
        }
    }
}

#[test]
fn mdl0_indexed_rgba8_matches_blended_fifo_and_xfb() {
    assert_mdl0_mixed_packets(ModelArrays::Rgba);
}

#[test]
fn mdl0_packed_color_arrays_match_fifo_and_xfb() {
    for colors in [ModelArrays::Rgb8, ModelArrays::Rgbx8, ModelArrays::Rgba4] {
        assert_mdl0_mixed_packets(colors);
    }
}

#[test]
fn mdl0_second_indexed_color_matches_fifo_rgb_alpha_and_xfb() {
    use gx::brres::{Archive as Brres, Error, ModelDrawMaterial, ModelDrawPass, ModelDrawPose};
    use gx::host_draw::DisplayListSequence;
    use gx::host_mdl::Error as GeometryError;
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const FIRST: u32 = 0x7000;
    const SECOND: u32 = 0x9000;
    const XYZ: usize = BRRES_MODEL_AT + 0x100;
    const COLORS: usize = BRRES_MODEL_AT + 0x240;
    const SHAPE: usize = BRRES_MODEL_AT + MDL_SHAPE_1;
    const POS: u32 = 0x4000;
    const CLR0: u32 = 0x5000;
    const CLR1: u32 = 0x6000;
    const LIST: u32 = 0xa000;
    const VCD: u32 = (2 << 9) | (2 << 13) | (3 << 15);
    const VAT: u32 = 9 | (11 << 13) | (11 << 17);
    let Some(mut fifo) = rig() else { return };
    let colors0 = [[80, 0, 0, 240], [16, 32, 64, 8]];
    let colors1 = [[0, 128, 0, 128], [0, 0, 48, 64]];
    let copy = |stream: &mut Stream, addr| {
        stream
            .bp(0x49, 56 | (56 << 10))
            .bp(0x4a, 55 | (47 << 10))
            .bp(0x4b, addr >> 5)
            .bp(0x52, 1 << 14);
    };
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 255]);
    copy(&mut prefix, FIRST);
    let mut state = Stream(Vec::new());
    state
        .xf(0x1009, &[2])
        .xf(0x100e, &[1, 1, 1, 1])
        .bp(0x00, 0x421)
        .bp(0x28, 0x8_0000) // First stage raster 0, second stage raster 1.
        .bp(0xc2, 0x8_fac0) // Add the second channel's RGB.
        .bp(0xc3, 0x8_ffd0) // Use the second channel's alpha.
        .bp(0x41, 0xf4a9);
    let mut direct = Stream(state.0.clone());
    direct
        .cp(0x50, (1 << 9) | (1 << 13) | (1 << 15))
        .cp(0x60, 0)
        .cp(0x70, VAT)
        .xf(0x1008, &[2]);
    direct.0.extend([0x90, 0, 6]);
    for (i, xyz) in [
        [64.0f32, 64.0, 0.25],
        [96.0, 64.0, 0.5],
        [64.0, 96.0, 0.75],
        [64.0, 96.0, 0.75],
        [96.0, 64.0, 0.5],
        [96.0, 96.0, 0.875],
    ]
    .into_iter()
    .enumerate()
    {
        for component in xyz {
            direct.0.extend(component.to_be_bytes());
        }
        direct.0.extend(colors0[0]);
        direct.0.extend(colors1[usize::from(i >= 3)]);
    }
    let mut suffix = Stream(Vec::new());
    copy(&mut suffix, SECOND);
    for stream in [&prefix, &direct, &suffix] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let expected = fifo.gpu.take_output();
    let Cmd::Draw(draw) = expected.cmds[2] else {
        panic!("expected a dual-color draw")
    };
    let shading = expected.shadings[draw.shading as usize];
    let snapshot = |rig: &mut Rig, out: &Output| {
        rig.r
            .render(out, &out.vertices, true, SECOND, 0, 0)
            .unwrap();
        let efb = rig.r.efb_snapshot().unwrap();
        let xfb = [FIRST, SECOND].map(|addr| {
            rig.r
                .xfb_snapshot(XfbSelection::Exact(addr))
                .unwrap()
                .unwrap()
        });
        (efb, xfb)
    };
    let (efb, copies) = snapshot(&mut fifo, &expected);
    for (x, y, color) in [(68, 68, [40, 64, 127, 255]), (88, 88, [20, 0, 203, 255])] {
        assert!(
            near(px(&efb, x, y), color),
            "RGBA at {x},{y}: {:?}",
            px(&efb, x, y)
        );
        assert!(efb.depth[y * 640 + x] < 0xe0_0000);
        let byte = ((y - 56) * 2 * 112 + (x - 56) * 2) * 4;
        assert_eq!(&copies[0].rgba[byte..byte + 4], &[0, 0, 255, 255]);
        assert!(near(
            copies[1].rgba[byte..byte + 4].try_into().unwrap(),
            color
        ));
    }

    let bytes = model_archive_with_arrays(
        &[0; 128],
        gx::texture::RGB565,
        &[0; 4],
        true,
        None,
        Some([[0; 2]; 2]),
        Some([0; 4]),
        false,
    );
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    write_mdl0_shader_fixture(&mut packed, false);
    let shader = BRRES_MATERIAL_AT + 0x40;
    let material = BRRES_TWO_MAP_MATERIAL_AT;
    // One bound sampler, two raster channels and two texture-disabled stages.
    set_archive_words(&mut packed, material + 0x14, &[0x0102_0200]);
    set_archive_words(&mut packed, material + 0x2c, &[1]);
    packed[material + 0x44c..material + 0x480].fill(0);
    packed[shader + 0x11] = 0xff;
    for (offset, word) in [
        (0x86, 0xf600_0000),
        (0x8b, 0x2808_0000),
        (0x90, 0xc008_fffa),
        (0x95, 0xc208_fac0),
        (0x9a, 0xc108_ffd0),
        (0x9f, 0xc308_ffd0),
    ] {
        set_archive_words(&mut packed, shader + offset, &[word]);
    }
    // Reuse the empty ST slot for a two-record color directory. Both meshes
    // refer to the same two arrays with independent color indices.
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x20, &[0x240, 0]);
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x5c, &[12, 4]);
    set_archive_words(&mut packed, XYZ, &[0x70]);
    set_archive_words(&mut packed, XYZ + 0x1c, &[0x000c_0004]);
    set_archive_words(
        &mut packed,
        XYZ + 0x64,
        &[6.0f32, 7.0, 0.875].map(f32::to_bits),
    );
    set_archive_words(&mut packed, COLORS, &[56, 2, 0xffff_0000, 0x0001_0000]);
    for (slot, (offset, values)) in [(0x40, colors0), (0x70, colors1)].into_iter().enumerate() {
        let record = COLORS + offset;
        set_archive_words(&mut packed, COLORS + 36 + slot * 16, &[offset as u32]);
        set_archive_words(
            &mut packed,
            record,
            &[
                0x28,
                (BRRES_MODEL_AT as i32 - record as i32) as u32,
                0x20,
                0,
                slot as u32,
                1,
                5,
                0x0400_0002,
            ],
        );
        packed[record + 0x20..record + 0x28].copy_from_slice(values.as_flattened());
    }
    let mut indexed = Stream(vec![0x90, 0, 6]);
    for (i, pos) in [0, 1, 2, 2, 1, 3].into_iter().enumerate() {
        indexed.0.extend([pos, 0, 0, u8::from(i >= 3)]);
    }
    let mut defs = Stream(Vec::new());
    defs.cp(0x50, VCD)
        .cp(0x60, 0)
        .cp(0x70, VAT)
        .xf(0x1008, &[2]);
    for object in [BRRES_MODEL_AT + 0x180, SHAPE] {
        set_archive_words(&mut packed, object + 0x0c, &[VCD, 0, 2]);
        set_archive_words(
            &mut packed,
            object + 0x18,
            &[0x30, defs.0.len() as u32, 0x58],
        );
        set_archive_words(
            &mut packed,
            object + 0x24,
            &[0x20, indexed.0.len() as u32, 0x7c],
        );
        set_archive_words(&mut packed, object + 0x30, &[0x1a00]);
        set_archive_words(&mut packed, object + 0x40, &[6, 2]);
        packed[object + 0x4c..object + 0x50].copy_from_slice(&[0, 0, 0, 1]);
        packed[object + 0x50..object + 0x52].fill(0xff);
        packed[object + 0x70..object + 0x70 + defs.0.len()].copy_from_slice(&defs.0);
        packed[object + 0xa0..object + 0xa0 + indexed.0.len()].copy_from_slice(&indexed.0);
    }
    let name = b"fin-\xff";
    let material_name = b"coat-\xfd";
    let archive = Brres::parse(&packed).unwrap();
    let program = archive
        .mdl0_tev_program(name, material_name)
        .expect("authored TEV raster COLOR1")
        .unwrap();
    for (offset, byte) in [(material + 0x15, 1), (shader + 0x8c, 0x10)] {
        let mut invalid = packed.clone();
        invalid[offset] = byte;
        assert!(matches!(
            Brres::parse(&invalid)
                .unwrap()
                .mdl0_tev_program(name, material_name),
            Err(Error::UnsupportedMaterial("MDL0 direct TEV program"))
        ));
    }
    let mut authored_shading = shading;
    authored_shading.0[sh::GENMODE] &= 3 << 4;
    authored_shading.0[sh::TREF] = 0;
    authored_shading.0[sh::ENV..sh::ENV + 4].fill(0);
    program.apply(&mut authored_shading);
    for register in [
        sh::GENMODE,
        sh::TREF,
        sh::ENV,
        sh::ENV + 1,
        sh::ENV + 2,
        sh::ENV + 3,
    ] {
        assert_eq!(authored_shading.0[register], shading.0[register]);
    }
    let plan = archive
        .model_draw_plan(name, ModelDrawPass::Opaque)
        .unwrap()
        .unwrap();
    for (at, bytes, error) in [
        (
            SHAPE + 0x4e,
            &[0, 2][..],
            GeometryError::IndexOutOfBounds {
                attribute: "COLOR1 array",
                index: 2,
            },
        ),
        (
            SHAPE + 0x30,
            &0x1200u32.to_be_bytes(),
            GeometryError::Unsupported("object array flags"),
        ),
        (
            SHAPE + 0x7e,
            &(VAT ^ (1 << 17)).to_be_bytes(),
            GeometryError::Unsupported("VCD/VAT format"),
        ),
        (
            SHAPE + 0xa5,
            &[1],
            GeometryError::IndexOutOfBounds {
                attribute: "COLOR1",
                index: 256,
            },
        ),
    ] {
        let mut invalid = packed.clone();
        invalid[at..at + bytes.len()].copy_from_slice(bytes);
        assert_eq!(
            Brres::parse(&invalid)
                .unwrap()
                .model_draw_plan(name, ModelDrawPass::Opaque)
                .err(),
            Some(Error::Geometry(error))
        );
    }
    let transform = brres_transform(0.0, 0.0);
    let pose = ModelDrawPose {
        visible_bones: &[false, true],
        model_to_view: &[transform.model_to_view],
        view_to_clip: transform.view_to_clip,
    };
    state.0.extend(&defs.0);
    let matrix = transform.model_to_view.map(|row| row.map(f32::to_bits));
    state.xf(0, matrix.as_flattened());
    state
        .cp(0xa0, POS)
        .cp(0xb0, 12)
        .cp(0xa2, CLR0)
        .cp(0xb2, 4)
        .cp(0xa3, CLR1)
        .cp(0xb3, 4);
    let mut call = vec![0x40];
    call.extend((0x8000_0000 + LIST).to_be_bytes());
    call.extend((indexed.0.len() as u32).to_be_bytes());
    let sequence = DisplayListSequence::parse(&call, 1).unwrap();
    for (native, staged) in [(false, false), (true, false), (true, true)] {
        let mut host = rig().unwrap();
        for (addr, data) in [
            (POS, &packed[XYZ + 0x40..XYZ + 0x70]),
            (CLR0, colors0.as_flattened()),
            (CLR1, colors1.as_flattened()),
            (LIST, indexed.0.as_slice()),
        ] {
            host.mem
                .ram_mut(0x8000_0000 + addr, data.len())
                .unwrap()
                .copy_from_slice(data);
        }
        let mut port = GpuPort::default();
        port.start_thread(host.mem.view(), || {});
        port.feed(&prefix.0, &host.mem, &mut Vec::new());
        port.feed(&state.0, &host.mem, &mut Vec::new());
        if native {
            let sampler = port
                .upload_mdl0_sampler(&archive, name, material_name)
                .unwrap()
                .unwrap();
            let materials = [
                None,
                Some(ModelDrawMaterial {
                    sampler: &sampler,
                    shading: authored_shading,
                    raster: draw.raster,
                }),
            ];
            assert_eq!(
                port.replace_pure_model_fifo(&indexed.0, &plan, &pose, &materials, draw.scissor),
                Ok(false)
            );
            if staged {
                let mut stale_vat = Stream(Vec::new());
                // RGBA8 and RGBX8 have the same packet width but different alpha.
                stale_vat.cp(0x70, (VAT & !(0xf << 17)) | (4 << 17));
                port.feed(&stale_vat.0, &host.mem, &mut Vec::new());
                let replace = |port: &mut GpuPort| {
                    port.replace_model_fifo_with_setup(
                        &host.mem,
                        &sequence,
                        &[indexed.0.as_slice()],
                        &plan,
                        &pose,
                        &materials,
                        draw.scissor,
                    )
                };
                assert_eq!(replace(&mut port), Ok(false));
                port.feed(&defs.0, &host.mem, &mut Vec::new());
                assert_eq!(replace(&mut port), Ok(true));
            } else {
                port.submit_model_draws(&plan, &pose, &materials, draw.scissor)
                    .unwrap();
            }
            port.release_mdl0_sampler(sampler);
        } else {
            port.feed(&indexed.0, &host.mem, &mut Vec::new());
        }
        port.feed(&suffix.0, &host.mem, &mut Vec::new());
        let output = port.take_output();
        let (actual, captured) = snapshot(&mut host, &output);
        assert!(actual.color == efb.color && actual.depth == efb.depth);
        assert!(captured
            .iter()
            .zip(&copies)
            .all(|(actual, expected)| actual.rgba == expected.rgba));
        port.recycle(output);
    }
}

#[test]
fn mdl0_second_indexed_texcoord_matches_fifo_seams_and_xfb() {
    assert_mdl0_mixed_packets(ModelArrays::SecondUv);
}

#[test]
fn mdl0_eight_indexed_texcoords_match_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, Error, ModelDrawMaterial, ModelDrawPass, ModelDrawPose};
    use gx::host_draw::DisplayListSequence;
    use gx::host_mdl::Error as GeometryError;
    use gx::texture::RGB565;
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const FIRST: u32 = 0x7000;
    const SECOND: u32 = 0x9000;
    let Some(mut fifo) = rig() else { return };
    let pixels = [[0xf8, 0].repeat(16), [0x07, 0xe0].repeat(16)]
        .concat()
        .repeat(2);
    let load_texture = |mem: &mut Mem| {
        mem.ram_mut(0x8000_0000 + TEX0, pixels.len())
            .unwrap()
            .copy_from_slice(&pixels);
    };
    load_texture(&mut fifo.mem);
    let copy = |addr: u32, stream: &mut Stream| {
        stream
            .bp(0x49, 56 | (56 << 10))
            .bp(0x4a, 55 | (47 << 10))
            .bp(0x4b, addr >> 5)
            .bp(0x52, 1 << 14);
    };
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 255]);
    copy(FIRST, &mut prefix);
    let mut suffix = Stream(Vec::new());
    copy(SECOND, &mut suffix);
    let mut material_state = Stream(Vec::new());
    texture(&mut material_state, 0, TEX0, RGB565);
    material_state
        .bp(0x80, 0x102)
        .bp(0xc0, 0x8_fff8) // RGB = the first texture sample.
        .bp(0xc1, 0x8_ffe0)
        .bp(0xc2, 0x8_f8d0) // Add half of the second sample.
        .bp(0xc3, 0x8_ff80);
    let mut expanded = Stream(material_state.0.clone());
    expanded
        .cp(0x60, 5)
        .cp(0x70, 9 | (5 << 14) | (9 << 21))
        .cp(0x80, 9)
        .xf(0x103f, &[2])
        .xf(0x1040, &[5 << 7, 6 << 7])
        .bp(0x32, 7)
        .bp(0x33, 7)
        .bp(0x00, 0x412)
        .bp(0x28, 0x4_8040); // Sample direct ST0 and ST1 in the oracle.
    expanded.0.extend([0x90, 0, 3]);
    for (position, uv) in [
        ([64.0f32, 64.0, 0.25], [0.125f32, 0.375, 0.875, 0.625]),
        ([96.0, 64.0, 0.50], [0.875, 0.625, 0.125, 0.375]),
        ([64.0, 96.0, 0.75], [0.125, 0.375, 0.875, 0.625]),
    ] {
        for component in position {
            expanded.0.extend(component.to_be_bytes());
        }
        expanded.0.extend([255; 4]);
        for component in uv {
            expanded.0.extend(component.to_be_bytes());
        }
    }
    for stream in [&prefix, &expanded, &suffix] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let [_, Cmd::CopyXfb { .. }, Cmd::Draw(draw), Cmd::CopyXfb { .. }] = reference.cmds.as_slice()
    else {
        panic!("expected one textured FIFO draw between copies");
    };
    let snapshot = |rig: &mut Rig, output: &Output| {
        rig.r
            .render(output, &output.vertices, true, SECOND, 0, 0)
            .unwrap();
        let efb = rig.r.efb_snapshot().unwrap();
        let copies = [FIRST, SECOND].map(|addr| {
            rig.r
                .xfb_snapshot(XfbSelection::Exact(addr))
                .unwrap()
                .unwrap()
        });
        (efb, copies)
    };
    let (expected, copies) = snapshot(&mut fifo, &reference);
    assert!(near(px(&expected, 68, 68), [255, 128, 0, 255]));
    assert!(near(px(&expected, 87, 66), [128, 255, 0, 255]));
    assert!((0x58_0000..0x5c_0000).contains(&expected.depth[68 * 640 + 68]));
    let copy_pixel = |copy: &render::XfbSnapshot| -> [u8; 4] {
        assert_eq!((copy.width, copy.height), (112, 96));
        let offset = (24 * copy.width as usize + 24) * 4;
        copy.rgba[offset..offset + 4].try_into().unwrap()
    };
    assert_eq!(copy_pixel(&copies[0]), [0, 0, 255, 255]);
    assert!(near(copy_pixel(&copies[1]), [255, 128, 0, 255]));

    let bytes = model_archive_with_arrays(
        &pixels,
        RGB565,
        &[0; 4],
        true,
        None,
        Some([[1, 3], [7, 5]]),
        None,
        false,
    );
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    const OBJECT: usize = BRRES_MODEL_AT + MDL_SHAPE_1;
    const FLOAT_ST: usize = BRRES_MODEL_AT + 0x2c0;
    const FIXED_ST: usize = BRRES_MODEL_AT + MDL_SECOND_UV + 0x40;
    const TEX_SLOTS: [u16; 8] = [0, 0, 0, 0, 1, 0, 0, 1];
    const FLOAT_VAT: u32 = 9;
    const VAT_A: u32 = 9 | (FLOAT_VAT << 21);
    const VAT_B: u32 = FLOAT_VAT | (FLOAT_VAT << 9) | (FLOAT_VAT << 18) | (7 << 27);
    const VAT_C: u32 = 3 | (FLOAT_VAT << 5) | (FLOAT_VAT << 14) | (0x37 << 23);
    let float_uv = [[0.125f32, 0.25], [0.50, 0.25], [0.75, 0.875]];
    set_archive_words(
        &mut packed,
        FLOAT_ST,
        float_uv.map(|uv| uv.map(f32::to_bits)).as_flattened(),
    );
    set_archive_words(&mut packed, OBJECT + 0x0c, &[0x400, 0xaaaa, 0x80]);
    set_archive_words(&mut packed, OBJECT + 0x30, &[0x1f_e200]);
    for (dst, slot) in packed[OBJECT + 0x50..OBJECT + 0x60]
        .as_chunks_mut::<2>()
        .0
        .iter_mut()
        .zip(TEX_SLOTS)
    {
        *dst = slot.to_be_bytes();
    }
    let mut defs = Stream(Vec::new());
    defs.cp(0x50, 0x400)
        .cp(0x60, 0xaaaa)
        .cp(0x70, VAT_A)
        .cp(0x80, VAT_B)
        .cp(0x90, VAT_C)
        .xf(0x1008, &[0x80]);
    set_archive_words(
        &mut packed,
        OBJECT + 0x18,
        &[0x30, defs.0.len() as u32, 0x58],
    );
    packed[OBJECT + 0x70..OBJECT + 0x70 + defs.0.len()].copy_from_slice(&defs.0);
    let tex_indices = [
        [0, 0, 1, 1, 0, 2, 2, 1],
        [1, 2, 0, 2, 1, 0, 1, 0],
        [2, 1, 2, 0, 0, 1, 0, 1],
    ];
    let mut strip = vec![0x98, 0, 3];
    for (i, tex) in tex_indices.into_iter().enumerate() {
        strip.push(i as u8);
        strip.extend(tex);
    }
    set_archive_words(
        &mut packed,
        OBJECT + 0x24,
        &[0x20, strip.len() as u32, 0x7c],
    );
    packed[OBJECT + 0xa0..OBJECT + 0xa0 + strip.len()].copy_from_slice(&strip);
    strip.resize(32, 0);
    let archive = Brres::parse(&packed).unwrap();
    let plan = archive
        .model_draw_plan(b"fin-\xff", ModelDrawPass::Translucent)
        .unwrap()
        .unwrap();
    for (at, word) in [
        (OBJECT + 0x84, VAT_B ^ (1 << 28)),
        (OBJECT + 0x8a, VAT_C ^ 1),
        (OBJECT + 0x8a, VAT_C ^ (1 << 27)),
    ] {
        let mut bad = packed.clone();
        set_archive_words(&mut bad, at, &[word]);
        assert_eq!(
            Brres::parse(&bad)
                .unwrap()
                .model_draw_plan(b"fin-\xff", ModelDrawPass::Translucent)
                .err(),
            Some(Error::Geometry(GeometryError::Unsupported(
                "VCD/VAT format"
            )))
        );
    }
    let mut bad = packed.clone();
    bad[OBJECT + 0xa0 + 11] = 2;
    assert_eq!(
        Brres::parse(&bad)
            .unwrap()
            .model_draw_plan(b"fin-\xff", ModelDrawPass::Translucent)
            .err(),
        Some(Error::Geometry(GeometryError::IndexOutOfBounds {
            attribute: "TEX7 ST",
            index: 2
        }))
    );
    let transform = brres_transform(0.0, 0.0);
    let pose = ModelDrawPose {
        visible_bones: &[false, true],
        model_to_view: &[transform.model_to_view],
        view_to_clip: transform.view_to_clip,
    };
    let mut encoded = material_state;
    encoded.0.extend(&defs.0);
    let one = 1.0f32.to_bits();
    encoded
        .xf(
            0,
            transform
                .model_to_view
                .map(|row| row.map(f32::to_bits))
                .as_flattened(),
        )
        .xf(120, &[one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0])
        .xf(
            0x1018,
            &[
                (30 << 6) | (30 << 12) | (30 << 18) | (30 << 24),
                30 | (30 << 6) | (30 << 12) | (30 << 18),
            ],
        )
        .xf(0x103f, &[8])
        .cp(0xa0, 0x4000)
        .cp(0xb0, 12)
        .bp(0x00, 0x418)
        .bp(0x28, 0x7_8060); // Sample ST4 and ST7.
    for (i, slot) in TEX_SLOTS.into_iter().enumerate() {
        let (base, stride) = if slot == 0 { (0x5000, 8) } else { (0x6000, 4) };
        let i = i as u8;
        encoded
            .xf(0x1040 + u16::from(i), &[u32::from(5 + i) << 7])
            .cp(0xa4 + i, base)
            .cp(0xb4 + i, stride)
            .bp(0x30 + 2 * i, 7)
            .bp(0x31 + 2 * i, 7);
    }
    let call = [0x40, 0x80, 0, 0xa0, 0, 0, 0, 0, 32];
    let sequence = DisplayListSequence::parse(&call, 1).unwrap();
    let mut shading = reference.shadings[draw.shading as usize];
    shading.0[sh::GENMODE] = 0x418;
    shading.0[sh::TREF] = 0x7_8060;
    shading.0[sh::SU_SIZE + 4] = shading.0[sh::SU_SIZE];
    shading.0[sh::SU_SIZE + 7] = shading.0[sh::SU_SIZE + 1];
    for replace in [true, false] {
        let mut host = rig().unwrap();
        load_texture(&mut host.mem);
        for (addr, bytes) in [
            (
                0x8000_4000,
                &packed[BRRES_MODEL_AT + 0x140..BRRES_MODEL_AT + 0x164],
            ),
            (0x8000_5000, &packed[FLOAT_ST..FLOAT_ST + 24]),
            (0x8000_6000, &packed[FIXED_ST..FIXED_ST + 8]),
            (0x8000_a000, &strip),
        ] {
            host.mem
                .ram_mut(addr, bytes.len())
                .unwrap()
                .copy_from_slice(bytes);
        }
        let mut port = GpuPort::default();
        port.start_thread(host.mem.view(), || {});
        let sampler = port
            .upload_mdl0_sampler(&archive, b"fin-\xff", b"coat-\xfd")
            .unwrap()
            .unwrap();
        let materials = [
            None,
            Some(ModelDrawMaterial {
                sampler: &sampler,
                shading,
                raster: draw.raster,
            }),
        ];
        port.feed(&prefix.0, &host.mem, &mut Vec::new());
        port.feed(&encoded.0, &host.mem, &mut Vec::new());
        let attempt = |port: &mut GpuPort| {
            port.replace_model_fifo_with_setup(
                &host.mem,
                &sequence,
                &[&strip],
                &plan,
                &pose,
                &materials,
                draw.scissor,
            )
        };
        for (reg, original, change) in [
            (0x80, VAT_B, 1 << 28),
            (0x90, VAT_C, 1),
            (0x90, VAT_C, 1 << 27),
        ] {
            port.feed(
                &Stream(Vec::new()).cp(reg, original ^ change).0,
                &host.mem,
                &mut Vec::new(),
            );
            assert_eq!(attempt(&mut port), Ok(false));
            port.feed(
                &Stream(Vec::new()).cp(reg, original).0,
                &host.mem,
                &mut Vec::new(),
            );
        }
        if replace {
            assert_eq!(attempt(&mut port), Ok(true));
        } else {
            port.feed(&call, &host.mem, &mut Vec::new());
        }
        port.feed(&suffix.0, &host.mem, &mut Vec::new());
        let output = port.take_output();
        let [_, Cmd::CopyXfb { .. }, Cmd::Draw(model), Cmd::CopyXfb { .. }] =
            output.cmds.as_slice()
        else {
            panic!("expected one model draw between copies")
        };
        if replace {
            assert_eq!(model.count, 3);
            let first = model.first as usize;
            for (&index, indices) in output.indices[first..first + 3].iter().zip(tex_indices) {
                let expected = std::array::from_fn(|slot| {
                    let i = usize::from(indices[slot]);
                    let [s, t] = if slot == 4 || slot == 7 {
                        [[0.125, 0.375], [0.875, 0.625]][i]
                    } else {
                        float_uv[i]
                    };
                    [s, t, 1.0]
                });
                assert_eq!(output.vertices[index as usize].tex, expected);
            }
        }
        let (actual, captured) = snapshot(&mut host, &output);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert!(captured
            .iter()
            .zip(&copies)
            .all(|(got, want)| got.rgba == want.rgba));
    }
}

#[test]
fn mdl0_two_authored_texture_maps_match_fifo_and_retire_together() {
    assert_mdl0_mixed_packets(ModelArrays::SecondUvMaps);
}

#[test]
fn authored_mdl0_tev_program_matches_two_direct_fifo_stages_and_xfb() {
    assert_mdl0_mixed_packets(ModelArrays::AuthoredTev);
}

#[test]
fn authored_mdl0_tev_odd_and_max_stages_match_fifo_and_xfb() {
    for stages in [5, 16] {
        assert_mdl0_mixed_packets(ModelArrays::AuthoredTevStages(stages));
    }
}

#[test]
fn authored_mdl0_tev_r8_gt_matches_fifo_and_xfb() {
    assert_mdl0_mixed_packets(ModelArrays::AuthoredTevCompare);
}

#[test]
fn authored_mdl0_tev_rgb_compare_modes_match_fifo_and_xfb() {
    assert_mdl0_tev_compare_modes(false);
}

#[test]
fn authored_mdl0_tev_alpha_compare_modes_match_fifo_and_xfb() {
    assert_mdl0_tev_compare_modes(true);
}

fn assert_mdl0_tev_compare_modes(alpha: bool) {
    use gx::brres::{Archive as Brres, ModelDrawMaterial, ModelDrawPass, ModelDrawPose};
    use gx::texture::RGBA8;
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const FIRST: u32 = 0x30_000;
    const SECOND: u32 = 0x50_000;
    // Color environment BP words and independently authored RGB masks for
    // R8, GR16, BGR24 and componentwise RGB8, each in GT then EQ order.
    const RGB_CASES: [(u32, [u8; 5]); 8] = [
        (0x0b_8dcf, [7, 0, 0, 0, 0]),
        (0x0f_8dcf, [0, 0, 7, 7, 7]),
        (0x1b_8dcf, [0, 7, 0, 0, 7]),
        (0x1f_8dcf, [0, 0, 7, 7, 0]),
        (0x2b_8dcf, [0, 0, 7, 0, 7]),
        (0x2f_8dcf, [0, 0, 0, 7, 0]),
        (0x3b_8dcf, [1, 2, 4, 0, 2]),
        (0x3f_8dcf, [4, 0, 3, 7, 5]),
    ];
    // Packed compares use the same RGB A/B as above. A8 compares
    // 128 against texture alpha, with a deliberately different pattern.
    const ALPHA_CASES: [(u32, [u8; 5]); 8] = [
        (0x0b_d310, [7, 0, 0, 0, 0]),
        (0x0f_d310, [0, 0, 7, 7, 7]),
        (0x1b_d310, [0, 7, 0, 0, 7]),
        (0x1f_d310, [0, 0, 7, 7, 0]),
        (0x2b_d310, [0, 0, 7, 0, 7]),
        (0x2f_d310, [0, 0, 0, 7, 0]),
        (0x3b_d310, [0, 0, 0, 7, 7]),
        (0x3f_d310, [7, 7, 0, 0, 0]),
    ];
    let cases = if alpha { ALPHA_CASES } else { RGB_CASES };
    let Some(mut fifo) = rig() else { return };
    let mut columns = [[128, 128, 128, 255]; 8];
    columns[..5].copy_from_slice(&[
        [129, 127, 128, 128],
        [127, 129, 127, 128],
        [128, 128, 129, 129],
        [128, 128, 128, 127],
        [128, 129, 128, 127],
    ]);
    // Four 4×4 AR/GB tiles with constant texels down each column.
    let mut texels = Vec::new();
    for _ in 0..2 {
        for tile in columns.as_chunks::<4>().0 {
            for _ in 0..4 {
                texels.extend(tile.iter().flat_map(|&[r, _, _, a]| [a, r]));
            }
            for _ in 0..4 {
                texels.extend(tile.iter().flat_map(|&[_, g, b, _]| [g, b]));
            }
        }
    }
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let copy = |stream: &mut Stream, addr| {
        stream
            .bp(0x49, 56 | (56 << 10))
            .bp(0x4a, 167 | (87 << 10))
            .bp(0x4b, addr >> 5)
            .bp(0x52, 1 << 14);
    };
    let origin = |case: usize| ((case % 4) * 40, (case / 4) * 40);
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 224.0, 144.0, 0.875, [0, 0, 255, 255]);
    copy(&mut prefix, FIRST);
    let mut direct = Stream(Vec::new());
    texture(&mut direct, 0, TEX0, RGBA8);
    direct
        .cp(0x50, 1 << 9)
        .cp(0x60, 1)
        .cp(0x70, 9 | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x80, 0x102)
        .bp(0x00, 0x11)
        .bp(0x28, 0x3b_f040);
    if alpha {
        direct
            // Preserve RGB A=TEXC and B=HALF, and clamp the RGB output to white.
            .bp(0xc0, 0x8_8dfc)
            .bp(0xf6, 0x804) // Konst alpha = 128.
            .bp(0xe2, 128 << 12)
            .bp(0xe3, 0) // C0 alpha = 128.
            .bp(0xf3, (6 << 16) | (7 << 19) | 192); // Reject the low result.
    } else {
        direct.bp(0xc1, 0x8_ffe0).bp(0xf6, 4);
    }
    for (i, (control, _)) in cases.into_iter().enumerate() {
        let (dx, dy) = origin(i);
        direct.bp(0xc0 + u8::from(alpha), control);
        direct.0.extend([0x90, 0, 3]);
        for [x, y, z, s, t] in [
            [64.0f32, 64.0, 0.25, 0.0, 0.0],
            [96.0, 64.0, 0.5, 1.0, 0.0],
            [64.0, 96.0, 0.75, 0.0, 1.0],
        ] {
            for value in [x + dx as f32, y + dy as f32, z, s, t] {
                direct.0.extend(value.to_be_bytes());
            }
        }
    }
    let mut suffix = Stream(Vec::new());
    copy(&mut suffix, SECOND);
    for stream in [&prefix, &direct, &suffix] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let Cmd::Draw(draw) = reference.cmds[2] else {
        panic!("expected a compare draw after the initial copy");
    };
    let snapshot = |rig: &mut Rig, out: &Output| {
        rig.r
            .render(out, &out.vertices, true, SECOND, 0, 0)
            .unwrap();
        let efb = rig.r.efb_snapshot().unwrap();
        let copies = [FIRST, SECOND].map(|addr| {
            rig.r
                .xfb_snapshot(XfbSelection::Exact(addr))
                .unwrap()
                .unwrap()
        });
        (efb, copies)
    };
    let (expected, copies) = snapshot(&mut fifo, &reference);
    for (i, (_, pixels)) in cases.into_iter().enumerate() {
        let (dx, dy) = origin(i);
        for (column, mask) in pixels.into_iter().enumerate() {
            let (x, y) = (66 + dx + column * 4, 68 + dy);
            let depth = expected.depth[y * 640 + x];
            let rgba = if alpha && mask == 0 {
                // Alpha is 128 and the PE test preserves the blue quad.
                assert!(depth.abs_diff(0xe0_0000) <= 1, "mode {i}, column {column}");
                [0, 0, 255, 255]
            } else {
                // A true alpha comparison adds 128 and clamps to opaque.
                assert!(depth < 0xe0_0000, "mode {i}, column {column}");
                if column == 0 {
                    assert!((0x54_0000..0x5b_0000).contains(&depth));
                }
                [mask & 1, (mask >> 1) & 1, (mask >> 2) & 1, 1].map(|on| on * 255)
            };
            assert_eq!(px(&expected, x, y), rgba, "mode {i}, column {column}");
            let byte = ((y - 56) * 2 * 336 + (x - 56) * 2) * 4;
            assert_eq!(&copies[0].rgba[byte..byte + 4], &[0, 0, 255, 255]);
            assert_eq!(&copies[1].rgba[byte..byte + 4], &rgba);
        }
    }
    assert_eq!((copies[1].width, copies[1].height), (336, 176));

    // Reserve shader space using the paired builder, then author one TEX0
    // sampler and one stage. The second ST directory entry remains unused.
    let bytes = model_archive_with_arrays(
        &texels,
        RGBA8,
        &[0; 4],
        true,
        None,
        Some([[0; 2]; 2]),
        Some([0; 4]),
        false,
    );
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    write_mdl0_shader_fixture(&mut packed, false);
    let shader = BRRES_MATERIAL_AT + 0x40;
    let material = BRRES_TWO_MAP_MATERIAL_AT;
    set_archive_words(&mut packed, material + 0x14, &[0x0101_0100]);
    set_archive_words(&mut packed, material + 0x2c, &[1]);
    packed[material + 0x44c..material + 0x480].fill(0);
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x2c0,
        &[0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0].map(f32::to_bits),
    );
    packed[shader + 0x0c] = 1;
    packed[shader + 0x11] = 0xff;
    let (env_word, env_base) = if alpha {
        set_archive_words(&mut packed, shader + 0x86, &[0xf600_0800]);
        set_archive_words(&mut packed, shader + 0x90, &[0xc008_8dfc]);
        (0x9a, 0xc10b_d310)
    } else {
        set_archive_words(&mut packed, shader + 0x86, &[0xf600_0000]);
        set_archive_words(&mut packed, shader + 0x9a, &[0xc108_ffe0]);
        (0x90, 0xc00b_8dcf)
    };
    set_archive_words(&mut packed, shader + 0x8b, &[0x283b_f040]);
    for at in [0x94, 0x9e, 0xa8] {
        packed[shader + at..shader + at + 5].fill(0);
    }
    let mut programs = Vec::new();
    // Author the file words from the SDK's width and condition fields.
    for width in 0..4 {
        for equality in 0..2 {
            let control = env_base | (width << 20) | (equality << 18);
            set_archive_words(&mut packed, shader + env_word, &[control]);
            programs.push(
                Brres::parse(&packed)
                    .unwrap()
                    .mdl0_tev_program(b"fin-\xff", b"coat-\xfd")
                    .unwrap_or_else(|error| {
                        panic!("TEV compare alpha={alpha}, width {width}, equality {equality}: {error:?}")
                    })
                    .unwrap(),
            );
        }
    }

    let archive = Brres::parse(&packed).unwrap();
    let plan = archive
        .model_draw_plan(b"fin-\xff", ModelDrawPass::Opaque)
        .unwrap()
        .unwrap();
    let mut host = rig().unwrap();
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    port.feed(&prefix.0, &host.mem, &mut Vec::new());
    let sampler = port
        .upload_mdl0_sampler(&archive, b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    for (i, program) in programs.into_iter().enumerate() {
        let (dx, dy) = origin(i);
        let mut transform = brres_transform(dx as f32, 0.0);
        transform.model_to_view[1][3] += dy as f32;
        let pose = ModelDrawPose {
            visible_bones: &[false, true],
            model_to_view: &[transform.model_to_view],
            view_to_clip: transform.view_to_clip,
        };
        let mut shading = reference.shadings[draw.shading as usize];
        let env = sh::ENV + usize::from(alpha);
        shading.0[env] = 0;
        program.apply(&mut shading);
        assert_eq!(shading.0[env], cases[i].0);
        port.submit_model_draws(
            &plan,
            &pose,
            &[
                None,
                Some(ModelDrawMaterial {
                    sampler: &sampler,
                    shading,
                    raster: draw.raster,
                }),
            ],
            draw.scissor,
        )
        .unwrap();
    }
    port.feed(&suffix.0, &host.mem, &mut Vec::new());
    port.release_mdl0_sampler(sampler);
    let out = port.take_output();
    assert_eq!(out.new_textures.len(), 1);
    assert_eq!(out.draw_ops, 9);
    let (actual, actual_copies) = snapshot(&mut host, &out);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    for (actual, expected) in actual_copies.iter().zip(&copies) {
        assert_eq!(
            (actual.addr, actual.width, actual.height),
            (expected.addr, expected.width, expected.height)
        );
        assert!(actual.rgba == expected.rgba);
    }
    port.recycle(out);
}

#[test]
fn authored_mdl0_static_node_tree_matches_parented_fifo_and_xfb() {
    assert_mdl0_mixed_packets(ModelArrays::StaticNodePose);
}

#[test]
fn authored_mdl0_node_rotations_match_3d_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, ModelDrawMaterial};
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const COPY: u32 = 0x7000;
    let Some(mut fifo) = rig() else { return };
    let pixels = [72; 64];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, pixels.len())
        .unwrap()
        .copy_from_slice(&pixels);
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(40.0, 32.0, 152.0, 136.0, 0.875, [8, 36, 128, 255]);
    let mut mesh = Stream(Vec::new());
    texture(&mut mesh, 0, TEX0, gx::texture::I8);
    texgen(&mut mesh);
    mesh.bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_fff8)
        .bp(0xc1, 0x8_ffe0);
    mesh.0.extend([0x90, 0, 3]);
    // Parent Z+90 and child X+90, with different nonuniform scales.
    // The local vertices are (2,3,1/4), (6,3,1/2), and (2,7,3/4).
    for vertex in [
        [76.0_f32, 72.0, 0.25],
        [84.0, 120.0, 0.25],
        [92.0, 72.0, 0.5],
    ] {
        mesh.0.extend(vertex.map(f32::to_be_bytes).as_flattened());
        mesh.0.extend([255; 4]);
    }
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (32 << 10))
        .bp(0x4a, 111 | (103 << 10))
        .bp(0x4b, COPY >> 5)
        .bp(0x52, 1 << 14);
    for stream in [&prefix, &mesh, &copy] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(_), Cmd::Draw(draw), Cmd::CopyXfb { .. }] = reference.cmds.as_slice() else {
        panic!("expected parented mesh before XFB copy");
    };
    let capture = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, COPY, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(COPY))
                .unwrap()
                .unwrap(),
        )
    };
    let (expected, expected_xfb) = capture(&mut fifo, &reference);
    let (front, background) = ([72, 72, 72, 255], [8, 36, 128, 255]);
    assert_eq!(px(&expected, 82, 80), front);
    assert_eq!(px(&expected, 86, 80), front);
    assert_eq!(px(&expected, 74, 80), background);
    assert!((0x51_0000..0x57_0000).contains(&expected.depth[80 * 640 + 82]));
    assert!((0x61_0000..0x67_0000).contains(&expected.depth[80 * 640 + 86]));
    assert!(expected.depth[80 * 640 + 74].abs_diff(0xe0_0000) <= 1);
    assert_eq!((expected_xfb.width, expected_xfb.height), (224, 208));
    let copied_pixel = |x: usize| {
        let byte = ((2 * (80 - 32)) * 224 + 2 * (x - 40)) * 4;
        &expected_xfb.rgba[byte..byte + 4]
    };
    assert_eq!(copied_pixel(82), front);
    assert_eq!(copied_pixel(74), background);

    let asset = model_archive(&pixels, gx::texture::I8, &[0; 4], true);
    let mut packed = U8::parse(&asset)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    write_mdl0_node_pose_fixture(&mut packed);
    let root = BRRES_MODEL_AT + MDL_BONE_1;
    let child = BRRES_MODEL_AT + MDL_BONE_0;
    for (bone, flags, scale, rotation, translation) in [
        (
            root,
            0x100,
            [2.0_f32, 1.0, 0.5],
            [0.0_f32, 0.0, 90.0],
            [4.0_f32, 0.0, 0.125],
        ),
        (
            child,
            0,
            [1.0, 0.5, 2.0],
            [90.0, 0.0, 0.0],
            [-1.0, 2.0, 0.25],
        ),
    ] {
        set_archive_words(&mut packed, bone + 0x14, &[flags]);
        set_archive_words(&mut packed, bone + 0x20, &scale.map(f32::to_bits));
        set_archive_words(&mut packed, bone + 0x2c, &rotation.map(f32::to_bits));
        set_archive_words(&mut packed, bone + 0x38, &translation.map(f32::to_bits));
    }
    let root_to_view = [
        [16.0, 0.0, 0.0, 36.0],
        [0.0, 6.0, 0.0, 60.0],
        [0.0, 0.0, 0.25, 0.0],
    ];
    let projection = brres_transform(0.0, 0.0).view_to_clip;
    let archive = Brres::parse(&packed).unwrap();
    let pose = archive
        .mdl0_static_pose(b"fin-\xff", root_to_view)
        .expect("authored XYZ rotation in the static NodeTree")
        .unwrap();
    let pose = pose.draw_pose(projection);
    assert_eq!(pose.visible_bones, [false, true]);
    assert_eq!(
        pose.model_to_view,
        [
            [
                [0.0, 0.0, 32.0, 68.0],
                [12.0, 0.0, 0.0, 48.0],
                [0.0, 0.0625, 0.0, 0.0625]
            ],
            [
                [0.0, -16.0, 0.0, 100.0],
                [12.0, 0.0, 0.0, 60.0],
                [0.0, 0.0, 0.125, 0.03125]
            ],
        ]
    );
    // The translation-only clip binds the root and names an absent bone.
    // It replaces the root basis and preserves the unbound child's X rotation.
    let animation = chr0_fixture(ChrFixture::Translation);
    let sampled = Brres::parse(&animation)
        .unwrap()
        .bind_mdl0_translation_animation(b"shift-\xff", &archive, b"fin-\xff")
        .unwrap()
        .unwrap()
        .pose_at(0.0, root_to_view)
        .unwrap();
    assert_eq!(
        sampled.draw_pose(projection).model_to_view[0],
        [
            [16.0, 0.0, 0.0, 36.0],
            [0.0, 0.0, -12.0, 66.0],
            [0.0, 0.125, 0.0, 0.125],
        ]
    );
    for (at, word) in [
        (child + 0x14, 4),    // ROT_ZERO contradicts the authored X rotation.
        (child + 0x14, 0x80), // Unsupported Softimage node flag.
        (child + 0x2c, f32::NAN.to_bits()),
        (child + 0x2c, 1.0e6_f32.to_bits()), // Outside the supported lookup range.
    ] {
        let mut invalid = packed.clone();
        set_archive_words(&mut invalid, at, &[word]);
        assert!(Brres::parse(&invalid)
            .unwrap()
            .mdl0_static_pose(b"fin-\xff", root_to_view)
            .is_err());
    }

    let plan = archive.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    let sampler = port
        .upload_mdl0_sampler(&archive, b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    let mut shading = reference.shadings[draw.shading as usize];
    for word in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
        shading.0[word] = 0;
    }
    let materials = [
        None,
        Some(ModelDrawMaterial {
            sampler: &sampler,
            shading,
            raster: draw.raster,
        }),
    ];
    port.feed(&prefix.0, &host.mem, &mut Vec::new());
    port.submit_model_draws(&plan, &pose, &materials, draw.scissor)
        .unwrap();
    port.feed(&copy.0, &host.mem, &mut Vec::new());
    let out = port.take_output();
    assert_eq!(out.draw_ops, 2);
    let (actual, actual_xfb) = capture(&mut host, &out);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert_eq!(
        (actual_xfb.addr, actual_xfb.width, actual_xfb.height),
        (expected_xfb.addr, 224, 208)
    );
    assert!(actual_xfb.rgba == expected_xfb.rgba);
    port.recycle(out);
    port.release_mdl0_sampler(sampler);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModelArrays {
    Float,
    Signed,
    Byte,
    Unsigned,
    Rgba,
    Rgb8,
    Rgbx8,
    Rgba4,
    SecondUv,
    SecondUvMaps,
    AuthoredTev,
    AuthoredTevCompare,
    AuthoredTevStages(u8),
    StaticNodePose,
}

fn assert_mdl0_mixed_packets(arrays: ModelArrays) {
    use gx::brres::{Archive as Brres, Error, ModelDrawMaterial, ModelDrawPass, ModelDrawPose};
    use gx::host_draw::DisplayListSequence;
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Event, Output};
    use render::XfbSelection;

    const FIRST: u32 = 0x7000;
    const SECOND: u32 = 0x9000;
    let Some(mut fifo) = rig() else { return };
    let signed_positions = matches!(arrays, ModelArrays::Signed | ModelArrays::Byte);
    let packed_color = match arrays {
        ModelArrays::Rgb8 => Some((0, 1, 3, &[240, 16, 32, 24, 248, 56][..])),
        ModelArrays::Rgbx8 => Some((0, 2, 4, &[240, 16, 32, 3, 24, 248, 56, 250][..])),
        ModelArrays::Rgba4 => Some((1, 3, 2, &[0xf0, 0x08, 0x0f, 0x04][..])),
        _ => None,
    };
    let vertex_color = arrays == ModelArrays::Rgba || packed_color.is_some();
    let color_stride = packed_color.map_or(4, |(_, _, stride, _)| stride);
    let color_vat = packed_color.map_or(11, |(components, format, _, _)| components | format << 1);
    let tev_compare = arrays == ModelArrays::AuthoredTevCompare;
    let tev_stages = match arrays {
        ModelArrays::AuthoredTev | ModelArrays::AuthoredTevCompare => 2,
        ModelArrays::AuthoredTevStages(count) => count,
        _ => 0,
    };
    let authored_tev = tev_stages != 0;
    let authored_pose = arrays == ModelArrays::StaticNodePose;
    let dual_maps = authored_tev || arrays == ModelArrays::SecondUvMaps;
    let second_uv = dual_maps || arrays == ModelArrays::SecondUv;
    // Independent direct RGBA8 for the FIFO comparison, including the opaque
    // alpha of RGBX8 and the expanded RGBA4 alpha nibbles.
    let colors = match arrays {
        ModelArrays::Rgb8 | ModelArrays::Rgbx8 => [[240, 16, 32, 255], [24, 248, 56, 255]],
        ModelArrays::Rgba4 => [[255, 0, 0, 136], [0, 255, 0, 68]],
        _ => [[255, 0, 0, 128], [0, 255, 0, 64]],
    };
    let pixels = [0, 0, 0x11, 0x11].repeat(8);
    let palette = [0xfc, 0, 0x83, 0xe0]; // opaque red and green
    let second_palette = [0x83, 0xff, 0x80, 0x1f]; // opaque cyan and blue
    let load_texture = |mem: &mut Mem| {
        mem.ram_mut(0x8000_0000 + TEX0, pixels.len())
            .unwrap()
            .copy_from_slice(&pixels);
        mem.ram_mut(0x8000_0000 + TEX1, palette.len())
            .unwrap()
            .copy_from_slice(&palette);
        if dual_maps {
            mem.ram_mut(0x8000_0000 + TEX1 + 32, second_palette.len())
                .unwrap()
                .copy_from_slice(&second_palette);
        }
    };
    load_texture(&mut fifo.mem);
    let copy = |stream: &mut Stream, addr| {
        stream
            .bp(0x49, 56 | (56 << 10))
            .bp(0x4a, 55 | (47 << 10))
            .bp(0x4b, addr >> 5)
            .bp(0x52, 1 << 14);
    };
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 255]);
    copy(&mut prefix, FIRST);
    let mut model_fifo = Stream(Vec::new());
    texture(&mut model_fifo, 0, TEX0, gx::texture::C4);
    model_fifo
        .cp(0x60, 1)
        .cp(0x70, 9 | (5 << 14) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7]) // Direct ST from TEX0.
        .bp(0x80, 0x102)
        .bp(0x64, TEX1 >> 5)
        .bp(0x65, 0x100 | (1 << 10))
        .bp(0x98, 0x100 | (2 << 10))
        .bp(0x00, 0x4011) // Cull backfaces so odd strip winding is visible.
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_fff8)
        .bp(0xc1, 0x8_ffe0)
        .bp(0xf6, 4 | (4 << 9))
        .bp(0x41, 0xf4a9);
    if vertex_color {
        model_fifo
            .bp(0x28, 0)
            .bp(0xc0, 0x8_fffa) // TEV color = raster RGB.
            .bp(0xc1, 0x8_ffd0); // TEV alpha = raster alpha.
    }
    if second_uv {
        model_fifo
            .cp(0x60, 5) // Both coordinates direct in the independent reference.
            .cp(0x80, 9)
            .xf(0x103f, &[2])
            .xf(0x1041, &[6 << 7]) // Direct ST from TEX1.
            .bp(0x00, 0x4412)
            .bp(0x28, 0x4_8040) // Sample map 0 with both coords.
            .bp(0x32, 7)
            .bp(0x33, 7)
            .bp(0xc2, 0x8_f8c0) // Add the second sample to previous RGB.
            .bp(0xc3, 0x8_ff80); // Keep the previous alpha.
    }
    if dual_maps {
        // Use the same CI4 index image, a separate TLUT and repeat on map 1.
        texture(&mut model_fifo, 1, TEX0, gx::texture::C4);
        model_fifo
            .bp(0x81, 0x101)
            .bp(0x64, (TEX1 + 32) >> 5)
            .bp(0x65, 0x101 | (1 << 10))
            .bp(0x99, 0x101 | (2 << 10))
            .bp(0x28, 0x4_9040);
    }
    if tev_stages > 2 {
        model_fifo.bp(0x00, 0x4012 | (u32::from(tev_stages - 1) << 10));
        model_fifo.bp(0x27, 0xff_ffff);
        for (i, [r, g, b]) in [[2, 4, 6], [4, 2, 8], [8, 6, 4], [6, 8, 2]]
            .into_iter()
            .enumerate()
        {
            model_fifo
                .bp(0xe0 + 2 * i as u8, 0x80_0000 | r)
                .bp(0xe1 + 2 * i as u8, 0x80_0000 | (g << 12) | b);
        }
        for (pair, swap) in [4, 14, 6, 12, 4, 13, 8, 14].into_iter().enumerate() {
            let pair = pair as u8;
            let mut konst = swap;
            let mut order = 0;
            for half in 0..2 {
                let stage = pair * 2 + half;
                let (route, color, alpha) = if stage == 0 {
                    konst |= 4 << 9; // Alpha konst is one half.
                    (0x40, 0x8_fff8, 0x8_ffe0)
                } else if stage == 1 {
                    (0x3bf, 0x38_fff0, 0x8_ff80)
                } else if stage == tev_stages - 1 {
                    (0x49, 0x8_f8d0, 0x38_ff84)
                } else {
                    if stage < tev_stages {
                        konst |= (12 + u32::from(stage % 4)) << (4 + 10 * half);
                    }
                    (0x3bf, 0x8_fec0, 0x8_ff80)
                };
                order |= route << (12 * half);
                if stage < tev_stages {
                    model_fifo
                        .bp(0xc0 + 2 * stage, color)
                        .bp(0xc1 + 2 * stage, alpha);
                }
            }
            model_fifo.bp(0xf6 + pair, konst);
            if 2 * pair < tev_stages {
                model_fifo.bp(0x28 + pair, order);
            }
        }
    } else if authored_tev {
        if tev_compare {
            model_fifo
                // If red > 128, add TEXC to 128, otherwise keep 128.
                // Clamp RGB to a byte and save it in TEV register C0.
                .bp(0xc0, 0x4b_8d8d)
                // Read C0 as an unsigned input and modulate by TEXMAP1.
                .bp(0xc2, 0x8_f28f)
                .bp(0xc3, 0x8_ff84); // Swap the second texture's red and blue.
        } else {
            model_fifo
                .bp(0x28, 0x4_0049) // Sample map 1 before map 0.
                .bp(0xc1, 0x8_ffe4); // Swap the first texture's red and blue.
        }
        model_fifo
            .bp(0xf8, 6)
            .bp(0xf9, 0x45_000c)
            .bp(0xfa, 4)
            .bp(0xfb, 13)
            .bp(0xfc, 8)
            .bp(0xfd, 14)
            .bp(0x27, 0xff_ffff);
    }
    // Spell out both strip faces in clockwise order. The last triangle
    // changes the color or UV at shared positions.
    let state_bytes = model_fifo.0.len();
    let left_u = if arrays == ModelArrays::Signed {
        -0.125_f32
    } else {
        0.125
    };
    model_fifo.0.extend([0x90, 0, 9]);
    let last_left_u = if vertex_color || second_uv {
        left_u
    } else {
        0.875
    };
    for (i, ([x, y, z], [u, v])) in [
        ([64.0_f32, 64.0, 0.25], [left_u, 0.125]),
        ([96.0, 64.0, 0.50], [0.875, 0.125]),
        ([64.0, 96.0, 0.75], [left_u, 0.875]),
        ([64.0, 96.0, 0.75], [left_u, 0.875]),
        ([96.0, 64.0, 0.50], [0.875, 0.125]),
        ([96.0, 96.0, 0.875], [0.875, 0.875]),
        ([64.0, 64.0, 0.25], [last_left_u, 0.125]),
        ([96.0, 64.0, 0.50], [0.875, 0.125]),
        ([64.0, 96.0, 0.75], [last_left_u, 0.875]),
    ]
    .into_iter()
    .enumerate()
    {
        for value in [x, y, z] {
            model_fifo.0.extend(value.to_be_bytes());
        }
        model_fifo.0.extend(if vertex_color {
            colors[usize::from(i >= 6)]
        } else {
            [255; 4]
        });
        for value in [u, v] {
            model_fifo.0.extend(value.to_be_bytes());
        }
        if second_uv {
            let u = if dual_maps {
                if i < 6 {
                    1.875f32
                } else {
                    1.125
                }
            } else if i < 6 {
                0.125
            } else {
                0.875
            };
            for value in [u, 0.125] {
                model_fifo.0.extend(value.to_be_bytes());
            }
        }
    }
    let mut suffix = Stream(Vec::new());
    copy(&mut suffix, SECOND);
    for stream in [&prefix, &model_fifo, &suffix] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(_), Cmd::CopyXfb { addr: FIRST, .. }, Cmd::Draw(draw), Cmd::CopyXfb { addr: SECOND, .. }] =
        reference.cmds.as_slice()
    else {
        panic!("expected FIFO model between two copies");
    };
    let snapshot = |rig: &mut Rig, out: &Output| {
        rig.r
            .render(out, &out.vertices, true, SECOND, 0, 0)
            .unwrap();
        let efb = rig.r.efb_snapshot().unwrap();
        let xfb = [FIRST, SECOND].map(|addr| {
            rig.r
                .xfb_snapshot(XfbSelection::Exact(addr))
                .unwrap()
                .unwrap()
        });
        (efb, xfb)
    };
    let (expected, copies) = snapshot(&mut fifo, &reference);
    let (overlap, right, lower) = if tev_stages == 5 {
        ([112, 39, 146, 255], [36, 35, 193, 255], [64, 4, 193, 255])
    } else if tev_stages == 16 {
        ([112, 61, 171, 255], [49, 48, 207, 255], [64, 17, 207, 255])
    } else if tev_compare {
        // Map 0 triggers the comparison with red and misses with green.
        // Map 1 masks to red on the first draw and yellow on the overlap.
        // The match would wrap to red=127 if stage 0 omitted its clamp.
        ([192, 64, 63, 255], [64, 0, 127, 255], [128, 0, 127, 255])
    } else if matches!(arrays, ModelArrays::Rgb8 | ModelArrays::Rgbx8) {
        (colors[1], colors[0], colors[0])
    } else if arrays == ModelArrays::Rgba4 {
        ([100, 68, 87, 255], [136, 0, 119, 255], [136, 0, 119, 255])
    } else if vertex_color {
        ([96, 64, 95, 255], [128, 0, 127, 255], [128, 0, 127, 255])
    } else if dual_maps && !authored_tev {
        ([192, 128, 255, 255], [0, 128, 255, 255], [128, 0, 255, 255])
    } else if second_uv {
        (
            [192, 128, 63, 255],
            [128, 128, 127, 255],
            [128, 0, 127, 255],
        )
    } else {
        ([64, 128, 63, 255], [0, 128, 127, 255], [128, 0, 127, 255])
    };
    assert!(near(px(&expected, 68, 68), overlap));
    assert!(near(px(&expected, 88, 88), right));
    assert!(near(px(&expected, 72, 92), lower));
    assert!(expected.depth[88 * 640 + 88] < 0xe0_0000);
    if packed_color.is_some() || tev_compare || tev_stages > 2 {
        // EFB (68, 68) is (24, 24) in the copy at the rig's 2x scale.
        let overlap_pixel = |copy: &render::XfbSnapshot| -> [u8; 4] {
            assert_eq!((copy.width, copy.height), (112, 96));
            let byte = (24 * copy.width as usize + 24) * 4;
            copy.rgba[byte..byte + 4].try_into().unwrap()
        };
        assert_eq!(overlap_pixel(&copies[0]), [0, 0, 255, 255]);
        assert!(near(overlap_pixel(&copies[1]), overlap));
        assert!(expected.depth[60 * 640 + 60].abs_diff(0xe0_0000) <= 1);
        assert!((0x58_0000..0x5c_0000).contains(&expected.depth[68 * 640 + 68]));
    }
    let check = |rig: &mut Rig, output: &Output| {
        let (actual, captured) = snapshot(rig, output);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        for (actual, expected) in captured.iter().zip(&copies) {
            assert_eq!(
                (actual.addr, actual.width, actual.height),
                (expected.addr, expected.width, expected.height)
            );
            assert!(actual.rgba == expected.rgba);
        }
    };
    let mut strip_fifo = rig().expect("reference renderer was available");
    load_texture(&mut strip_fifo.mem);
    let mut strip = model_fifo.0[..state_bytes].to_vec();
    let stride = if second_uv { 32 } else { 24 };
    let vertices: Vec<_> = model_fifo.0[state_bytes + 3..]
        .chunks_exact(stride)
        .collect();
    strip.extend([0x98, 0, 4]);
    for index in [0, 1, 2, 5] {
        strip.extend_from_slice(vertices[index]);
    }
    strip.extend([0x90, 0, 3]);
    for vertex in &vertices[6..] {
        strip.extend_from_slice(vertex);
    }
    for bytes in [&prefix.0, &strip, &suffix.0] {
        strip_fifo.gpu.feed(bytes, &strip_fifo.mem, &mut Vec::new());
    }
    let rendered_strip = strip_fifo.gpu.take_output();
    check(&mut strip_fifo, &rendered_strip);

    let bytes = model_archive_with_arrays(
        &pixels,
        gx::texture::C4,
        &palette,
        true,
        vertex_color.then_some(colors),
        second_uv.then_some(if dual_maps {
            [[15, 1], [9, 1]]
        } else {
            [[1, 1], [7, 1]]
        }),
        dual_maps.then_some(second_palette),
        false,
    );
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    if authored_tev {
        write_mdl0_shader_fixture(&mut packed, tev_compare);
        if tev_stages > 2 {
            write_mdl0_long_shader_fixture(&mut packed, tev_stages);
        }
    }
    if authored_pose {
        write_mdl0_node_pose_fixture(&mut packed);
    }
    const XYZ: usize = BRRES_MODEL_AT + 0x100;
    const ST: usize = BRRES_MODEL_AT + 0x280;
    const OBJECT: usize = BRRES_MODEL_AT + MDL_SHAPE_1;
    const COLOR_ARRAY: usize = BRRES_MODEL_AT + MDL_SECOND_UV + 0x40;
    if let Some((components, format, stride, data)) = packed_color {
        set_archive_words(&mut packed, COLOR_ARRAY + 0x14, &[components, format]);
        packed[COLOR_ARRAY + 0x1c] = stride as u8;
        packed[COLOR_ARRAY + 0x20..COLOR_ARRAY + 0x20 + data.len()].copy_from_slice(data);
    }
    set_archive_words(&mut packed, BRRES_MODEL_AT + 0x5c, &[10, 4]);
    set_archive_words(&mut packed, ST, &[0x60]);
    let be16 = |words: &[u16]| {
        words
            .iter()
            .flat_map(|word| word.to_be_bytes())
            .collect::<Vec<_>>()
    };
    let quantized_arrays = match arrays {
        ModelArrays::Signed => Some((
            (
                0x47,
                6,
                be16(&[-32_i16, -48, 4, 32, -48, 8, -32, 16, 12, 32, 16, 14].map(|n| n as u16)),
            ),
            (
                0x37,
                4,
                be16(&[-1_i16, 1, 7, 1, -1, 7, 7, 7].map(|n| n as u16)),
            ),
            0,
        )),
        ModelArrays::Byte => Some((
            // Signed Q4 positions and unsigned Q8 texture coordinates.
            (
                0x43,
                3,
                [-32_i8, -48, 4, 32, -48, 8, -32, 16, 12, 32, 16, 14]
                    .map(|n| n as u8)
                    .to_vec(),
            ),
            (0x81, 2, vec![32, 32, 224, 32, 32, 224, 224, 224]),
            1 << 30,
        )),
        ModelArrays::Unsigned => Some((
            // Unsigned Q13 positions and Q16 texture coordinates.
            (
                0xd5,
                6,
                be16(&[
                    0x4000, 0x6000, 0x0800, 0xc000, 0x6000, 0x1000, 0x4000, 0xe000, 0x1800, 0xc000,
                    0xe000, 0x1c00,
                ]),
            ),
            (
                0x105,
                4,
                be16(&[
                    0x2000, 0x2000, 0xe000, 0x2000, 0x2000, 0xe000, 0xe000, 0xe000,
                ]),
            ),
            0,
        )),
        _ => None,
    };
    let (mut vat, pos_stride, tex_stride) =
        if let Some(((pos, pos_stride, vertices), (tex, tex_stride, uv), extra)) = quantized_arrays
        {
            set_archive_words(&mut packed, XYZ, &[0x60]);
            for (array, field, stride, bytes) in
                [(XYZ, pos, pos_stride, vertices), (ST, tex, tex_stride, uv)]
            {
                set_archive_words(
                    &mut packed,
                    array + 0x18,
                    &[(field >> 1) & 7, ((field >> 4) << 24) | (stride << 16) | 4],
                );
                let data = &mut packed[array + 0x40..array + 0x60];
                data.fill(0);
                data[..bytes.len()].copy_from_slice(&bytes);
            }
            let vat = pos | (tex << 21) | extra;
            // Both objects share the quantized arrays and must agree with them.
            for object in [BRRES_MODEL_AT + 0x180, OBJECT] {
                set_archive_words(&mut packed, object + 0x7e, &[vat]);
            }
            (vat, pos_stride, tex_stride)
        } else {
            set_archive_words(&mut packed, XYZ, &[0x70]);
            set_archive_words(&mut packed, XYZ + 0x1c, &[0x000c_0004]);
            set_archive_words(
                &mut packed,
                XYZ + 0x64,
                &[6.0f32, 7.0, 0.875].map(f32::to_bits),
            );
            set_archive_words(&mut packed, ST + 0x1c, &[0x0008_0004]);
            set_archive_words(
                &mut packed,
                ST + 0x40,
                &[0.125f32, 0.125, 0.875, 0.125, 0.125, 0.875, 0.875, 0.875].map(f32::to_bits),
            );
            (9 | (9 << 21), 12, 8)
        };
    let vcd = if vertex_color {
        vat |= color_vat << 13;
        let vcd = 0x400 | (2 << 13);
        set_archive_words(&mut packed, OBJECT + 0x0c, &[vcd, 2, 0x11]);
        set_archive_words(&mut packed, OBJECT + 0x30, &[0x2a00]);
        packed[OBJECT + 0x4c..OBJECT + 0x4e].fill(0);
        set_archive_words(&mut packed, OBJECT + 0x72, &[vcd]);
        set_archive_words(&mut packed, OBJECT + 0x7e, &[vat]);
        set_archive_words(&mut packed, OBJECT + 0x87, &[0x11]);
        vcd
    } else {
        0x400
    };
    let vcd_hi = if second_uv { 10 } else { 2 };
    let vat_b = if second_uv { 0x37 } else { 0 }; // S16.3 ST.
    if second_uv {
        vat |= 1 << 30;
        set_archive_words(&mut packed, OBJECT + 0x10, &[vcd_hi, 0x20]);
        set_archive_words(&mut packed, OBJECT + 0x1c, &[33]);
        set_archive_words(&mut packed, OBJECT + 0x30, &[0x6200]);
        packed[OBJECT + 0x52..OBJECT + 0x54].copy_from_slice(&1u16.to_be_bytes());
        set_archive_words(&mut packed, OBJECT + 0x78, &[vcd_hi]);
        set_archive_words(&mut packed, OBJECT + 0x7e, &[vat]);
        set_archive_words(&mut packed, OBJECT + 0x87, &[0x20]);
        packed[OBJECT + 0x8b..OBJECT + 0x8d].copy_from_slice(&[0x08, 0x80]);
        set_archive_words(&mut packed, OBJECT + 0x8d, &[vat_b]);
    }
    let mut packets = vec![0x98, 0, 4];
    for index in 0..4 {
        packets.push(index);
        if vertex_color {
            packets.push(0);
        }
        packets.push(index);
        if second_uv {
            packets.push(0);
        }
    }
    let split = packets.len();
    packets.extend([0, 0x90, 0, 3]);
    let tex_indices = if vertex_color || second_uv {
        [0, 1, 2]
    } else {
        [1, 1, 3]
    };
    for (position, texcoord) in (0..3).zip(tex_indices) {
        packets.push(position);
        if vertex_color {
            packets.push(1);
        }
        packets.push(texcoord);
        if second_uv {
            packets.push(1);
        }
    }
    set_archive_words(
        &mut packed,
        OBJECT + 0x24,
        &[0x20, packets.len() as u32, 0x7c],
    );
    set_archive_words(&mut packed, OBJECT + 0x40, &[7, 3]);
    packed[OBJECT + 0xa0..OBJECT + 0xa0 + packets.len()].copy_from_slice(&packets);
    let archive = Brres::parse(&packed).unwrap();
    let plan = archive
        .model_draw_plan(b"fin-\xff", ModelDrawPass::Translucent)
        .unwrap()
        .unwrap();
    if matches!(arrays, ModelArrays::Byte | ModelArrays::Unsigned) {
        use gx::host_mdl::Error as GeometryError;
        let field_mismatch = if arrays == ModelArrays::Byte {
            1 << 30
        } else {
            1 << 4
        };
        for (at, word, expected) in [
            (
                OBJECT + 0x7e,
                vat ^ field_mismatch,
                GeometryError::Unsupported("VCD/VAT format"),
            ),
            (XYZ, 0x40 + 4 * pos_stride - 1, GeometryError::Malformed),
            (
                ST + 0x1c,
                (((vat >> 25) & 31) << 24) | ((tex_stride + 1) << 16) | 4,
                GeometryError::Unsupported("vertex array format"),
            ),
        ] {
            let mut invalid = packed.clone();
            set_archive_words(&mut invalid, at, &[word]);
            assert_eq!(
                Brres::parse(&invalid)
                    .unwrap()
                    .model_draw_plan(b"fin-\xff", ModelDrawPass::Translucent)
                    .err(),
                Some(Error::Geometry(expected))
            );
        }
    }
    if let Some((components, _, stride, _)) = packed_color {
        use gx::host_mdl::Error as GeometryError;
        for (at, word, expected) in [
            (
                COLOR_ARRAY + 0x14,
                components ^ 1,
                GeometryError::Unsupported("color array format"),
            ),
            (
                COLOR_ARRAY + 0x1c,
                ((stride + 1) << 24) | 2,
                GeometryError::Unsupported("color array format"),
            ),
            (
                OBJECT + 0x7e,
                vat ^ (1 << 13),
                GeometryError::Unsupported("VCD/VAT format"),
            ),
            (COLOR_ARRAY, 0x20 + 2 * stride - 1, GeometryError::Malformed),
            (
                COLOR_ARRAY + 0x1c,
                (stride << 24) | 1,
                GeometryError::IndexOutOfBounds {
                    attribute: "COLOR0",
                    index: 1,
                },
            ),
        ] {
            let mut invalid = packed.clone();
            set_archive_words(&mut invalid, at, &[word]);
            assert_eq!(
                Brres::parse(&invalid)
                    .unwrap()
                    .model_draw_plan(b"fin-\xff", ModelDrawPass::Translucent)
                    .err(),
                Some(Error::Geometry(expected))
            );
        }
    }
    let mut transform = brres_transform(0.0, 0.0);
    if signed_positions {
        transform.model_to_view[0][3] = 80.0;
        transform.model_to_view[1][3] = 88.0;
    }
    let manual_pose = ModelDrawPose {
        visible_bones: &[false, true],
        model_to_view: &[transform.model_to_view],
        view_to_clip: transform.view_to_clip,
    };
    let static_pose = authored_pose.then(|| {
        // The asset's visible mesh uses the child at cumulative (1, 0, 1/8).
        // The root-to-view transform cancels that offset in the FIFO witness.
        let root_to_view = brres_transform(-8.0, -0.125).model_to_view;
        let pose = archive
            .mdl0_static_pose(b"fin-\xff", root_to_view)
            .unwrap()
            .unwrap();
        let resolved = pose.draw_pose(transform.view_to_clip);
        assert_eq!(resolved.visible_bones, &[false, true]);
        assert_eq!(resolved.model_to_view[0], transform.model_to_view);
        assert_eq!(
            resolved.model_to_view[1],
            [
                [8.0, 0.0, 0.0, 64.0],
                [0.0, 8.0, 0.0, 32.0],
                [0.0, 0.0, 1.0, 0.125]
            ]
        );
        assert_mdl0_node_pose_guards(&packed, root_to_view);
        pose
    });
    let pose = static_pose
        .as_ref()
        .map_or(manual_pose, |pose| pose.draw_pose(transform.view_to_clip));
    let mut shading = reference.shadings[draw.shading as usize];
    if authored_tev {
        if tev_stages <= 2 {
            assert_mdl0_shader_guards(&packed, shading);
        }
        let fifo_shading = shading;
        let stages = usize::from(tev_stages);
        let pairs = stages.div_ceil(2);
        shading.0[sh::GENMODE] &= !(0xf | (0xf << 10));
        shading.0[sh::TREF..sh::TREF + pairs].fill(0);
        shading.0[sh::ENV..sh::ENV + 2 * stages].fill(0);
        shading.0[sh::KSEL..sh::KSEL + pairs].fill(0);
        for word in &mut shading.0[sh::KSEL + pairs..sh::KSEL + 8] {
            *word &= !0xf;
        }
        shading.0[sh::IND_CMD..sh::IND_CMD + stages].fill(0x100);
        shading.0[sh::IREF] = 0;
        let program = archive
            .mdl0_tev_program(b"fin-\xff", b"coat-\xfd")
            .unwrap()
            .unwrap();
        program.apply(&mut shading);
        assert_eq!(shading.0, fifo_shading.0);
        if stages > 2 {
            assert_mdl0_long_shader_guards(&packed, stages, &program, shading);
        }
    }
    for field in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
        shading.0[field] = 0;
        if dual_maps {
            shading.0[field + 1] = 0;
        }
    }
    const POSITIONS: u32 = 0x4000;
    const COORDS: u32 = 0x5000;
    const COLORS: u32 = 0x6000;
    const COORDS_1: u32 = 0xb000;
    let mut state = Stream(model_fifo.0[..state_bytes].to_vec());
    let one = 1.0_f32.to_bits();
    let matrix = transform.model_to_view.map(|row| row.map(f32::to_bits));
    state
        .cp(0x50, vcd)
        .cp(0x60, vcd_hi)
        .cp(0x70, vat)
        .cp(0xa0, POSITIONS)
        .cp(0xb0, pos_stride)
        .cp(0xa4, COORDS)
        .cp(0xb4, tex_stride)
        .xf(0, matrix.as_flattened())
        .xf(120, &[one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0])
        .xf(0x1018, &[30 << 6]);
    if vertex_color {
        state
            .cp(0xa2, COLORS)
            .cp(0xb2, color_stride)
            .xf(0x1008, &[0x11]);
    }
    if second_uv {
        state
            .cp(0x80, vat_b)
            .cp(0xa5, COORDS_1)
            .cp(0xb5, 4)
            .xf(0x1008, &[0x20])
            .xf(0x1018, &[(30 << 6) | (30 << 12)]);
    }
    let encode_calls = |spans: &[&[u8]]| {
        let mut calls = Vec::new();
        for (i, bytes) in spans.iter().enumerate() {
            calls.push(0x40);
            calls.extend((0x8000_a000_u32 + 0x100 * i as u32).to_be_bytes());
            calls.extend((bytes.len() as u32).to_be_bytes());
            calls.resize(calls.len().next_multiple_of(32), 0);
        }
        calls
    };
    for accept in [true, false] {
        let mut host = rig().expect("reference renderer was available");
        load_texture(&mut host.mem);
        let pos_bytes = pos_stride as usize * 4;
        let tex_bytes = tex_stride as usize * 4;
        host.mem
            .ram_mut(0x8000_0000 + POSITIONS, pos_bytes)
            .unwrap()
            .copy_from_slice(&packed[XYZ + 0x40..XYZ + 0x40 + pos_bytes]);
        host.mem
            .ram_mut(0x8000_0000 + COORDS, tex_bytes)
            .unwrap()
            .copy_from_slice(&packed[ST + 0x40..ST + 0x40 + tex_bytes]);
        if vertex_color {
            let bytes = (2 * color_stride) as usize;
            host.mem
                .ram_mut(0x8000_0000 + COLORS, bytes)
                .unwrap()
                .copy_from_slice(&packed[COLOR_ARRAY + 0x20..COLOR_ARRAY + 0x20 + bytes]);
        }
        if second_uv {
            let start = BRRES_MODEL_AT + MDL_SECOND_UV + 0x40;
            host.mem
                .ram_mut(0x8000_0000 + COORDS_1, 8)
                .unwrap()
                .copy_from_slice(&packed[start..start + 8]);
        }
        let mut port = GpuPort::default();
        port.start_thread(host.mem.view(), || {});
        if dual_maps && accept {
            let second = BRRES_TWO_MAP_MATERIAL_AT + 0x418 + 0x34;
            let mut bad = packed.clone();
            set_archive_words(&mut bad, second + 0x10, &[0]);
            assert!(matches!(
                port.upload_mdl0_sampler(&Brres::parse(&bad).unwrap(), b"fin-\xff", b"coat-\xfd"),
                Err(HostPortError::Resource(Error::UnsupportedMaterial(_)))
            ));
            let missing_palette = BRRES_MATERIAL_DIR
                + u32::from_be_bytes(packed[BRRES_MATERIAL_DIR + 48..][..4].try_into().unwrap())
                    as usize;
            set_archive_words(&mut bad, second + 0x10, &[1]);
            set_archive_words(&mut bad, second + 4, &[(missing_palette - second) as u32]);
            assert!(matches!(
                port.upload_mdl0_sampler(&Brres::parse(&bad).unwrap(), b"fin-\xff", b"coat-\xfd"),
                Err(HostPortError::Resource(Error::MissingPalette))
            ));
            let empty = port.take_output();
            assert!(empty.new_textures.is_empty() && empty.evicted.is_empty());
        }
        let sampler = port
            .upload_mdl0_sampler(&archive, b"fin-\xff", b"coat-\xfd")
            .unwrap()
            .unwrap();
        let materials = [
            None,
            Some(ModelDrawMaterial {
                sampler: &sampler,
                shading,
                raster: draw.raster,
            }),
        ];
        let mut events = Vec::new();
        port.feed(&prefix.0, &host.mem, &mut events);
        port.feed(&state.0, &host.mem, &mut events);
        let strip = &packets[..split];
        let mut list = packets[split + 1..].to_vec();
        if !accept {
            list.extend([0x61, 0x47, 0, 0xfa, 0xce]);
        }
        host.mem
            .ram_mut(0x8000_a000, strip.len())
            .unwrap()
            .copy_from_slice(strip);
        host.mem
            .ram_mut(0x8000_a100, list.len())
            .unwrap()
            .copy_from_slice(&list);
        let try_replace = |port: &mut GpuPort, spans: &[&[u8]]| {
            let calls = encode_calls(spans);
            let sequence = DisplayListSequence::parse(&calls, spans.len()).unwrap();
            port.replace_model_fifo_with_setup(
                &host.mem,
                &sequence,
                spans,
                &plan,
                &pose,
                &materials,
                draw.scissor,
            )
        };
        if accept {
            assert_eq!(try_replace(&mut port, &[&list, strip]), Ok(false));
            let stale_vat = match arrays {
                ModelArrays::Float | ModelArrays::StaticNodePose => None,
                ModelArrays::Signed | ModelArrays::Unsigned => Some((0x70, vat ^ (1 << 4), vat)),
                ModelArrays::Byte => Some((0x70, vat ^ (1 << 30), vat)),
                ModelArrays::Rgba | ModelArrays::Rgb8 | ModelArrays::Rgbx8 | ModelArrays::Rgba4 => {
                    // Select another GX color format with the same byte width.
                    let stale_color = match arrays {
                        ModelArrays::Rgb8 => 9,   // RGBA6
                        ModelArrays::Rgbx8 => 11, // RGBA8
                        ModelArrays::Rgba4 => 0,  // RGB565
                        _ => 4,                   // RGBX8
                    };
                    Some((0x70, (vat & !(0xf << 13)) | (stale_color << 13), vat))
                }
                ModelArrays::SecondUv
                | ModelArrays::SecondUvMaps
                | ModelArrays::AuthoredTev
                | ModelArrays::AuthoredTevCompare
                | ModelArrays::AuthoredTevStages(_) => Some((0x80, vat_b ^ (1 << 4), vat_b)),
            };
            if let Some((reg, stale, original)) = stale_vat {
                let mut format = Stream(Vec::new());
                format.cp(reg, stale);
                port.feed(&format.0, &host.mem, &mut events);
                assert_eq!(try_replace(&mut port, &[strip, &list]), Ok(false));
                format.0.clear();
                format.cp(reg, original);
                port.feed(&format.0, &host.mem, &mut events);
            }
        }
        let live = [
            host.mem.ram(0x8000_a000, strip.len()).unwrap(),
            host.mem.ram(0x8000_a100, list.len()).unwrap(),
        ];
        let calls = encode_calls(&live);
        let sequence = DisplayListSequence::parse(&calls, live.len()).unwrap();
        assert_eq!(
            port.replace_model_fifo_with_setup(
                &host.mem,
                &sequence,
                &live,
                &plan,
                &pose,
                &materials,
                draw.scissor,
            ),
            Ok(accept)
        );
        if !accept {
            port.feed(&calls, &host.mem, &mut events);
            assert_eq!(events, [Event::TokenInt(0xface)]);
        }
        port.feed(&suffix.0, &host.mem, &mut events);
        port.release_mdl0_sampler(sampler);
        let output = port.take_output();
        if dual_maps && accept {
            let ids: Vec<_> = output
                .new_textures
                .iter()
                .map(|texture| texture.id)
                .collect();
            assert_eq!(ids, [1, 2]);
            assert!(port.take_output().evicted.is_empty());
        }
        check(&mut host, &output);
        port.recycle(output);
        if accept {
            let evicted = port.take_output().evicted;
            if dual_maps {
                assert_eq!(evicted, [1, 2]);
            } else {
                assert_eq!(evicted.len(), 1);
            }
        }
    }
}

#[test]
fn authored_mdl0_pixel_state_matches_masked_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, ModelDrawMaterial, ModelDrawPose};
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const XFB: u32 = 0x9000;
    const MASK: u32 = 0xff_ff00;
    const OLD_ALPHA: u32 = 0x3f_0080;
    let Some(mut fifo) = rig() else { return };
    let pixels = [0, 0, 0x11, 0x11].repeat(8);
    let palette = [0x6f, 0, 0x2f, 0]; // red with 3-bit alpha 6 or 2
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 32)
        .unwrap()
        .copy_from_slice(&pixels);
    fifo.mem
        .ram_mut(0x8000_0000 + TEX1, 4)
        .unwrap()
        .copy_from_slice(&palette);

    let bytes = model_archive(&pixels, gx::texture::C4, &palette, true);
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    let pix_at = BRRES_MATERIAL_AT + 0x460;
    // Independent on-disk ResPixDL with a BP mask covering only blend fields.
    packed[pix_at..pix_at + 25].copy_from_slice(&[
        0x61, 0xf3, 0x3c, 0, 0x10, // alpha > 16 and always
        0x61, 0x40, 0, 0, 0x13, // less, depth test and update
        0x61, 0xfe, 0, 0xff, 0xe3, // preserve dither and RGB/alpha write bits
        0x61, 0x41, 0, 4, 0xa1, // source alpha / inverse source alpha
        0x61, 0x42, 0, 1, 0x40, // force destination alpha to 64
    ]);
    let uvs = [[0.125_f32, 0.125], [0.875, 0.125], [0.125, 0.875]];
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x2c0,
        uvs.map(|uv| uv.map(f32::to_bits)).as_flattened(),
    );
    let archive = Brres::parse(&packed).unwrap();
    let pix = archive
        .mdl0_pixel_state(b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    for (at, corrupt) in [
        (BRRES_MATERIAL_AT + 0x13, 1),
        (BRRES_MATERIAL_AT + 0x3f, 0x18),
        (pix_at + 11, 0x52),
        (pix_at + 14, 0xff),
        (pix_at + 19, 0xa3),
        (pix_at + 25, 0x40),
    ] {
        let mut bad = packed.clone();
        bad[at] = corrupt;
        assert!(Brres::parse(&bad)
            .unwrap()
            .mdl0_pixel_state(b"fin-\xff", b"coat-\xfd")
            .is_err());
    }
    let plan = archive.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let view = brres_transform(0.0, 0.0);
    let pose = ModelDrawPose {
        visible_bones: &[false, true],
        model_to_view: &[view.model_to_view],
        view_to_clip: view.view_to_clip,
    };
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 224])
        .quad(64.0, 80.0, 80.0, 104.0, 0.125, [0, 255, 0, 128]);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 55 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let capture = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };

    for writes in [0x18, 0x14] {
        let mut model = Stream(Vec::new());
        texture(&mut model, 0, TEX0, gx::texture::C4);
        model
            .cp(0x60, 1)
            .cp(0x70, 9 | (5 << 14) | (9 << 21))
            .xf(0x103f, &[1])
            .xf(0x1040, &[5 << 7])
            .bp(0x80, 0x102)
            .bp(0x64, TEX1 >> 5)
            .bp(0x65, 0x500)
            .bp(0x98, 0x900)
            .bp(0x00, 0x11)
            .bp(0x28, 0x40)
            .bp(0xc0, 0x8_fff8)
            .bp(0xc1, 0x8_ffc0)
            .bp(0xf3, OLD_ALPHA)
            .bp(0x41, writes)
            .bp(0xfe, MASK)
            .bp(0xf3, (4 << 16) | (7 << 19) | 16)
            .bp(0x40, 1 | (1 << 1) | (1 << 4))
            .bp(0xfe, 0xffe3)
            .bp(0x41, 1 | (4 << 8) | (5 << 5))
            .bp(0x42, 0x140);
        model.0.extend([0x90, 0, 3]);
        for (pos, uv) in [
            [64.0_f32, 64.0, 0.25],
            [96.0, 64.0, 0.50],
            [64.0, 96.0, 0.75],
        ]
        .into_iter()
        .zip(uvs)
        {
            model
                .0
                .extend(pos.map(f32::to_be_bytes).into_iter().flatten());
            model.0.extend([255; 4]);
            model
                .0
                .extend(uv.map(f32::to_be_bytes).into_iter().flatten());
        }
        for stream in [&prefix, &model, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let [.., Cmd::Draw(draw), Cmd::CopyXfb { addr: XFB, .. }] = reference.cmds.as_slice()
        else {
            panic!("expected model immediately before the XFB copy");
        };
        let (expected, expected_xfb) = capture(&mut fifo, &reference);
        // The RGB blend factors use TEV alpha 219. Destination alpha is
        // replaced by the authored constant (64).
        let accepted = if writes == 0x18 {
            [219, 0, 36, 64]
        } else {
            [0, 0, 255, 64]
        };
        let visible = px(&expected, 68, 68);
        assert!(
            near(visible, accepted),
            "accepted pixel {visible:?}, expected {accepted:?}"
        );
        assert_eq!(visible[3], accepted[3]);
        assert_eq!(px(&expected, 84, 66), [0, 0, 255, 224]);
        assert_eq!(px(&expected, 68, 84), [0, 255, 0, 128]);
        assert!(expected.depth[68 * 640 + 68] < expected.depth[66 * 640 + 84]);
        assert!(expected.depth[84 * 640 + 68].abs_diff(0x20_0000) <= 1);

        let mut shading = reference.shadings[draw.shading as usize];
        for field in [
            sh::TEX,
            sh::SAMPLER,
            sh::TEX_SIZE,
            sh::SU_SIZE,
            sh::CONST_ALPHA,
        ] {
            shading.0[field] = 0;
        }
        shading.0[sh::ALPHA_TEST] = OLD_ALPHA;
        shading.0[sh::BLEND] = writes;
        let mut raster = gx::Raster {
            blend: writes,
            zmode: 0,
            ..draw.raster
        };
        pix.apply(MASK, &mut shading, &mut raster);
        assert_eq!(raster, draw.raster);
        assert_eq!(shading.0[sh::ALPHA_TEST], 0x3c_0080);
        assert_eq!(shading.0[sh::CONST_ALPHA], 0x140);
        let mut host = rig().expect("reference renderer was available");
        let mut port = GpuPort::default();
        port.start_thread(host.mem.view(), || {});
        let sampler = port
            .upload_mdl0_sampler(&archive, b"fin-\xff", b"coat-\xfd")
            .unwrap()
            .unwrap();
        let materials = [
            None,
            Some(ModelDrawMaterial {
                sampler: &sampler,
                shading,
                raster,
            }),
        ];
        port.feed(&prefix.0, &host.mem, &mut Vec::new());
        port.submit_model_draws(&plan, &pose, &materials, draw.scissor)
            .unwrap();
        port.feed(&copy.0, &host.mem, &mut Vec::new());
        port.release_mdl0_sampler(sampler);
        let output = port.take_output();
        let (actual, actual_xfb) = capture(&mut host, &output);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!(
            (actual_xfb.addr, actual_xfb.width, actual_xfb.height),
            (expected_xfb.addr, expected_xfb.width, expected_xfb.height)
        );
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        port.recycle(output);
    }
}

#[test]
fn authored_mdl0_tev_colors_match_signed_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, ModelDrawMaterial, ModelDrawPose};
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const XFB: u32 = 0x9000;
    const FULL_MASK: u32 = 0xff_ffff;
    let Some(mut fifo) = rig() else { return };
    let bytes = model_archive(&[34; 64], gx::texture::I8, &[0; 4], true);
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    let tev_at = BRRES_MATERIAL_AT + 0x480;
    let mut authored = Stream(Vec::new());
    for (slot, [r, g, b, a]) in [[18_i16, -3, 10, 24], [-32, 35, -11, 37], [44, -12, 33, 108]]
        .into_iter()
        .enumerate()
    {
        let reg = 0xe2 + 2 * slot as u8;
        let pair = |lo, hi| (u32::from(lo as u16) & 0x7ff) | ((u32::from(hi as u16) & 0x7ff) << 12);
        authored.bp(reg, pair(r, a));
        for _ in 0..3 {
            authored.bp(reg + 1, pair(b, g));
        }
    }
    authored.0.resize(0x40, 0);
    for (slot, [r, g, b, a]) in [[31_u32, 48, 29, 75], [117, 201, 44, 2], [100, 80, 40, 13]]
        .into_iter()
        .enumerate()
    {
        let reg = 0xe0 + 2 * slot as u8;
        authored
            .bp(reg, (1 << 23) | (a << 12) | r)
            .bp(reg + 1, (1 << 23) | (g << 12) | b);
    }
    // K3 is absent and uses the caller's previous value.
    packed[tev_at..tev_at + authored.0.len()].copy_from_slice(&authored.0);
    let archive = Brres::parse(&packed).unwrap();
    let colors = archive
        .mdl0_tev_colors(b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    for (at, corrupt) in [
        (BRRES_MATERIAL_AT + 0x13, 2),
        (tev_at + 2, 0x81),        // wrong signed/type bank
        (tev_at + 14, 0x0b),       // disagreeing repeated high word
        (tev_at + 0x40 + 1, 0xf3), // unrelated BP register
        (tev_at + 0x40 + 3, 0x58), // reserved konst component bits
        (tev_at + 0x7f, 0x61),     // non-NOP padding
    ] {
        let mut bad = packed.clone();
        bad[at] = corrupt;
        assert!(
            Brres::parse(&bad)
                .unwrap()
                .mdl0_tev_colors(b"fin-\xff", b"coat-\xfd")
                .is_err(),
            "mutation at {at:x}"
        );
    }

    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [12, 27, 68, 224]);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 55 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let mut fifo_model = Stream(Vec::new());
    // Set the caller's PREV and K3, then replay the authored color groups as
    // independently packed register words. The first TEV stage adds K2 to C1
    // and selects K3.a. The second adds C0 RGB and alpha.
    fifo_model
        .bp(0xe0, 0x55_0013)
        .bp(0xe1, 0x6a_0008)
        .bp(0xe6, 0x86_0009)
        .bp(0xe7, 0x80_e00f)
        .bp(0xe2, 0x1_8012)
        .bp(0xe3, 0x7f_d00a)
        .bp(0xe3, 0x7f_d00a)
        .bp(0xe3, 0x7f_d00a)
        .bp(0xe4, 0x2_57e0)
        .bp(0xe5, 0x2_37f5)
        .bp(0xe5, 0x2_37f5)
        .bp(0xe5, 0x2_37f5)
        .bp(0xe6, 0x6_c02c)
        .bp(0xe7, 0x7f_4021)
        .bp(0xe7, 0x7f_4021)
        .bp(0xe7, 0x7f_4021)
        .bp(0xe0, 0x84_b01f)
        .bp(0xe1, 0x83_001d)
        .bp(0xe2, 0x80_2075)
        .bp(0xe3, 0x8c_902c)
        .bp(0xe4, 0x80_d064)
        .bp(0xe5, 0x85_0028)
        .bp(0x00, 0x410)
        .bp(0x28, 0)
        .bp(0xf6, 4 | (14 << 4) | (31 << 9))
        .bp(0xc0, 0x8_eff4)
        .bp(0xc1, 0x8_ffe0)
        .bp(0xc2, 0x8_0ff2)
        .bp(0xc3, 0x8_1f90);
    fifo_model.0.extend([0x90, 0, 3]);
    for pos in [
        [64.0_f32, 64.0, 0.25],
        [96.0, 64.0, 0.50],
        [64.0, 96.0, 0.75],
    ] {
        fifo_model
            .0
            .extend(pos.map(f32::to_be_bytes).into_iter().flatten());
        fifo_model.0.extend([255; 4]);
    }
    for stream in [&prefix, &fifo_model, &copy] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let expected = fifo.gpu.take_output();
    let [Cmd::Draw(_), Cmd::Draw(draw), Cmd::CopyXfb { addr: XFB, .. }] = expected.cmds.as_slice()
    else {
        panic!("expected the independent FIFO model before XFB copy");
    };
    let capture = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let (expected_efb, expected_xfb) = capture(&mut fifo, &expected);
    assert_eq!(px(&expected_efb, 68, 68), [86, 112, 39, 120]);
    assert_eq!(px(&expected_efb, 92, 92), [12, 27, 68, 224]);
    assert!(expected_efb.depth[68 * 640 + 68] < expected_efb.depth[92 * 640 + 92]);

    let fifo_shading = expected.shadings[draw.shading as usize];
    let mut shading = fifo_shading;
    shading.0[sh::TEV_COLOR + 2..sh::TEV_KONST + 6].fill(0x00_1234);
    let untouched = shading;
    assert!(colors.apply(FULL_MASK ^ 1, &mut shading).is_err());
    assert_eq!(shading.0, untouched.0);
    colors.apply(FULL_MASK, &mut shading).unwrap();
    assert_eq!(shading.0, fifo_shading.0);
    let mut alternate = packed.clone();
    alternate[tev_at + 40..tev_at + 60].fill(0); // Omit C2.
    alternate[tev_at + 94..tev_at + 104]
        .copy_from_slice(&[0x61, 0xe6, 0x81, 0x90, 0x42, 0x61, 0xe7, 0x8b, 0x00, 0x12]);
    let alternate = Brres::parse(&alternate)
        .unwrap()
        .mdl0_tev_colors(b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    let mut alternate_shading = untouched;
    alternate.apply(FULL_MASK, &mut alternate_shading).unwrap();
    assert_eq!(
        &alternate_shading.0[sh::TEV_COLOR + 6..sh::TEV_KONST],
        &[0x00_1234; 2]
    );
    assert_eq!(
        &alternate_shading.0[sh::TEV_KONST + 6..sh::TEV_KONST + 8],
        &[0x81_9042, 0x8b_0012]
    );

    let plan = archive.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let view = brres_transform(0.0, 0.0);
    let pose = ModelDrawPose {
        visible_bones: &[false, true],
        model_to_view: &[view.model_to_view],
        view_to_clip: view.view_to_clip,
    };
    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    let sampler = port
        .upload_mdl0_sampler(&archive, b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    let materials = [
        None,
        Some(ModelDrawMaterial {
            sampler: &sampler,
            shading,
            raster: draw.raster,
        }),
    ];
    port.feed(&prefix.0, &host.mem, &mut Vec::new());
    port.submit_model_draws(&plan, &pose, &materials, draw.scissor)
        .unwrap();
    port.feed(&copy.0, &host.mem, &mut Vec::new());
    port.release_mdl0_sampler(sampler);
    let output = port.take_output();
    let (actual_efb, actual_xfb) = capture(&mut host, &output);
    assert!(actual_efb.color == expected_efb.color && actual_efb.depth == expected_efb.depth);
    assert_eq!(
        (actual_xfb.addr, actual_xfb.width, actual_xfb.height),
        (expected_xfb.addr, expected_xfb.width, expected_xfb.height)
    );
    assert!(actual_xfb.rgba == expected_xfb.rgba);
    port.recycle(output);
}

#[test]
fn authored_clr0_masked_tev_animation_matches_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, Error, ModelDrawMaterial, ModelDrawPose};
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd};
    use render::XfbSelection;

    const XFB: u32 = 0x9000;
    const FULL_MASK: u32 = 0xff_ffff;
    let Some(mut fifo) = rig() else { return };
    let bytes = model_archive(&[34; 64], gx::texture::I8, &[0; 4], true);
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    let mut authored = Stream(Vec::new());
    authored.bp(0xe2, 0x1_8012); // C0 is [18, -3, 10, 24].
    for _ in 0..3 {
        authored.bp(0xe3, 0x7f_d00a);
    }
    authored.0.resize(40, 0);
    authored.bp(0xe6, 0x4001); // Unanimated C2 is [1, -2, 3, 4].
    for _ in 0..3 {
        authored.bp(0xe7, 0x7f_e003);
    }
    authored.0.resize(64, 0);
    authored.bp(0xe0, 0x89_0020).bp(0xe1, 0x85_0030); // K0, K2 is absent.
    let colors_at = BRRES_MATERIAL_AT + 0x480;
    packed[colors_at..colors_at + authored.0.len()].copy_from_slice(&authored.0);
    let model = Brres::parse(&packed).unwrap();
    let animation_bytes = clr0_tev_fixture();
    let animation = Brres::parse(&animation_bytes).unwrap();
    let sample = |animation: &Brres<'_>, frame| {
        model.mdl0_clr0_tev_colors(b"fin-\xff", b"coat-\xfd", animation, b"pulse-\xfa", frame)
    };
    assert!(model
        .mdl0_clr0_tev_colors(b"fin-\xff", b"coat-\xfd", &animation, b"pulse", 0.0)
        .unwrap()
        .is_none());
    assert_eq!(
        sample(&animation, f32::NAN),
        Err(Error::UnsupportedColorAnimation("CLR0 frame"))
    );
    let mut unmatched = animation_bytes.clone();
    let name = 0xd0 + u32::from_be_bytes(unmatched[0xd0..0xd4].try_into().unwrap()) as usize;
    unmatched[name..name + 6].copy_from_slice(b"echo-\xfa");
    assert_eq!(
        sample(&Brres::parse(&unmatched).unwrap(), 0.5).unwrap(),
        model.mdl0_tev_colors(b"fin-\xff", b"coat-\xfd").unwrap()
    );
    let flags = u32::from_be_bytes(animation_bytes[0xd4..0xd8].try_into().unwrap());
    for (at, value, expected) in [
        (0x88, 3, Error::UnsupportedColorAnimationVersion(3)),
        (0xa0, 0x0002_0002, Error::Malformed),
        (
            0xd4,
            flags | 1,
            Error::UnsupportedColorAnimation("CLR0 target register"),
        ),
        (
            0xd4,
            flags ^ (1 << 8),
            Error::UnsupportedColorAnimation("CLR0 track flags"),
        ),
        (0xe4, 4, Error::OverlappingMembers),
        (0xe4, 16, Error::Malformed),
    ] {
        let mut invalid = animation_bytes.clone();
        set_archive_words(&mut invalid, at, &[value]);
        assert_eq!(sample(&Brres::parse(&invalid).unwrap(), 0.5), Err(expected));
    }
    let mut malformed = animation_bytes.clone();
    set_archive_words(&mut malformed, 0xe4, &[16]);
    let malformed = Brres::parse(&malformed).unwrap();
    let plan = model.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let view = brres_transform(0.0, 0.0);
    let pose = ModelDrawPose {
        visible_bones: &[false, true],
        model_to_view: &[view.model_to_view; 2],
        view_to_clip: view.view_to_clip,
    };
    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    let sampler = port
        .upload_mdl0_sampler(&model, b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    let background = [12, 27, 68, 224];
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, background);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 55 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let capture = |rig: &mut Rig, out: &gx::Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // Independent expected byte results. At frame 0.5, signed Q15 shifts
    // -37 by a half to -19, yielding 126 exactly, so alpha > 126 fails.
    for (frame, [r, b, a], fallback) in [
        (-1.0, [0x23u32, 0x39, 145], false),
        (1.0 / 3.0, [0x23, 0x36, 132], false), // Q15 keeps rising red below the next byte.
        (0.5, [0x24, 0x35, 126], false),
        (1.0, [0x26, 0x32, 108], false),
        (1.5, [0x28, 0x33, 154], false),
        (2.0, [0x2b, 0x35, 201], false),
        (4.0, [0x2b, 0x35, 201], false),
        (1.5, [0x28, 0x33, 154], true),
    ] {
        let mut fifo_mesh = Stream(Vec::new());
        fifo_mesh
            .bp(0xe2, 0x6_d050) // Animated C0 narrows preserved -3 to byte 253.
            .bp(0xe3, 0xf_d00a)
            .bp(0xe3, 0xf_d00a)
            .bp(0xe3, 0xf_d00a)
            .bp(0xe6, 0x4001)
            .bp(0xe7, 0x7f_e003)
            .bp(0xe7, 0x7f_e003)
            .bp(0xe7, 0x7f_e003)
            .bp(0xe0, 0x80_0000 | (a << 12) | r)
            .bp(0xe1, 0x85_0000 | b)
            .bp(0xe4, 0x8f_f009) // K2 retains alpha 255 from absent-reg black.
            .bp(0xe5, 0x80_000f)
            .bp(0x00, 0x410)
            .bp(0x28, 0)
            .bp(0xf3, (4 << 16) | (7 << 19) | 126)
            .bp(0xf6, 4 | (28 << 9) | (14 << 14))
            .bp(0xc0, 0x8_fff2) // C0 RGB and K0.a.
            .bp(0xc1, 0x8_ffe0)
            .bp(0xc2, 0x8_fec0) // Add K2 RGB, keep previous alpha.
            .bp(0xc3, 0x8_ff80);
        fifo_mesh.0.extend([0x90, 0, 3]);
        for pos in [
            [64.0_f32, 64.0, 0.25],
            [96.0, 64.0, 0.50],
            [64.0, 96.0, 0.75],
        ] {
            fifo_mesh.0.extend(pos.map(f32::to_be_bytes).as_flattened());
            fifo_mesh.0.extend([255; 4]);
        }
        for stream in [&prefix, &fifo_mesh, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let [Cmd::Draw(_), Cmd::Draw(draw), Cmd::CopyXfb { .. }] = reference.cmds.as_slice() else {
            panic!("expected the FIFO model before XFB");
        };
        let (expected, expected_xfb) = capture(&mut fifo, &reference);
        let visible = a > 126;
        let pixel = if visible {
            [89, 253, 25, a as u8]
        } else {
            background
        };
        assert_eq!(px(&expected, 68, 68), pixel, "FIFO CLR0 frame {frame}");
        assert_eq!(expected.depth[68 * 640 + 68] < 0xe0_0000, visible);

        port.feed(&prefix.0, &host.mem, &mut Vec::new());
        let sample_result = sample(if fallback { &malformed } else { &animation }, frame);
        if fallback {
            assert_eq!(sample_result, Err(Error::Malformed));
            port.feed(&fifo_mesh.0, &host.mem, &mut Vec::new());
        } else {
            let colors = sample_result.unwrap().unwrap();
            let fifo_shading = reference.shadings[draw.shading as usize];
            let mut shading = fifo_shading;
            for field in [
                sh::TEV_COLOR + 2,
                sh::TEV_COLOR + 6,
                sh::TEV_KONST,
                sh::TEV_KONST + 4,
            ] {
                shading.0[field..field + 2].fill(0x8a_1040);
            }
            let untouched = shading;
            assert!(colors.apply(FULL_MASK ^ 1, &mut shading).is_err());
            assert_eq!(shading.0, untouched.0);
            colors.apply(FULL_MASK, &mut shading).unwrap();
            assert_eq!(shading.0, fifo_shading.0);
            let materials = [
                None,
                Some(ModelDrawMaterial {
                    sampler: &sampler,
                    shading,
                    raster: draw.raster,
                }),
            ];
            port.submit_model_draws(&plan, &pose, &materials, draw.scissor)
                .unwrap();
        }
        port.feed(&copy.0, &host.mem, &mut Vec::new());
        let output = port.take_output();
        let (actual, actual_xfb) = capture(&mut host, &output);
        assert_eq!(px(&actual, 68, 68), pixel, "native CLR0 frame {frame}");
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!(
            (actual_xfb.width, actual_xfb.height),
            (expected_xfb.width, expected_xfb.height)
        );
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        port.recycle(output);
    }
    port.release_mdl0_sampler(sampler);
}

fn clr0_tev_fixture() -> Vec<u8> {
    const CLIP: usize = 0x80;
    const DIR: usize = 0xa8;
    const TRACK: usize = 0xd0;
    const SAMPLES: usize = 0xf0;
    const END: usize = 0xfc;
    let mut bytes = vec![0; END];
    let mut name = |raw: &[u8]| {
        let at = bytes.len() + 4;
        bytes.extend((raw.len() as u32).to_be_bytes());
        bytes.extend(raw);
        bytes.push(0);
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        at
    };
    let folder = name(b"AnmClr(NW4R)");
    let clip = name(b"pulse-\xfa");
    let material = name(b"coat-\xfd");
    let size = bytes.len() as u32;
    set_archive_words(
        &mut bytes,
        0,
        &[0x6272_6573, 0xfeff_0000, size, 0x0010_0002],
    );
    set_archive_words(&mut bytes, 0x10, &[0x726f_6f74, 0x58]);
    for (dir, name, target) in [
        (0x18, folder, 0x40),
        (0x40, clip, CLIP),
        (DIR, material, TRACK),
    ] {
        set_archive_words(&mut bytes, dir, &[40, 1, 0xffff_0000, 0x0001_0000]);
        set_archive_words(
            &mut bytes,
            dir + 32,
            &[(name - dir) as u32, (target - dir) as u32],
        );
    }
    set_archive_words(
        &mut bytes,
        CLIP,
        &[
            0x434c_5230,
            (END - CLIP) as u32,
            4,
            0xffff_ff80,
            (DIR - CLIP) as u32,
            0,
            (clip - CLIP) as u32,
            0,
            0x0002_0001,
            0,
        ],
    );
    set_archive_words(
        &mut bytes,
        TRACK,
        &[
            (material - TRACK) as u32,
            (3 << 8) | (1 << 14) | (3 << 18),
            0x00ff_ff00,
            0x5000_006d, // C0 constant, preserve byte G and B.
            0xf0ff_f000,
            (SAMPLES - (TRACK + 20)) as u32, // K0 samples, relative to the offset word.
            0x0000_00ff,
            0x0900_0f00, // K2 constant, preserve absent-register alpha.
        ],
    );
    set_archive_words(
        &mut bytes,
        SAMPLES,
        &[0x0300_0991, 0x0600_026c, 0x0b00_05c9],
    );
    bytes
}

#[test]
fn authored_srt0_maya_texture_animation_matches_fifo_and_xfb() {
    assert_srt0_texture_animation(0, false);
}

#[test]
fn authored_srt0_maya_keyed_rotation_matches_fifo_and_xfb() {
    assert_srt0_texture_animation(0, true);
}

#[test]
fn authored_srt0_xsi_keyed_rotation_matches_fifo_and_xfb() {
    assert_srt0_texture_animation(1, true);
}

#[test]
fn authored_srt0_3ds_max_keyed_rotation_matches_fifo_and_xfb() {
    assert_srt0_texture_animation(2, true);
}

fn assert_srt0_texture_animation(mode: u32, rotate: bool) {
    use gx::brres::{Archive as Brres, Error};
    use gx::host_mdl::RigidXfDrawError;
    use gx::xf::{Screen, Xf};
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const XFB: u32 = 0x9000;
    const TEXGEN: u32 = 0x5280; // Regular ST from TEX0, with NW4R's inactive emboss source.
    let Some(mut fifo) = rig() else { return };
    let mut host = rig().unwrap();
    let pixels: Vec<_> = (0..64)
        .map(|i| 16 + (i % 8) * 16 + if i >= 32 { 96 } else { 0 })
        .collect();
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, pixels.len())
        .unwrap()
        .copy_from_slice(&pixels);
    host.mem
        .ram_mut(0x8000_0000 + TEX0, pixels.len())
        .unwrap()
        .copy_from_slice(&pixels);
    let uv = if mode == 0 {
        [[0.1875f32, 0.25], [0.3125, 0.75]]
    } else {
        // Keep the additional modes off nearest-sampling cell boundaries.
        [[0.1875f32, 0.21875], [0.3125, 0.765625]]
    };
    let mut packed = srt0_model_fixture(uv);
    let texture_at = 0x88 + u32::from_be_bytes(packed[0xac..0xb0].try_into().unwrap()) as usize;
    assert_eq!(&packed[texture_at..texture_at + 4], b"TEX0");
    packed[texture_at + 0x40..texture_at + 0x40 + pixels.len()].copy_from_slice(&pixels);
    let archive = Brres::parse(&packed).unwrap();
    let mesh = archive.rigid_normal_mesh(b"fin-\xff", 0).unwrap().unwrap();
    let srt0 = srt0_animation_fixture(mode, rotate);
    let animations = Brres::parse(&srt0).unwrap();
    let sample = |archive: &Brres<'_>, animations: &Brres<'_>, frame| {
        archive.mdl0_srt0_tex0(b"fin-\xff", b"coat-\xfd", animations, b"scroll-\xfa", frame)
    };
    let mut malformed = srt0.clone();
    set_archive_words(
        &mut malformed,
        if rotate { 0x118 } else { 0x114 },
        &[f32::NAN.to_bits()],
    );
    let malformed = Brres::parse(&malformed).unwrap();
    let mut prefix = setup();
    prefix
        .xf(0x103f, &[0])
        .xf(0x1012, &[0])
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 255]);
    let mut draw_fifo = Stream(Vec::new());
    let mut xf = Xf::default();
    let one = 1.0f32.to_bits();
    for (at, words) in [
        (0u16, &[one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0][..]),
        (0xf0, &[one, 0, 0, 0, 0, one, 0, 0]),
        (0x500, &[one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0]),
        (0x1009, &[1, 0, 0, u32::MAX, 0, 0, 0, 0, 0]),
        (0x1012, &[1]),
        (0x1018, &[60 << 6]),
        (
            0x101a,
            &[320.0f32, 264.0, 16_777_216.0, 662.0, 606.0, 0.0].map(f32::to_bits),
        ),
        (
            0x1020,
            &[
                (1.0f32 / 320.0).to_bits(),
                (-1.0f32).to_bits(),
                (1.0f32 / 264.0).to_bits(),
                (-1.0f32).to_bits(),
                one,
                0,
                1,
            ],
        ),
        (0x103f, &[1, TEXGEN]),
        (0x1050, &[0]),
    ] {
        draw_fifo.xf(at, words);
        for (i, word) in words.iter().enumerate() {
            xf.write(u32::from(at) + i as u32, *word);
        }
    }
    let transform = brres_transform(0.0, 0.0);
    for (i, value) in transform.model_to_view.as_flattened().iter().enumerate() {
        xf.write(i as u32, value.to_bits());
    }
    draw_fifo
        .cp(0x50, (1 << 9) | (1 << 11))
        .cp(0x60, 1)
        .cp(0x70, 9 | (4 << 10) | (9 << 21))
        .xf(0x1008, &[0x14])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_fff8);
    texture(&mut draw_fifo, 0, TEX0, gx::texture::I8);
    let mut triangles = Stream(vec![0x90, 0, 6]);
    for (i, p) in [
        [64.0f32, 64.0, 0.25],
        [96.0, 64.0, 0.5],
        [64.0, 96.0, 0.75],
        [64.0, 96.0, 0.75],
        [96.0, 64.0, 0.5],
        [96.0, 96.0, 0.875],
    ]
    .into_iter()
    .enumerate()
    {
        for value in p
            .into_iter()
            .chain([0.0, 0.0, 1.0])
            .chain(uv[usize::from(i >= 3)])
        {
            triangles.0.extend(value.to_be_bytes());
        }
    }
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 55 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let snapshot = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let mut upload = None;
    let frames = if mode != 0 {
        // Literal SDK-builder results at -90°, +45° and +90° with
        // Su=1, Sv=0.5, Tu=Tv=-0.125. As in Maya the midpoint is
        // nonlinear. Neither native sampling nor a matrix helper forms
        // these FIFO coefficients.
        let (start, middle, end, pins) = if mode == 1 {
            (
                [[0, one, 0xbf90_0000], [0xbf00_0000, 0, 0x3f70_0000]],
                [
                    [0x3f35_04f7, 0xbf35_04f7, 0x3f62_4635],
                    [0x3eb5_04f7, 0x3eb5_04f7, 0x3f25_7d84],
                ],
                [[0, 0xbf80_0000, 0x3f90_0000], [0x3f00_0000, 0, 0x3f88_0000]],
                [[112, 112], [208, 176], [224, 144]],
            )
        } else {
            (
                [[0, 0xbf80_0000, 0x3f90_0000], [0x3f00_0000, 0, 0x3ea0_0000]],
                [
                    [0x3f35_04f7, 0x3f35_04f7, 0xbe54_13dc],
                    [0xbeb5_04f7, 0x3eb5_04f7, 0x3ed2_bec2],
                ],
                [[0, one, 0xbe00_0000], [0xbf00_0000, 0, 0x3f30_0000]],
                [[128, 48], [16, 176], [112, 192]],
            )
        };
        [
            (-1.0, start, pins[0], false),
            (1.0, middle, pins[1], false),
            (3.0, end, pins[2], false),
            (1.0, middle, pins[1], true),
        ]
        .map(|(frame, [[a, b, s], [c, d, t]], [left, right], fallback)| {
            (
                frame,
                [a, b, 0, s, c, d, 0, t, 0, 0, one, 0],
                left,
                right,
                fallback,
            )
        })
    } else if rotate {
        // A keyed -90° to +90° rotation reaches +45° halfway, with
        // the SDK's table entry sin(45°) = cos(45°) = 0.707107.
        // These words include the Maya pivot, two scales, and U/V offsets.
        let start = [
            0,
            0xbf80_0000,
            0,
            0x3f60_0000,
            0x3f00_0000,
            0,
            0,
            0x3ee0_0000,
            0,
            0,
            one,
            0,
        ];
        let middle = [
            0x3f35_04f7,
            0x3f35_04f7,
            0,
            0xbeaa_09ee,
            0xbeb5_04f7,
            0x3eb5_04f7,
            0,
            0x3f30_0000,
            0,
            0,
            one,
            0,
        ];
        let end = [
            0,
            one,
            0,
            0xbe00_0000,
            0xbf00_0000,
            0,
            0,
            0x3f70_0000,
            0,
            0,
            one,
            0,
        ];
        [
            (-1.0, start, 192, 128, false),
            (1.0, middle, 112, 160, false),
            (3.0, end, 128, 192, false),
            (1.0, middle, 112, 160, true),
        ]
    } else {
        // Tu at the midpoint is -0.375 from the signed endpoint slopes.
        [
            (-1.0, -0.0, 32, 144, false),
            (1.0, 0.375, 80, 192, false),
            (3.0, 0.5, 96, 208, false),
            (1.0, 0.375, 80, 192, true),
        ]
        .map(|(frame, u, left, right, fallback)| {
            let words = [
                1.0f32, 0.0, 0.0, u, 0.0, 0.5, 0.0, 0.3125, 0.0, 0.0, 1.0, 0.0,
            ]
            .map(f32::to_bits);
            (frame, words, left, right, fallback)
        })
    };
    for (frame, words, left, right, fallback) in frames {
        fifo.gpu = Gpu::default();
        let mut post = Stream(Vec::new());
        post.xf(0x500, &words);
        for stream in [&prefix, &draw_fifo, &post, &triangles, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let [Cmd::Draw(_), Cmd::Draw(draw), last @ Cmd::CopyXfb { .. }] = reference.cmds.as_slice()
        else {
            panic!(
                "expected textured draw before XFB at frame {frame}: {:?}",
                reference.cmds
            );
        };
        let (expected, expected_xfb) = snapshot(&mut fifo, &reference);
        assert_eq!(px(&expected, 68, 68), [left, left, left, 255]);
        assert_eq!(px(&expected, 88, 88), [right, right, right, 255]);
        assert!((0x58_0000..0x5c_0000).contains(&expected.depth[68 * 640 + 68]));
        assert!(expected.depth[88 * 640 + 88] < 0xe0_0000);
        assert_eq!((expected_xfb.width, expected_xfb.height), (112, 96));
        let xfb_pixel = (24 * 112 + 24) * 4;
        assert_eq!(
            &expected_xfb.rgba[xfb_pixel..xfb_pixel + 4],
            &[left, left, left, 255]
        );
        host.gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        let out = if fallback {
            assert_eq!(
                sample(&archive, &malformed, frame),
                Err(Error::UnsupportedTextureSrt("SRT0 key timeline")),
            );
            for stream in [&draw_fifo, &post, &triangles, &copy] {
                host.gpu.feed(&stream.0, &host.mem, &mut Vec::new());
            }
            host.gpu.take_output()
        } else {
            let mut shading = reference.shadings[draw.shading as usize];
            let texture = upload.get_or_insert_with(|| {
                archive
                    .upload_tex0(b"ink-\xfe", &mut host.gpu)
                    .unwrap()
                    .unwrap()
            });
            shading.0[sh::TEX] = texture.binding().id;
            let mut out = host.gpu.take_output();
            let screen = Screen {
                offset_x: 342.0,
                offset_y: 342.0,
            };
            let matrix = sample(&archive, &animations, frame).unwrap().unwrap();
            xf.write(0x1050, 1 << 8); // The normalized dual transform is outside the slice.
            let regs = xf.regs;
            let generation = xf.setup_gen;
            let old_post = xf.mem[0x500..0x50c].to_vec();
            let prefix_digest = out.digest();
            assert_eq!(
                matrix.apply(&mut xf),
                Err(Error::UnsupportedTextureSrt("SRT0 XF texture generation"))
            );
            assert_eq!(xf.mem[0x500..0x50c], old_post);
            assert_eq!(xf.regs, regs);
            assert_eq!(xf.setup_gen, generation);
            assert_eq!(
                mesh.append_to(&mut out, &xf, screen, shading, draw.raster, draw.scissor),
                Err(RigidXfDrawError::UnsupportedXfState),
            );
            assert_eq!(out.digest(), prefix_digest);
            xf.write(0x1050, 0);
            matrix.apply(&mut xf).unwrap();
            assert_eq!(xf.mem[0x500..0x50c], words, "raw SRT0 frame {frame}");
            let first = out.vertices.len();
            mesh.append_to(&mut out, &xf, screen, shading, draw.raster, draw.scissor)
                .unwrap();
            assert_eq!(out.vertices.len() - first, 6);
            for (actual, expected) in out.vertices[first..].iter().zip(&reference.vertices[4..]) {
                assert_eq!(actual.tex[0], expected.tex[0]);
            }
            out.cmds.push(*last);
            out
        };
        let (actual, actual_xfb) = snapshot(&mut host, &out);
        assert_eq!(
            px(&actual, 68, 68),
            [left, left, left, 255],
            "native SRT0 frame {frame}"
        );
        assert_eq!(
            px(&actual, 88, 88),
            [right, right, right, 255],
            "native SRT0 frame {frame}"
        );
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!((actual_xfb.width, actual_xfb.height), (112, 96));
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        host.gpu.recycle(out);
    }
    let mut bad_effect = packed.clone();
    bad_effect[BRRES_MATERIAL_AT + 0x252] = 1;
    assert_eq!(
        sample(&Brres::parse(&bad_effect).unwrap(), &animations, 0.0),
        Err(Error::UnsupportedTextureSrt("MDL0 TEX0 matrix effect")),
    );
    if mode != 0 {
        let mut constant = srt0.clone();
        // Each record supplies only the values selected by its authored
        // flags. Expected rows follow the corresponding SDK builder.
        for (track, xsi, max) in [
            (
                &[0xf][..],
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            ),
            (
                &[0x6d, 0.5f32.to_bits(), 0.25f32.to_bits()][..],
                [[0.5, 0.0, 0.0], [0.0, 0.25, 0.75]],
                [[0.5, 0.0, 0.25], [0.0, 0.25, 0.375]],
            ),
            (
                &[0x307, 0.125f32.to_bits(), (-0.25f32).to_bits()][..],
                [[1.0, 0.0, -0.125], [0.0, 1.0, -0.25]],
                [[1.0, 0.0, -0.125], [0.0, 1.0, -0.25]],
            ),
            (
                &[
                    0x365,
                    0.5f32.to_bits(),
                    0.25f32.to_bits(),
                    0.125f32.to_bits(),
                    (-0.25f32).to_bits(),
                ][..],
                [[0.5, 0.0, -0.0625], [0.0, 0.25, 0.6875]],
                [[0.5, 0.0, 0.1875], [0.0, 0.25, 0.3125]],
            ),
            (
                &[0x8b, 90.0f32.to_bits()][..],
                [[0.0, -1.0, 1.0], [1.0, 0.0, 1.0]],
                [[0.0, 1.0, -0.0], [-1.0, 0.0, 1.0]],
            ),
            (
                &[0xe9, 0.5f32.to_bits(), 0.25f32.to_bits(), 90.0f32.to_bits()][..],
                [[0.0, -0.5, 0.5], [0.25, 0.0, 1.0]],
                [[0.0, 0.5, 0.25], [-0.25, 0.0, 0.625]],
            ),
            (
                &[
                    0x383,
                    90.0f32.to_bits(),
                    0.125f32.to_bits(),
                    (-0.25f32).to_bits(),
                ][..],
                [[0.0, -1.0, 1.25], [1.0, 0.0, 0.875]],
                [[0.0, 1.0, -0.25], [-1.0, 0.0, 1.125]],
            ),
        ] {
            set_archive_words(&mut constant, 0xe4, track);
            sample(&archive, &Brres::parse(&constant).unwrap(), 1.0)
                .unwrap()
                .unwrap()
                .apply(&mut xf)
                .unwrap();
            let [[a, b, s], [c, d, t]] = if mode == 1 { xsi } else { max };
            assert_eq!(
                xf.mem[0x500..0x50c],
                [a, b, 0.0, s, c, d, 0.0, t, 0.0, 0.0, 1.0, 0.0].map(f32::to_bits),
                "mode {mode}, flags {:#x}",
                track[0],
            );
        }

        let mut invalid = srt0.clone();
        for bad_mode in [3, u32::MAX] {
            set_archive_words(&mut invalid, 0xa4, &[bad_mode]);
            assert_eq!(
                sample(&archive, &Brres::parse(&invalid).unwrap(), 1.0),
                Err(Error::UnsupportedTextureSrt("SRT0 matrix mode or frame")),
            );
        }
        let mut uncertain = srt0.clone();
        let (u, error) = if mode == 1 {
            (0.75f32, "SRT0 XSI offset rounding")
        } else {
            (0.125f32, "SRT0 3ds Max offset rounding")
        };
        set_archive_words(&mut uncertain, 0xf4, &[u.to_bits()]);
        assert_eq!(
            sample(&archive, &Brres::parse(&uncertain).unwrap(), 1.0),
            Err(Error::UnsupportedTextureSrt(error)),
        );
        return;
    }
    if rotate {
        let mut constant = srt0.clone();
        for (track, words) in [
            (
                &[0x8b, 90.0f32.to_bits()][..],
                [0, one, 0, 0, 0xbf80_0000, 0, 0, one, 0, 0, one, 0],
            ),
            (
                &[
                    0x383,
                    90.0f32.to_bits(),
                    0.125f32.to_bits(),
                    (-0.125f32).to_bits(),
                ][..],
                [
                    0,
                    one,
                    0,
                    0xbe00_0000,
                    0xbf80_0000,
                    0,
                    0,
                    0x3f60_0000,
                    0,
                    0,
                    one,
                    0,
                ],
            ),
            (
                &[0xe9, one, 0.5f32.to_bits(), 90.0f32.to_bits()][..],
                [0, one, 0, 0x8000_0000, 0xbf00_0000, 0, 0, one, 0, 0, one, 0],
            ),
        ] {
            // Rotation-only, rotation/translation and scale/rotation each
            // have their own authored flag dispatch in Maya.
            set_archive_words(&mut constant, 0xe4, track);
            sample(&archive, &Brres::parse(&constant).unwrap(), 1.0)
                .unwrap()
                .unwrap()
                .apply(&mut xf)
                .unwrap();
            assert_eq!(xf.mem[0x500..0x50c], words);
        }
        set_archive_words(&mut constant, 0xe4, &[0x8b, 360_000.0f32.to_bits()]);
        assert_eq!(
            sample(&archive, &Brres::parse(&constant).unwrap(), 1.0),
            Err(Error::UnsupportedTextureSrt("SRT0 rotation angle range")),
        );
        let mut uncertain = srt0.clone();
        set_archive_words(&mut uncertain, 0xec, &[0.7_f32.to_bits()]);
        assert_eq!(
            sample(&archive, &Brres::parse(&uncertain).unwrap(), 0.0),
            Err(Error::UnsupportedTextureSrt("SRT0 Maya offset rounding")),
        );
        return;
    }
    let mut uncertain = srt0.clone();
    set_archive_words(&mut uncertain, 0xec, &[0.7_f32.to_bits()]);
    assert_eq!(
        sample(&archive, &Brres::parse(&uncertain).unwrap(), 1.0),
        Err(Error::UnsupportedTextureSrt("SRT0 Maya offset rounding")),
    );
    assert_eq!(xf.mem[0x503], 0.5f32.to_bits());
    let mut scale_only = srt0.clone();
    set_archive_words(&mut scale_only, 0xe4, &[0x6d]);
    sample(&archive, &Brres::parse(&scale_only).unwrap(), 0.0)
        .unwrap()
        .unwrap()
        .apply(&mut xf)
        .unwrap();
    let half = 0.5f32.to_bits();
    assert_eq!(
        xf.mem[0x500..0x50c],
        [one, 0, 0, 0, 0, half, 0, half, 0, 0, one, 0],
    );
    let mut identity = srt0.clone();
    set_archive_words(&mut identity, 0xe4, &[0xf]);
    sample(&archive, &Brres::parse(&identity).unwrap(), 0.0)
        .unwrap()
        .unwrap()
        .apply(&mut xf)
        .unwrap();
    assert_eq!(
        xf.mem[0x500..0x50c],
        [one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0]
    );
}

fn srt0_model_fixture([[u0, v0], [u1, v1]]: [[f32; 2]; 2]) -> Vec<u8> {
    let mut packed = clr0_channel_model_fixture();
    const OBJ: usize = BRRES_MODEL_AT + 0x180;
    let positions = [0, 1, 2, 2, 1, 3];
    let mut data = vec![0x90, 0, 6];
    for (i, pos) in positions.into_iter().enumerate() {
        let index = u8::from(i >= 3);
        data.extend([pos, index, index]);
    }
    packed[OBJ + 0xa0..OBJ + 0xa0 + data.len()].copy_from_slice(&data);
    set_archive_words(&mut packed, OBJ + 0x28, &[data.len() as u32, 0x7c, 0x2600]);
    set_archive_words(&mut packed, OBJ + 0x10, &[2, 0x14]);
    packed[OBJ + 0x50..OBJ + 0x52].fill(0);
    let mut pre = Stream(Vec::new());
    pre.cp(0x50, 0x1400)
        .cp(0x60, 2)
        .cp(0x70, 9 | (4 << 10) | (9 << 21))
        .xf(0x1008, &[0x14]);
    packed[OBJ + 0x70..OBJ + 0x70 + pre.0.len()].copy_from_slice(&pre.0);
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x2c0,
        &[u0, v0, u1, v1, 0.0, 0.0].map(f32::to_bits),
    );
    packed[BRRES_MATERIAL_AT + 0x14] = 1;
    set_archive_words(&mut packed, BRRES_MATERIAL_AT + 0x1a8, &[15, 0]);
    set_archive_words(&mut packed, BRRES_MATERIAL_AT + 0x250, &[0xffff_0001]);
    packed
}

fn srt0_animation_fixture(mode: u32, rotate: bool) -> Vec<u8> {
    const CLIP: usize = 0x80;
    const DIR: usize = 0xac;
    const MATERIAL: usize = 0xd4;
    const MATRIX: usize = 0xe4;
    let curve = if rotate { 0xfc } else { 0xf8 };
    let end = curve + 0x20;
    let mut bytes = vec![0; end];
    let mut add_name = |raw: &[u8]| {
        let at = bytes.len() + 4;
        bytes.extend((raw.len() as u32).to_be_bytes());
        bytes.extend(raw);
        bytes.resize((bytes.len() + 1).next_multiple_of(4), 0);
        at
    };
    let folder = add_name(b"AnmTexSrt(NW4R)");
    let clip = add_name(b"scroll-\xfa");
    let material = add_name(b"coat-\xfd");
    let size = bytes.len() as u32;
    set_archive_words(
        &mut bytes,
        0,
        &[
            0x6272_6573,
            0xfeff_0000,
            size,
            0x0010_0002,
            0x726f_6f74,
            0x58,
        ],
    );
    for (dir, name, target) in [
        (0x18, folder, 0x40),
        (0x40, clip, CLIP),
        (DIR, material, MATERIAL),
    ] {
        set_archive_words(&mut bytes, dir, &[40, 1, 0xffff_0000, 0x0001_0000]);
        set_archive_words(
            &mut bytes,
            dir + 32,
            &[(name - dir) as u32, (target - dir) as u32],
        );
    }
    set_archive_words(
        &mut bytes,
        CLIP,
        &[
            0x5352_5430,
            (end - CLIP) as u32,
            5,
            0xffff_ff80,
            (DIR - CLIP) as u32,
            0,
            (clip - CLIP) as u32,
            0,
            0x0002_0001,
            mode,
            0,
        ],
    );
    set_archive_words(
        &mut bytes,
        MATERIAL,
        &[
            (material - MATERIAL) as u32,
            1,
            0,
            (MATRIX - MATERIAL) as u32,
        ],
    );
    let allow = (curve - (MATRIX + 12)) as u32;
    let keys = if rotate {
        set_archive_words(
            &mut bytes,
            MATRIX,
            &[
                0x361,
                1.0f32.to_bits(),
                0.5f32.to_bits(),
                allow,
                (if mode == 0 { 0.125f32 } else { -0.125 }).to_bits(),
                (-0.125f32).to_bits(),
            ],
        );
        [
            0x0002_0000,
            0.5f32.to_bits(),
            0,
            (-90.0f32).to_bits(),
            180.0f32.to_bits(),
            2.0f32.to_bits(),
            90.0f32.to_bits(),
            0,
        ]
    } else {
        set_archive_words(
            &mut bytes,
            MATRIX,
            &[
                0x265,
                1.0f32.to_bits(),
                0.5f32.to_bits(),
                allow,
                (-0.375f32).to_bits(),
            ],
        );
        [
            0x0002_0000,
            0.5f32.to_bits(),
            0,
            0,
            (-0.25f32).to_bits(),
            2.0f32.to_bits(),
            (-0.5f32).to_bits(),
            0.25f32.to_bits(),
        ]
    };
    set_archive_words(&mut bytes, curve, &keys);
    bytes
}

#[test]
fn authored_srt0_two_maps_match_fifo_and_preserve_sparse_slots() {
    use gx::brres::{Archive as Brres, Error};
    use gx::host_mdl::RigidXfDrawError;
    use gx::texture::RGB565;
    use gx::xf::{Screen, Xf};
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const XFB: u32 = 0x9000;
    let Some(mut fifo) = rig() else { return };
    let mut host = rig().unwrap();
    let images = [false, true].map(|green| {
        let mut pixels = Vec::new();
        for tile_y in [0, 4] {
            for tile_x in [0, 4] {
                for y in tile_y..tile_y + 4 {
                    for x in tile_x..tile_x + 4 {
                        let texel = if green {
                            ((x * 2 + y * 6) as u16) << 5
                        } else {
                            ((x * 2 + 1) as u16) << 11
                        };
                        pixels.extend(texel.to_be_bytes());
                    }
                }
            }
        }
        pixels
    });
    for (address, image) in [TEX0, TEX1].into_iter().zip(&images) {
        for rig in [&mut fifo, &mut host] {
            rig.mem
                .ram_mut(0x8000_0000 + address, image.len())
                .unwrap()
                .copy_from_slice(image);
        }
    }
    let packed = srt0_two_map_model_fixture(&images[0], &images[1]);
    let model = Brres::parse(&packed).unwrap();
    let sample = |model: &Brres<'_>, clip: &[u8]| {
        let clip = Brres::parse(clip).unwrap();
        model.mdl0_srt0_two_slots(b"fin-\xff", b"coat-\xfd", &clip, b"scroll-\xfa", 1.0)
    };
    let mesh = model.rigid_normal_mesh(b"fin-\xff", 1).unwrap().unwrap();
    let sampler = model
        .upload_mdl0_sampler(b"fin-\xff", b"coat-\xfd", &mut host.gpu)
        .unwrap()
        .unwrap();
    let one = 1.0f32.to_bits();
    let identity = [one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0];
    let mut xf = Xf::default();
    let mut state = Stream(Vec::new());
    for (at, words) in [
        (0u16, identity.as_slice()),
        (0xf0, identity.as_slice()),
        (0x1009, &[1, 0, 0, u32::MAX, 0, 0, 0, 0, 0]),
        (0x1012, &[1]),
        (0x1018, &[(60 << 6) | (60 << 12)]),
        (
            0x101a,
            &[320.0f32, 264.0, 16_777_216.0, 662.0, 606.0, 0.0].map(f32::to_bits),
        ),
        (
            0x1020,
            &[
                (1.0f32 / 320.0).to_bits(),
                (-1.0f32).to_bits(),
                (1.0f32 / 264.0).to_bits(),
                (-1.0f32).to_bits(),
                one,
                0,
                1,
            ],
        ),
        (0x103f, &[2, 0x5280, 0x5300]),
        (0x1050, &[0, 3]),
    ] {
        state.xf(at, words);
        for (i, &word) in words.iter().enumerate() {
            xf.write(u32::from(at) + i as u32, word);
        }
    }
    for (i, value) in brres_transform(0.0, 0.0)
        .model_to_view
        .as_flattened()
        .iter()
        .enumerate()
    {
        xf.write(i as u32, value.to_bits());
    }
    state
        .cp(0x50, (1 << 9) | (1 << 11))
        .cp(0x60, 5)
        .cp(0x70, 9 | (4 << 10) | (9 << 21) | (1 << 30))
        .cp(0x80, 9)
        .xf(0x1008, &[0x24])
        .bp(0x00, 0x412)
        .bp(0x28, 0x40 | (0x49 << 12))
        .bp(0xc0, 0x8_fff8)
        .bp(0xc1, 0x8_ffe0)
        .bp(0xc2, 0x8_f8c0)
        .bp(0xc3, 0x8_ff80);
    texture(&mut state, 0, TEX0, RGB565);
    texture(&mut state, 1, TEX1, RGB565);
    state.bp(0x32, 7).bp(0x33, 7);
    let mut triangle = Stream(vec![0x90, 0, 3]);
    for pos in [[64.0f32, 64.0, 0.25], [96.0, 64.0, 0.5], [64.0, 96.0, 0.75]] {
        for value in pos
            .into_iter()
            .chain([0.0, 0.0, 1.0, 0.1875, 0.1875, 0.375, 0.125])
        {
            triangle.0.extend(value.to_be_bytes());
        }
    }
    let mut prefix = setup();
    prefix
        .xf(0x103f, &[0])
        .xf(0x1012, &[0])
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 255]);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 55 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let snapshot = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // Two matrix slots with independent static and animated values. Map0
    // contributes R; Map1 contributes G at a different authored coordinate.
    let s0 = [one, 0, 0, 0x3e80_0000, 0, one, 0, 0, 0, 0, one, 0];
    let s1 = [one, 0, 0, 0x3d80_0000, 0, one, 0, 0x3d80_0000, 0, 0, one, 0];
    let a0 = [one, 0, 0, 0x3f00_0000, 0, one, 0, 0, 0, 0, one, 0];
    let a1 = [one, 0, 0, 0xbd80_0000, 0, one, 0, 0x3f10_0000, 0, 0, one, 0];
    for (flags, expected, color, fallback) in [
        (3, [a0, a1], [90, 138, 0, 255], false),
        (2, [s0, a1], [57, 138, 0, 255], false),
        (1, [a0, s1], [90, 48, 0, 255], false),
        (3, [a0, a1], [90, 138, 0, 255], true),
    ] {
        let mut animation = srt0_two_slot_animation_fixture(flags);
        fifo.gpu = Gpu::default();
        let mut post = Stream(Vec::new());
        post.xf(0x500, &expected[0]).xf(0x50c, &expected[1]);
        for stream in [&prefix, &state, &post, &triangle, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let [Cmd::Draw(_), Cmd::Draw(draw), last @ Cmd::CopyXfb { .. }] = reference.cmds.as_slice()
        else {
            panic!("expected two-map candidate before XFB");
        };
        let (efb, xfb) = snapshot(&mut fifo, &reference);
        assert_eq!(px(&efb, 68, 68), color, "FIFO slots {flags:#x}");
        assert!((0x58_0000..0x5c_0000).contains(&efb.depth[68 * 640 + 68]));
        let at = (24 * 112 + 24) * 4;
        assert_eq!((xfb.width, xfb.height), (112, 96));
        assert_eq!(&xfb.rgba[at..at + 4], &color);
        host.gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        let output = if fallback {
            set_archive_words(&mut animation, 0xf8, &[f32::NAN.to_bits()]);
            assert_eq!(
                sample(&model, &animation),
                Err(Error::UnsupportedTextureSrt("SRT0 nonfinite axis"))
            );
            for stream in [&state, &post, &triangle, &copy] {
                host.gpu.feed(&stream.0, &host.mem, &mut Vec::new());
            }
            host.gpu.take_output()
        } else {
            let mut output = host.gpu.take_output();
            let mut shading = reference.shadings[draw.shading as usize];
            sampler.bind(&mut shading);
            let matrix = sample(&model, &animation).unwrap().unwrap();
            let screen = Screen {
                offset_x: 342.0,
                offset_y: 342.0,
            };
            for (i, &word) in [s0, s1].as_flattened().iter().enumerate() {
                xf.write(0x500 + i as u32, word);
            }
            let prefix_digest = output.digest();
            xf.write(0x1051, 0);
            let original_posts = xf.mem[0x500..0x518].to_vec();
            let original_registers = xf.regs;
            let original_gen = xf.setup_gen;
            assert_eq!(
                matrix.apply(&mut xf),
                Err(Error::UnsupportedTextureSrt("SRT0 XF texture generation")),
            );
            assert_eq!(xf.mem[0x500..0x518], original_posts);
            assert_eq!(xf.regs, original_registers);
            assert_eq!(xf.setup_gen, original_gen);
            assert_eq!(
                mesh.append_to(&mut output, &xf, screen, shading, draw.raster, draw.scissor),
                Err(RigidXfDrawError::UnsupportedXfState),
            );
            assert_eq!(output.digest(), prefix_digest);
            xf.write(0x1051, 3);

            if flags != 3 {
                let at = if flags == 1 { 0x50f } else { 0x503 };
                let prior = xf.mem[at];
                xf.write(at as u32, 0);
                let stale_posts = xf.mem[0x500..0x518].to_vec();
                let stale_gen = xf.setup_gen;
                assert_eq!(
                    matrix.apply(&mut xf),
                    Err(Error::UnsupportedTextureSrt("SRT0 XF static post matrix")),
                );
                assert_eq!(xf.mem[0x500..0x518], stale_posts);
                assert_eq!(xf.setup_gen, stale_gen);
                xf.write(at as u32, prior);
            }
            let generation = xf.setup_gen;
            matrix.apply(&mut xf).unwrap();
            assert_eq!(&xf.mem[0x500..0x518], expected.as_flattened());
            assert_eq!(
                xf.setup_gen,
                generation + 12 * u64::from(flags.count_ones())
            );

            let mut remapped = shading;
            remapped.0[sh::TREF] ^= 1 << 15;
            assert_eq!(
                mesh.append_to(
                    &mut output,
                    &xf,
                    screen,
                    remapped,
                    draw.raster,
                    draw.scissor
                ),
                Err(RigidXfDrawError::UnsupportedXfState),
            );
            assert_eq!(output.digest(), prefix_digest);
            let first = output.vertices.len();
            mesh.append_to(&mut output, &xf, screen, shading, draw.raster, draw.scissor)
                .unwrap();
            assert_eq!(output.vertices.len() - first, 3);
            for (actual, expected) in output.vertices[first..]
                .iter()
                .zip(&reference.vertices[4..])
            {
                assert_eq!(actual.tex[..2], expected.tex[..2]);
            }
            output.cmds.push(*last);
            output
        };
        let (actual, actual_xfb) = snapshot(&mut host, &output);
        assert!(actual.color == efb.color && actual.depth == efb.depth);
        assert_eq!((actual_xfb.width, actual_xfb.height), (112, 96));
        assert!(actual_xfb.rgba == xfb.rgba);
        host.gpu.recycle(output);
    }
    let mut aliased = srt0_two_slot_animation_fixture(3);
    set_archive_words(&mut aliased, 0xe4, &[0x14]);
    assert_eq!(sample(&model, &aliased), Err(Error::OverlappingMembers));
    let mut alternate = packed.clone();
    set_archive_words(&mut alternate, BRRES_TWO_MAP_MATERIAL_AT + 0x1ac, &[2]);
    let sparse = srt0_two_slot_animation_fixture(2);
    assert_eq!(
        sample(&Brres::parse(&alternate).unwrap(), &sparse),
        Err(Error::UnsupportedTextureSrt("SRT0 unbound slot mode")),
    );
    set_archive_words(&mut alternate, BRRES_TWO_MAP_MATERIAL_AT + 0x1a8, &[0x7f]);
    let matrix = sample(&Brres::parse(&alternate).unwrap(), &sparse)
        .unwrap()
        .unwrap();
    for (i, &word) in identity.iter().enumerate() {
        xf.write(0x500 + i as u32, word);
    }
    matrix.apply(&mut xf).unwrap();
    assert_eq!(&xf.mem[0x500..0x518], [identity, a1].as_flattened());

    sampler.release(&mut host.gpu);
}

fn srt0_two_map_model_fixture(base: &[u8], alt: &[u8]) -> Vec<u8> {
    use gx::texture::RGB565;
    const MATERIAL: usize = BRRES_TWO_MAP_MATERIAL_AT;
    const SAMPLER: usize = MATERIAL + 0x418;
    const NRM_DIR: usize = BRRES_MODEL_AT + 0x920;
    const NRM: usize = NRM_DIR + 0x40;
    const OBJECT: usize = BRRES_MODEL_AT + MDL_SHAPE_1;
    let mut packed = pat0_mip_model_fixture(base, alt, [[0; 4]; 2]);
    let lookup = |at| u32::from_be_bytes(packed[at..at + 4].try_into().unwrap()) as usize + 0x88;
    let alt_name = lookup(0xb8);
    for tex in [lookup(0xac), lookup(0xbc)] {
        set_archive_words(&mut packed, tex + 0x18, &[0, 0x0008_0008, RGB565, 1, 0, 0]);
    }
    set_archive_words(&mut packed, SAMPLER + 4, &[0]);
    set_archive_words(
        &mut packed,
        SAMPLER + 0x34,
        &[(alt_name - SAMPLER - 0x34) as u32, 0],
    );
    for at in [SAMPLER, SAMPLER + 0x34] {
        set_archive_words(&mut packed, at + 0x18, &[0; 5]);
    }
    set_archive_words(&mut packed, MATERIAL + 0x14, &[0x0201_0200]);
    set_archive_words(&mut packed, MATERIAL + 0x1a8, &[0x77, 0]);
    set_archive_words(
        &mut packed,
        MATERIAL + 0x1b0,
        &[1.0f32, 1.0, 0.0, -0.25, 0.0, 1.0, 1.0, 0.0, -0.0625, 0.0625].map(f32::to_bits),
    );
    set_archive_words(&mut packed, MATERIAL + 0x250, &[0xffff_0001]);
    set_archive_words(&mut packed, MATERIAL + 0x284, &[0xffff_0001]);

    // Place the one-element XYZ normal resource in the old material's
    // reserved space. The actual two-sampler material lives after ST1.
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x1c,
        &[(NRM_DIR - BRRES_MODEL_AT) as u32],
    );
    set_archive_words(&mut packed, NRM_DIR, &[40, 1, 0xffff_0000, 0x0001_0000]);
    set_archive_words(&mut packed, NRM_DIR + 36, &[(NRM - NRM_DIR) as u32]);
    set_archive_words(
        &mut packed,
        NRM,
        &[
            0x40,
            (-(NRM as i32 - BRRES_MODEL_AT as i32)) as u32,
            0x20,
            0,
            0,
            0,
            4,
            0x000c_0001,
        ],
    );
    set_archive_words(&mut packed, NRM + 0x20, &[0, 0, 1.0f32.to_bits()]);
    set_archive_words(
        &mut packed,
        BRRES_MODEL_AT + 0x2c0,
        &[0.1875f32; 6].map(f32::to_bits),
    );
    packed[BRRES_MODEL_AT + MDL_SECOND_UV + 0x40..BRRES_MODEL_AT + MDL_SECOND_UV + 0x44]
        .copy_from_slice(&[0, 3, 0, 1]);
    set_archive_words(&mut packed, OBJECT + 0x0c, &[0x1400, 10, 0x24]);
    set_archive_words(&mut packed, OBJECT + 0x28, &[15, 0x8c, 0x6600]);
    packed[OBJECT + 0x4a..OBJECT + 0x4c].fill(0);
    let mut defs = Stream(Vec::new());
    defs.cp(0x50, 0x1400)
        .cp(0x60, 10)
        .cp(0x70, 9 | (4 << 10) | (9 << 21) | (1 << 30))
        .xf(0x1008, &[0x24])
        .cp(0x80, 0x37);
    packed[OBJECT + 0x70..OBJECT + 0x70 + defs.0.len()].copy_from_slice(&defs.0);
    packed[OBJECT + 0xb0..OBJECT + 0xbf]
        .copy_from_slice(&[0x90, 0, 3, 0, 0, 0, 0, 1, 0, 1, 0, 2, 0, 2, 0]);
    packed
}

fn srt0_two_slot_animation_fixture(flags: u32) -> Vec<u8> {
    let mut bytes = srt0_animation_fixture(0, false);
    set_archive_words(
        &mut bytes,
        0xd8,
        &[flags, 0, if flags == 2 { 0x20 } else { 0x14 }, 0x20],
    );
    set_archive_words(&mut bytes, 0xe8, &[0x307, (-0.5f32).to_bits(), 0]);
    set_archive_words(
        &mut bytes,
        0xf4,
        &[0x307, 0.0625f32.to_bits(), 0.5625f32.to_bits()],
    );
    bytes
}

#[test]
fn owned_mdl0_draw_plans_keep_both_authored_passes_after_archive_drop() {
    use gx::brres::{
        Archive as Brres, MaterialSampler, ModelDrawMaterial, ModelDrawPass, ModelDrawPose,
        ModelSubmitError,
    };
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output, Raster, Rect, Shading, SHADING_WORDS};

    const MODEL: &[u8] = b"fin-\xff";
    const NAMES: [&[u8]; 2] = [b"under-\xfb", b"coat-\xfd"];
    const BLENDS: [u32; 2] = [0x18, 0x09];
    const ORDERS: [[u16; 2]; 2] = [[1, 0], [0, 1]];
    fn materials(samplers: &[MaterialSampler; 2]) -> [Option<ModelDrawMaterial<'_>>; 2] {
        std::array::from_fn(|id| {
            Some(ModelDrawMaterial {
                sampler: &samplers[id],
                shading: Shading([0; SHADING_WORDS]),
                raster: Raster {
                    blend: BLENDS[id],
                    zmode: 0x1f,
                    cull: 0,
                    efb_alpha: true,
                },
            })
        })
    }

    let view = brres_transform(0.0, 0.0);
    let matrices = [
        view.model_to_view,
        brres_transform(8.0, 0.125).model_to_view,
    ];
    let pose = ModelDrawPose {
        visible_bones: &[true, true],
        model_to_view: &matrices,
        view_to_clip: view.view_to_clip,
    };
    let hidden = ModelDrawPose {
        visible_bones: &[false, true],
        ..pose
    };
    let clip = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let mut port = GpuPort::default();
    let (plans, samplers, uploads) = {
        let bytes = model_archive(&[0; 32], gx::texture::C4, &[0xfc, 0, 0x80, 0x1f], true);
        let container = U8::parse(&bytes).unwrap();
        let archive = Brres::parse(container.file(b"shapes.brres").unwrap().unwrap()).unwrap();
        let samplers = NAMES.map(|name| {
            port.upload_mdl0_sampler(&archive, MODEL, name)
                .unwrap()
                .unwrap()
        });
        let uploads = port.take_output().new_textures;
        assert_eq!(uploads.len(), 2);
        let materials = materials(&samplers);
        let plans = [ModelDrawPass::Opaque, ModelDrawPass::Translucent].map(|pass| {
            let plan = archive.model_draw_plan(MODEL, pass).unwrap().unwrap();
            let mut output = Output {
                new_textures: uploads.clone(),
                ..Default::default()
            };
            plan.append_to(&mut output, &hidden, &[None, materials[1]], clip)
                .unwrap();
            plan.append_to(&mut output, &pose, &materials, clip)
                .unwrap();
            (plan.into_owned(), output.digest())
        });
        (plans, samplers, uploads)
    };

    let materials = materials(&samplers);
    for (index, (plan, expected)) in plans.iter().enumerate() {
        let order = ORDERS[index];
        assert_eq!(plan.draws().len(), 2);
        for (draw, id) in plan.draws().zip(order) {
            assert_eq!(draw.material_name, NAMES[usize::from(id)]);
            assert_eq!(
                (draw.material_id, draw.shape_id, draw.visibility_bone_id),
                (id, id, id)
            );
            assert_eq!(draw.priority, [7, 3][usize::from(id)]);
            assert!(plan.mesh(draw.shape_id).is_some());
        }
        assert!(plan.mesh(2).is_none());

        let mut output = Output {
            new_textures: uploads.clone(),
            ..Default::default()
        };
        plan.append_to(&mut output, &hidden, &[None, materials[1]], clip)
            .unwrap();
        assert_eq!(output.draw_ops, 1);
        let before = output.digest();
        let texture_uses = output.host_texture_uses.len();
        assert_eq!(texture_uses, 1);
        output.draw_ops = u32::MAX - 1;
        assert!(matches!(
            plan.append_to(&mut output, &pose, &materials, clip),
            Err(ModelSubmitError::Mesh { command: 1, .. })
        ));
        assert_eq!(output.digest(), before);
        assert_eq!(output.draw_ops, u32::MAX - 1);
        assert_eq!(output.host_texture_uses.len(), texture_uses);
        output.draw_ops = 1;
        plan.append_to(&mut output, &pose, &materials, clip)
            .unwrap();
        assert_eq!(output.draw_ops, 3);
        assert_eq!(output.host_texture_uses.len(), 2);
        assert_eq!(output.digest(), *expected);
        let [Cmd::Draw(_), Cmd::Draw(first), Cmd::Draw(second)] = output.cmds.as_slice() else {
            panic!("expected the preserved draw followed by both owned draws");
        };
        for (draw, id) in [first, second].into_iter().zip(order.map(usize::from)) {
            assert_eq!(draw.raster.blend, BLENDS[id]);
            assert_eq!(
                output.shadings[draw.shading as usize].0[sh::TEX],
                uploads[id].id
            );
        }
    }
}

#[test]
fn u8_brres_draw_opa_matches_ordered_fifo_draws() {
    use gx::brres::{Archive as Brres, Error, OpaqueMaterial, OpaquePose, OpaqueSubmitError};
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};

    let Some(mut fifo) = rig() else { return };
    let pixels = [0; 32];
    let colors = [0xfc, 0, 0x80, 0x1f];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, pixels.len())
        .unwrap()
        .copy_from_slice(&pixels);
    let mut stream = setup();
    texture(&mut stream, 0, TEX0, gx::texture::C4);
    texgen(&mut stream);
    stream
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_fff8)
        .bp(0x40, 0x1f);
    for (i, (index_zero, mode, points)) in [
        (
            [0xfc, 0],
            0x102,
            [
                [64.0_f32, 64.0, 0.25],
                [96.0, 64.0, 0.50],
                [64.0, 96.0, 0.75],
            ],
        ),
        (
            [0x83, 0xe0],
            0x101,
            [
                [72.0_f32, 64.0, 0.375],
                [104.0, 64.0, 0.625],
                [72.0, 96.0, 0.875],
            ],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let palette = TEX1 + i as u32 * 32;
        fifo.mem.ram_mut(0x8000_0000 + palette, 32).unwrap()[..2].copy_from_slice(&index_zero);
        let tlut = 0x100 + i as u32;
        stream.bp(0x64, palette >> 5).bp(0x65, tlut | (1 << 10));
        stream.bp(0x98, tlut | (2 << 10)).bp(0x80, mode);
        stream.bp(0x41, 8 | ((i as u32) << 4));
        stream.0.extend([0x90, 0, 3]);
        for vertex in points {
            for value in vertex {
                stream.0.extend(value.to_be_bytes());
            }
            stream.0.extend([255; 4]);
        }
    }
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(fifo_first), Cmd::Draw(fifo_second)] = reference.cmds.as_slice() else {
        panic!("expected two independent FIFO draws");
    };
    assert_ne!(fifo_first.raster, fifo_second.raster);
    let scissor = fifo_first.scissor;
    assert_eq!(reference.new_textures.len(), 2);
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();
    assert_eq!(px(&expected, 68, 68), [255, 0, 0, 255]);
    assert_eq!(px(&expected, 80, 68), [0, 255, 0, 255]);
    assert_eq!(px(&expected, 100, 66), [0, 255, 0, 255]);

    let bytes = model_archive(&pixels, gx::texture::C4, &colors, true);
    let u8 = U8::parse(&bytes).unwrap();
    let packed = u8.file(b"shapes.brres").unwrap().unwrap();
    let archive = Brres::parse(packed).unwrap();
    for (offset, invalid, expected) in [
        (0, 3, Error::UnsupportedDrawCommand(3)),
        (
            2,
            2,
            Error::DrawIndexOutOfBounds {
                field: "material",
                index: 2,
            },
        ),
        (
            4,
            2,
            Error::DrawIndexOutOfBounds {
                field: "shape",
                index: 2,
            },
        ),
        (
            6,
            2,
            Error::DrawIndexOutOfBounds {
                field: "visibility bone",
                index: 2,
            },
        ),
        (16, 4, Error::Malformed),
    ] {
        let mut bad = packed.to_vec();
        bad[BRRES_MODEL_AT + MDL_DRAW_OPA + offset] = invalid;
        assert_eq!(
            Brres::parse(&bad)
                .unwrap()
                .opaque_draw_plan(b"fin-\xff")
                .err(),
            Some(expected)
        );
    }
    let plan = archive.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let [first, second] = plan.draws() else {
        panic!("expected two DrawOpa commands")
    };
    assert_eq!(
        (
            first.material_id,
            first.shape_id,
            first.visibility_bone_id,
            first.priority
        ),
        (1, 1, 1, 3)
    );
    assert_eq!(
        (
            second.material_id,
            second.shape_id,
            second.visibility_bone_id,
            second.priority
        ),
        (0, 0, 0, 7)
    );
    assert_eq!(first.material_name, b"coat-\xfd");
    assert_eq!(second.material_name, b"under-\xfb");
    let samplers = [second, first].map(|command| {
        archive
            .upload_mdl0_sampler(b"fin-\xff", command.material_name, &mut fifo.gpu)
            .unwrap()
            .unwrap()
    });
    let materials = [fifo_second, fifo_first].map(|draw| {
        let mut shading = reference.shadings[draw.shading as usize];
        for word in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
            shading.0[word] = 0;
        }
        (shading, draw.raster)
    });
    let materials = [0, 1].map(|slot| {
        Some(OpaqueMaterial {
            sampler: &samplers[slot],
            shading: materials[slot].0,
            raster: materials[slot].1,
        })
    });
    let view = brres_transform(0.0, 0.0);
    let model_to_view = [
        view.model_to_view,
        brres_transform(8.0, 0.125).model_to_view,
    ];
    let pose = OpaquePose {
        visible_bones: &[true, true],
        model_to_view: &model_to_view,
        view_to_clip: view.view_to_clip,
    };
    let mut actual = fifo.gpu.take_output();
    let uploads = actual.new_textures.clone();
    let missing = [None, materials[1]];
    let incomplete_pose = OpaquePose {
        model_to_view: &model_to_view[..1],
        ..pose
    };
    let hidden_pose = OpaquePose {
        visible_bones: &[false, true],
        ..incomplete_pose
    };
    let mut hidden = Output {
        new_textures: uploads.clone(),
        ..Default::default()
    };
    plan.append_to(&mut hidden, &hidden_pose, &missing, scissor)
        .unwrap();
    assert_eq!(hidden.draw_ops, 1);
    let before = hidden.digest();
    assert_eq!(
        plan.append_to(&mut hidden, &pose, &missing, scissor),
        Err(OpaqueSubmitError::MissingMaterial(0))
    );
    assert_eq!(hidden.digest(), before);
    assert_eq!(
        plan.append_to(&mut hidden, &incomplete_pose, &materials, scissor),
        Err(OpaqueSubmitError::MissingPose(1))
    );
    assert_eq!(hidden.digest(), before);
    let missing_visibility = OpaquePose {
        visible_bones: &[true],
        ..pose
    };
    assert_eq!(
        plan.append_to(&mut hidden, &missing_visibility, &materials, scissor),
        Err(OpaqueSubmitError::MissingVisibility(1))
    );
    assert_eq!(hidden.digest(), before);
    let mut nonfinite = model_to_view;
    nonfinite[1][0][0] = f32::NAN;
    let bad_pose = OpaquePose {
        model_to_view: &nonfinite,
        ..pose
    };
    assert!(matches!(
        plan.append_to(&mut hidden, &bad_pose, &materials, scissor),
        Err(OpaqueSubmitError::Mesh {
            command: 1,
            source: gx::host_mesh::MeshDrawError::NonFiniteTransform
        })
    ));
    assert_eq!(hidden.digest(), before);
    assert_eq!(hidden.draw_ops, 1);
    hidden.draw_ops = u32::MAX - 1;
    assert!(matches!(
        plan.append_to(&mut hidden, &pose, &materials, scissor),
        Err(OpaqueSubmitError::Mesh { command: 1, .. })
    ));
    assert_eq!(hidden.draw_ops, u32::MAX - 1);
    assert_eq!(hidden.digest(), before);
    hidden.draw_ops = 1;
    plan.append_to(&mut actual, &pose, &materials, scissor)
        .unwrap();
    assert_eq!(actual.draw_ops, 2);
    let [Cmd::Draw(a), Cmd::Draw(b)] = actual.cmds.as_slice() else {
        panic!("expected two native draws");
    };
    assert_eq!(
        [a.raster, b.raster],
        [fifo_first.raster, fifo_second.raster]
    );
    let render = |out: &Output| {
        let mut fresh = rig().expect("reference renderer was available");
        fresh.r.render(out, &out.vertices, true, 0, 0, 0).unwrap();
        let snapshot = fresh.r.efb_snapshot().unwrap();
        (fresh, snapshot)
    };
    let (mut ordered, actual) = render(&actual);
    assert!(actual.color == expected.color);
    assert!(actual.depth == expected.depth);

    let mut reversed_bytes = packed.to_vec();
    let commands = &mut reversed_bytes[BRRES_MODEL_AT + MDL_DRAW_OPA..][..16];
    let (a, b) = commands.split_at_mut(8);
    a.swap_with_slice(b);
    let reversed_plan = Brres::parse(&reversed_bytes)
        .unwrap()
        .opaque_draw_plan(b"fin-\xff")
        .unwrap()
        .unwrap();
    let mut reversed = Output {
        new_textures: uploads,
        ..Default::default()
    };
    reversed_plan
        .append_to(&mut reversed, &pose, &materials, scissor)
        .unwrap();
    let (mut swapped, reversed) = render(&reversed);
    assert_eq!(px(&reversed, 80, 68), [255, 0, 0, 255]);
    assert_ne!(reversed.depth[68 * 640 + 80], expected.depth[68 * 640 + 80]);
    let only_first = Output {
        new_textures: reference.new_textures.clone(),
        vertices: reference.vertices.clone(),
        indices: reference.indices.clone(),
        shadings: reference.shadings.clone(),
        cmds: vec![reference.cmds[0]],
        ..Default::default()
    };
    let (_, expected_hidden) = render(&only_first);
    let (mut hidden_renderer, hidden) = render(&hidden);
    assert!(hidden.color == expected_hidden.color);
    assert!(hidden.depth == expected_hidden.depth);
    assert_eq!(px(&hidden, 80, 68), [255, 0, 0, 255]);
    assert_eq!(px(&hidden, 100, 66), [0, 0, 0, 255]);
    for sampler in samplers {
        sampler.release(&mut fifo.gpu);
    }
    let evictions = fifo.gpu.take_output().evicted;
    assert_eq!(evictions.len(), 2);
    ordered.r.evict(&evictions);
    swapped.r.evict(&evictions);
    hidden_renderer.r.evict(&evictions);
}

#[test]
fn threaded_mdl0_draw_xlu_keeps_authored_blend_order_through_xfb() {
    assert_threaded_mdl0_draw_xlu(ModelXluPath::Insert);
}

#[test]
fn threaded_mdl0_display_list_sequence_replacement_matches_fifo_readbacks() {
    assert_threaded_mdl0_draw_xlu(ModelXluPath::PureSequence);
}

#[test]
fn threaded_mdl0_display_list_setup_survives_replacement_and_fallback() {
    assert_threaded_mdl0_draw_xlu(ModelXluPath::SequenceWithSetup);
}

#[test]
fn threaded_mdl0_preprimitive_lists_match_original_fifo_readbacks() {
    assert_threaded_mdl0_draw_xlu(ModelXluPath::SequenceWithSetupLists);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModelXluPath {
    Insert,
    PureSequence,
    SequenceWithSetup,
    SequenceWithSetupLists,
}

fn assert_threaded_mdl0_draw_xlu(path: ModelXluPath) {
    use gx::brres::{
        Archive as Brres, Error, ModelDrawMaterial, ModelDrawPass, ModelDrawPose, ModelInjectError,
        ModelSubmitError,
    };
    use gx::host_draw::DisplayListSequence;
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Event, Output};
    use render::XfbSelection;

    const FIRST: u32 = 0x7000;
    const SECOND: u32 = 0x9000;
    const FOLLOW: [[f32; 3]; 3] = [
        [96.0, 84.0, 0.125],
        [112.0, 84.0, 0.125],
        [96.0, 100.0, 0.125],
    ];
    let setup_lists = path == ModelXluPath::SequenceWithSetupLists;
    let preserve_setup = setup_lists || path == ModelXluPath::SequenceWithSetup;
    let Some(mut fifo) = rig() else { return };
    let pixels = [0; 32];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, pixels.len())
        .unwrap()
        .copy_from_slice(&pixels);
    let copy = |addr| {
        let mut stream = Stream(Vec::new());
        stream
            .bp(0x49, 56 | (56 << 10))
            .bp(0x4a, 55 | (47 << 10))
            .bp(0x4b, addr >> 5)
            .bp(0x52, 1 << 14);
        stream
    };
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [0, 0, 255, 255]);
    let mut state = Stream(Vec::new());
    texture(&mut state, 0, TEX0, gx::texture::C4);
    texgen(&mut state);
    state
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_fff8) // Texture RGB.
        .bp(0xc1, 0x8_ffe0) // Alpha from konst selector 4 (128).
        .bp(0xf6, 4 | (4 << 9))
        .bp(0x40, 0x0f) // Depth test without a depth write.
        .bp(0x41, 0xf4a9);
    let [green, red] = [
        (
            0,
            [0x83, 0xe0],
            0x101,
            [
                [72.0f32, 64.0, 0.375],
                [104.0, 64.0, 0.625],
                [72.0, 96.0, 0.875],
            ],
        ),
        (
            1,
            [0xfc, 0],
            0x102,
            [[64.0f32, 64.0, 0.25], [96.0, 64.0, 0.5], [64.0, 96.0, 0.75]],
        ),
    ]
    .map(|(i, color, mode, points)| {
        let palette = TEX1 + i * 32;
        fifo.mem.ram_mut(0x8000_0000 + palette, 32).unwrap()[..2].copy_from_slice(&color);
        let tlut = 0x100 + i;
        let mut draw = Stream(Vec::new());
        draw.bp(0x64, palette >> 5)
            .bp(0x65, tlut | (1 << 10))
            .bp(0x98, tlut | (2 << 10))
            .bp(0x80, mode);
        draw.0.extend([0x90, 0, 3]);
        for vertex in points {
            for value in vertex {
                draw.0.extend(value.to_be_bytes());
            }
            draw.0.extend([255; 4]);
        }
        draw
    });
    let first = copy(FIRST);
    let second = copy(SECOND);
    let mut follow = Stream(Vec::new());
    if preserve_setup {
        // Independent reference uses screen-space RGBA8888 vertices.
        follow.bp(0x28, 0).bp(0xc0, 0x8_fffa).bp(0x40, 0x1f);
        follow.0.extend([0x90, 0, 3]);
        for point in FOLLOW {
            for value in point {
                follow.0.extend(value.to_be_bytes());
            }
            follow.0.extend([255, 255, 0, 255]);
        }
    }
    for stream in [&prefix, &first, &state, &green, &red, &follow, &second] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let snapshot = |rig: &mut Rig, output: &Output| {
        rig.r
            .render(output, &output.vertices, true, SECOND, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            [FIRST, SECOND].map(|addr| {
                rig.r
                    .xfb_snapshot(XfbSelection::Exact(addr))
                    .unwrap()
                    .unwrap()
            }),
        )
    };
    let (expected, expected_xfb) = snapshot(&mut fifo, &reference);
    for (x, y, color) in [
        (68, 68, [128, 0, 127, 255]),
        (80, 68, [128, 64, 63, 255]),
        (100, 66, [0, 128, 127, 255]),
        (102, 100, [0, 0, 255, 255]),
    ] {
        assert!(
            near(px(&expected, x, y), color),
            "({x}, {y}): {:?}",
            px(&expected, x, y)
        );
        assert_eq!(expected.depth[y * 640 + x], 0xe0_0000);
    }
    if preserve_setup {
        assert!(near(px(&expected, 100, 88), [128, 128, 127, 255]));
        assert_eq!(expected.depth[88 * 640 + 100], 0x20_0000);
    }
    for stream in [&prefix, &first, &state, &red, &green, &follow, &second] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let wrong = fifo.gpu.take_output();
    let (wrong, wrong_xfb) = snapshot(&mut fifo, &wrong);
    assert!(near(px(&wrong, 80, 68), [64, 128, 63, 255]));
    assert!(wrong.depth == expected.depth && wrong_xfb[1].rgba != expected_xfb[1].rgba);

    let bytes = model_archive(&pixels, gx::texture::C4, &[0xfc, 0, 0x80, 0x1f], true);
    let packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap();
    let archive = Brres::parse(packed).unwrap();
    let name = b"fin-\xff";
    let opaque = archive.opaque_draw_plan(name).unwrap().unwrap();
    let plan = archive
        .model_draw_plan(name, ModelDrawPass::Translucent)
        .unwrap()
        .unwrap();
    assert_eq!(
        [opaque.draws()[0].material_id, opaque.draws()[1].material_id],
        [1, 0]
    );
    let [a, b] = plan.draws() else {
        panic!("expected two DrawXlu records")
    };
    assert_eq!((a.material_id, a.shape_id, a.priority), (0, 0, 7));
    assert_eq!((b.material_id, b.shape_id, b.priority), (1, 1, 3));
    let mut unsupported = packed.to_vec();
    unsupported[BRRES_MODEL_AT + MDL_DRAW_XLU] = 3;
    let unsupported = Brres::parse(&unsupported).unwrap();
    assert_eq!(
        unsupported
            .model_draw_plan(name, ModelDrawPass::Translucent)
            .err(),
        Some(Error::UnsupportedDrawCommand(3))
    );
    assert_eq!(
        unsupported
            .opaque_draw_plan(name)
            .unwrap()
            .unwrap()
            .draws()
            .len(),
        2
    );

    let [Cmd::Draw(_), Cmd::CopyXfb { addr: FIRST, .. }, Cmd::Draw(a_fifo), Cmd::Draw(b_fifo), tail @ ..] =
        reference.cmds.as_slice()
    else {
        panic!("expected an opaque prefix, two translucent draws and two copies");
    };
    if preserve_setup {
        assert!(matches!(
            tail,
            [Cmd::Draw(_), Cmd::CopyXfb { addr: SECOND, .. }]
        ));
    } else {
        assert!(matches!(tail, [Cmd::CopyXfb { addr: SECOND, .. }]));
    }
    let view = brres_transform(0.0, 0.0);
    let matrices = [
        view.model_to_view,
        brres_transform(8.0, 0.125).model_to_view,
    ];
    let pose = ModelDrawPose {
        visible_bones: &[true, true],
        model_to_view: &matrices,
        view_to_clip: view.view_to_clip,
    };
    let cases: &[Option<bool>] = if path != ModelXluPath::Insert {
        &[Some(true), Some(false)]
    } else {
        &[None]
    };
    for &replacement in cases {
        let mut host = rig().expect("reference renderer was available");
        let mut port = GpuPort::default();
        port.start_thread(host.mem.view(), || {});
        let samplers = [a, b].map(|draw| {
            port.upload_mdl0_sampler(&archive, name, draw.material_name)
                .unwrap()
                .unwrap()
        });
        let materials = [(a_fifo, &samplers[0]), (b_fifo, &samplers[1])].map(|(draw, sampler)| {
            let mut shading = reference.shadings[draw.shading as usize];
            for word in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
                shading.0[word] = 0;
            }
            Some(ModelDrawMaterial {
                sampler,
                shading,
                raster: draw.raster,
            })
        });
        let mut events = Vec::new();
        for stream in [&prefix, &first] {
            port.feed(&stream.0, &host.mem, &mut events);
        }
        if let Some(accept) = replacement {
            // Both lists use one stable CP/BP state. The independent reference
            // obtains the same colors from separately configured TLUTs.
            let mut stable = Stream(Vec::new());
            stable
                .bp(0xc1, 0x8_ffe0)
                .bp(0xf6, 4 | (4 << 9))
                .bp(0x40, 0x0f)
                .bp(0x41, 0xf4a9);
            port.feed(&stable.0, &host.mem, &mut events);

            const TRIANGLE_LEN: usize = 3 + 3 * 16;
            let [green, mut red] =
                [(&green, [0, 255, 0, 255]), (&red, [255, 0, 0, 255])].map(|(stream, color)| {
                    let mut payload = stream.0[stream.0.len() - TRIANGLE_LEN..].to_vec();
                    assert_eq!(&payload[..3], &[0x90, 0, 3]);
                    for vertex in payload[3..].as_chunks_mut::<16>().0 {
                        vertex[12..].copy_from_slice(&color);
                    }
                    payload
                });
            let mut between = Stream(Vec::new());
            let mut trailing = Stream(Vec::new());
            if preserve_setup {
                let one = 1.0_f32.to_bits();
                between.cp(0x70, 1 | (4 << 1) | (1 << 14)).xf(
                    0,
                    &[one, 0, 0, 8.0_f32.to_bits(), 0, one, 0, 0, 0, 0, one, 0],
                );
                if setup_lists {
                    between.xf(0x1008, &[1]);
                }
                // The red guest list now has RGB888 and model-space X values.
                let mut transformed = vec![0x90, 0, 3];
                for vertex in red[3..].as_chunks::<16>().0 {
                    let x = f32::from_be_bytes(vertex[..4].try_into().unwrap()) - 8.0;
                    transformed.extend(x.to_be_bytes());
                    transformed.extend_from_slice(&vertex[4..15]);
                }
                red = transformed;
                trailing.bp(0x40, 0x1f).bp(0xfe, 0xff);
            }
            if !accept {
                if setup_lists {
                    between.bp(0x47, 0xface);
                } else {
                    red.extend([0x61, 0x47, 0, 0xfa, 0xce]);
                }
            }

            let mut calls = Vec::new();
            let lists: &[&[u8]] = if setup_lists {
                &[&green, &between.0, &red, &trailing.0]
            } else {
                &[&green, &red]
            };
            let address = |i| 0x8000_a000_u32 + 0x100 * i as u32;
            for (i, &list) in lists.iter().enumerate() {
                let addr = address(i);
                if i == 1 && !setup_lists {
                    calls.extend_from_slice(&between.0);
                }
                host.mem
                    .ram_mut(addr, list.len())
                    .unwrap()
                    .copy_from_slice(list);
                calls.push(0x40);
                calls.extend(addr.to_be_bytes());
                calls.extend((list.len() as u32).to_be_bytes());
                calls.resize(calls.len().next_multiple_of(32), 0);
            }
            if !setup_lists {
                calls.extend_from_slice(&trailing.0);
            }
            if accept && !preserve_setup {
                let (head, tail) = red.split_at(24);
                assert_eq!(
                    port.replace_pure_model_fifo_spans(
                        &[&green, head, tail],
                        &plan,
                        &pose,
                        &materials,
                        a_fifo.scissor,
                    ),
                    Ok(false)
                );
            }
            let live: Vec<_> = lists
                .iter()
                .enumerate()
                .map(|(i, list)| host.mem.ram(address(i), list.len()).unwrap())
                .collect();
            if preserve_setup {
                let sequence = DisplayListSequence::parse(&calls, live.len()).unwrap();
                assert_eq!(
                    port.replace_model_fifo_with_setup(
                        &host.mem,
                        &sequence,
                        &live,
                        &plan,
                        &pose,
                        &materials,
                        a_fifo.scissor,
                    ),
                    Ok(accept)
                );
            } else {
                assert_eq!(
                    port.replace_pure_model_fifo_spans(
                        &live,
                        &plan,
                        &pose,
                        &materials,
                        a_fifo.scissor
                    ),
                    Ok(accept)
                );
            }
            assert!(events.is_empty());
            if !accept {
                port.feed(&calls, &host.mem, &mut events);
                assert_eq!(events, [Event::TokenInt(0xface)]);
            }
            if preserve_setup {
                let mut post = Stream(Vec::new());
                // No vertex, matrix or raster reinitialization after the staged span.
                post.bp(0x47, 0xbaba);
                post.0.extend([0x90, 0, 3]);
                for [x, y, z] in FOLLOW {
                    for value in [x - 8.0, y, z] {
                        post.0.extend(value.to_be_bytes());
                    }
                    post.0.extend([255, 255, 0]);
                }
                port.feed(&post.0, &host.mem, &mut events);
                assert_eq!(
                    events.last(),
                    Some(&Event::TokenInt(if accept { 0x00ba } else { 0xfaba }))
                );
            }
        } else {
            assert_eq!(
                port.submit_model_draws(&plan, &pose, &[materials[0], None], a_fifo.scissor),
                Err(HostPortError::Injection(ModelInjectError::Submit(
                    ModelSubmitError::MissingMaterial(1)
                )))
            );
            port.submit_model_draws(&plan, &pose, &materials, a_fifo.scissor)
                .unwrap();
        }
        port.feed(&second.0, &host.mem, &mut events);
        for sampler in samplers {
            port.release_mdl0_sampler(sampler);
        }
        let output = port.take_output();
        if preserve_setup {
            let [Cmd::Draw(_), Cmd::CopyXfb { addr: FIRST, .. }, model @ .., Cmd::Draw(post), Cmd::CopyXfb { addr: SECOND, .. }] =
                output.cmds.as_slice()
            else {
                panic!("expected the follow-up FIFO draw before the second copy");
            };
            assert_eq!(post.raster.zmode, 0x1f);
            assert_eq!(model.len(), if replacement == Some(true) { 2 } else { 1 });
        } else if replacement == Some(false) {
            assert!(matches!(
                output.cmds.as_slice(),
                [
                    Cmd::Draw(_),
                    Cmd::CopyXfb { addr: FIRST, .. },
                    Cmd::Draw(draw),
                    Cmd::CopyXfb { addr: SECOND, .. }
                ] if draw.count == 6
            ));
        } else {
            assert_eq!(output.new_textures.len(), 2);
            assert!(output.evicted.is_empty());
            assert!(matches!(
                output.cmds.as_slice(),
                [
                    Cmd::Draw(_),
                    Cmd::CopyXfb { addr: FIRST, .. },
                    Cmd::Draw(_),
                    Cmd::Draw(_),
                    Cmd::CopyXfb { addr: SECOND, .. }
                ]
            ));
        }
        let (actual, actual_xfb) = snapshot(&mut host, &output);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        for (actual, expected) in actual_xfb.iter().zip(&expected_xfb) {
            assert_eq!(
                (actual.addr, actual.width, actual.height),
                (expected.addr, expected.width, expected.height)
            );
            assert!(actual.rgba == expected.rgba);
        }
        port.recycle(output);
        if replacement != Some(false) {
            assert_eq!(port.take_output().evicted.len(), 2);
        }
    }
}

#[test]
fn live_gx_model_submission_reaches_the_next_xfb_copy() {
    assert_live_model_copy(ModelCopyPath::Insert);
}

#[test]
fn threaded_model_triangle_replacement_and_fifo_fallback_match_readbacks() {
    assert_live_model_copy(ModelCopyPath::Triangles);
}

#[test]
fn threaded_model_display_list_replacement_and_fallback_match_readbacks() {
    assert_live_model_copy(ModelCopyPath::DisplayList);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModelCopyPath {
    Insert,
    Triangles,
    DisplayList,
}

fn assert_live_model_copy(path: ModelCopyPath) {
    use gx::brres::{
        Archive as Brres, OpaqueInjectError, OpaqueMaterial, OpaquePose, OpaqueSubmitError,
    };
    use gx::host_draw::single_display_list_call;
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::{XfbSelection, XfbSnapshot};

    const FIRST: u32 = 0x3000;
    const SECOND: u32 = 0x5000;
    const LIST: u32 = 0x8000_a000;
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const RED: [u8; 4] = [255, 0, 0, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    let Some(mut reference) = rig() else { return };
    let copy = |stream: &mut Stream, addr| {
        stream.bp(0x49, 56 | (56 << 10)).bp(0x4a, 55 | (47 << 10));
        stream.bp(0x4b, addr >> 5).bp(0x52, 1 << 14);
    };
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, BLUE);
    copy(&mut prefix, FIRST);
    let mut suffix = Stream(Vec::new());
    copy(&mut suffix, SECOND);
    suffix.quad(76.0, 64.0, 92.0, 80.0, 0.125, GREEN);
    let mut guest = vec![0x90, 0, 3];
    for vertex in [
        [64.0f32, 64.0, 0.25],
        [96.0, 64.0, 0.50],
        [64.0, 96.0, 0.75],
    ] {
        for value in vertex {
            guest.extend(value.to_be_bytes());
        }
        guest.extend(RED);
    }
    let guest_packet_len = guest.len();
    guest.resize(guest.len().next_multiple_of(32), 0);
    let call = (path == ModelCopyPath::DisplayList).then(|| {
        reference
            .mem
            .ram_mut(LIST, guest.len())
            .unwrap()
            .copy_from_slice(&guest);
        let mut fifo = vec![0x40];
        fifo.extend(LIST.to_be_bytes());
        fifo.extend((guest.len() as u32).to_be_bytes());
        fifo.resize(32, 0);
        fifo
    });
    let fifo = [
        prefix.0.as_slice(),
        call.as_deref().unwrap_or(&guest),
        &suffix.0,
    ]
    .concat();
    reference.gpu.feed(&fifo, &reference.mem, &mut Vec::new());
    let expected_out = reference.gpu.take_output();
    let [Cmd::Draw(fifo_draw), Cmd::CopyXfb { addr: FIRST, .. }, Cmd::Draw(_), Cmd::CopyXfb { addr: SECOND, .. }, Cmd::Draw(_)] =
        expected_out.cmds.as_slice()
    else {
        panic!("unexpected FIFO reference order")
    };
    let snap = |rig: &mut Rig, out: &Output| {
        rig.r
            .render(out, &out.vertices, true, SECOND, 0, 0)
            .unwrap();
        let efb = rig.r.efb_snapshot().unwrap();
        let copies = [FIRST, SECOND].map(|addr| {
            rig.r
                .xfb_snapshot(XfbSelection::Exact(addr))
                .unwrap()
                .unwrap()
        });
        (efb, copies)
    };
    let (expected, copies) = snap(&mut reference, &expected_out);
    assert_eq!(px(&expected, 68, 68), RED);
    assert_eq!(px(&expected, 80, 68), GREEN);
    let pixel = |s: &XfbSnapshot, x: usize, y: usize| -> [u8; 4] {
        let at = (y * s.width as usize + x) * 4;
        s.rgba[at..at + 4].try_into().unwrap()
    };
    assert_eq!(pixel(&copies[0], 49, 25), BLUE);
    assert_eq!(pixel(&copies[1], 49, 25), RED);

    let model = model_archive(&[0; 32], gx::texture::C4, &[0xfc, 0, 0x80, 0x1f], true);
    let packed = U8::parse(&model)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap();
    let archive = Brres::parse(packed).unwrap();
    let plan = archive.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let (draw, _) = plan.draws().split_first().unwrap();
    let transform = brres_transform(0.0, 0.0);
    let model_to_view = [transform.model_to_view];
    let pose = OpaquePose {
        visible_bones: &[false, true],
        model_to_view: &model_to_view,
        view_to_clip: transform.view_to_clip,
    };
    let mut shading = expected_out.shadings[fifo_draw.shading as usize];
    shading.0[sh::GENMODE] = 0x11;
    shading.0[sh::TREF] = 0x40;
    shading.0[sh::ENV] = 0x8_fff8;

    if path != ModelCopyPath::Insert {
        for accept in [true, false] {
            let mut candidate = rig().expect("reference renderer was available");
            let mut port = GpuPort::default();
            port.start_thread(candidate.mem.view(), || {});
            let sampler = port
                .upload_mdl0_sampler(&archive, b"fin-\xff", draw.material_name)
                .unwrap()
                .unwrap();
            let materials = [
                None,
                Some(OpaqueMaterial {
                    sampler: &sampler,
                    shading,
                    raster: fifo_draw.raster,
                }),
            ];
            let mut events = Vec::new();
            let split = prefix.0.len() - 1;
            port.feed(&prefix.0[..split], &candidate.mem, &mut events);
            assert_eq!(
                port.replace_pure_model_fifo(&guest, &plan, &pose, &materials, fifo_draw.scissor),
                Ok(false)
            ); // A preceding copy packet is incomplete.
            port.feed(&prefix.0[split..], &candidate.mem, &mut events);
            assert_eq!(
                port.replace_pure_model_fifo(
                    &guest[..guest_packet_len - 1],
                    &plan,
                    &pose,
                    &materials,
                    fifo_draw.scissor,
                ),
                Ok(false)
            );
            let mut staged = guest.clone();
            if !accept {
                staged[0] = 0x98; // The same triangle as a strip takes the guest path.
            }
            let (original, triangles) = if let Some(call) = &call {
                let (address, size) = single_display_list_call(call).unwrap();
                assert_eq!((address, size), (LIST, staged.len()));
                candidate
                    .mem
                    .ram_mut(address, size)
                    .unwrap()
                    .copy_from_slice(&staged);
                (call.as_slice(), candidate.mem.ram(address, size).unwrap())
            } else {
                (staged.as_slice(), staged.as_slice())
            };
            assert_eq!(
                port.replace_pure_model_fifo(
                    triangles,
                    &plan,
                    &pose,
                    &materials,
                    fifo_draw.scissor
                ),
                Ok(accept)
            );
            if !accept {
                port.feed(original, &candidate.mem, &mut events);
            }
            port.feed(&suffix.0, &candidate.mem, &mut events);
            port.release_mdl0_sampler(sampler);
            let out = port.take_output();
            assert!(matches!(
                out.cmds.as_slice(),
                [
                    Cmd::Draw(_),
                    Cmd::CopyXfb { addr: FIRST, .. },
                    Cmd::Draw(_),
                    Cmd::CopyXfb { addr: SECOND, .. },
                    Cmd::Draw(_)
                ]
            ));
            let (actual, captured) = snap(&mut candidate, &out);
            assert!(
                actual.color == expected.color && actual.depth == expected.depth,
                "accepted={accept}"
            );
            for (actual, expected) in captured.iter().zip(&copies) {
                assert_eq!(
                    (actual.addr, actual.width, actual.height),
                    (expected.addr, expected.width, expected.height)
                );
                assert!(
                    actual.rgba == expected.rgba,
                    "XFB at {:#x} (accepted={accept})",
                    actual.addr
                );
            }
        }
        return;
    }

    for threaded in [false, true] {
        let mut candidate = rig().expect("reference renderer was available");
        let gpu = &mut candidate.gpu;
        if threaded {
            gpu.start_transform_thread(|| {});
        }
        let sampler = archive
            .upload_mdl0_sampler(b"fin-\xff", draw.material_name, gpu)
            .unwrap()
            .unwrap();
        let decoy = archive
            .upload_mdl0_sampler(b"fin-\xff", b"under-\xfb", gpu)
            .unwrap()
            .unwrap();
        let mut decoy_shading = shading;
        decoy.bind(&mut decoy_shading);
        let evicted = decoy_shading.0[sh::TEX];
        decoy.release(gpu);
        let materials = [
            None,
            Some(OpaqueMaterial {
                sampler: &sampler,
                shading,
                raster: fifo_draw.raster,
            }),
        ];

        let mut events = Vec::new();
        let split = prefix.0.len() - 1;
        gpu.feed(&prefix.0[..split], &candidate.mem, &mut events);
        assert_eq!(
            gpu.submit_opaque_draws(&plan, &pose, &materials, fifo_draw.scissor),
            Err(OpaqueInjectError::IncompleteFifo)
        );
        gpu.feed(&prefix.0[split..], &candidate.mem, &mut events);
        assert_eq!(
            gpu.submit_opaque_draws(&plan, &pose, &[], fifo_draw.scissor),
            Err(OpaqueInjectError::Submit(
                OpaqueSubmitError::MissingMaterial(1)
            ))
        );
        gpu.submit_opaque_draws(&plan, &pose, &materials, fifo_draw.scissor)
            .unwrap();
        gpu.feed(&suffix.0, &candidate.mem, &mut events);
        let out = gpu.take_output();
        assert_eq!(out.new_textures.len(), 1);
        assert_eq!(out.evicted, [evicted]);
        assert_eq!(out.draw_ops, 3);
        assert_eq!(out.records.len(), 2);
        assert_eq!(out.model.len(), out.vertices.len());
        assert_eq!(
            out.model[out.records[1].first as usize].0,
            [76.0, 64.0, 0.125]
        );
        let [Cmd::Draw(_), Cmd::CopyXfb { addr: FIRST, .. }, Cmd::Draw(host), Cmd::CopyXfb { addr: SECOND, .. }, Cmd::Draw(_)] =
            out.cmds.as_slice()
        else {
            panic!("unexpected live submission order")
        };
        assert_eq!(
            out.shadings[host.shading as usize].0[sh::TEX],
            out.new_textures[0].id
        );
        sampler.release(gpu);
        let (actual, captured) = snap(&mut candidate, &out);
        assert!(
            actual.color == expected.color && actual.depth == expected.depth,
            "EFB (threaded={threaded})"
        );
        for (actual, expected) in captured.iter().zip(&copies) {
            assert_eq!(
                (actual.addr, actual.width, actual.height),
                (expected.addr, expected.width, expected.height)
            );
            assert!(
                actual.rgba == expected.rgba,
                "XFB at {:#x} (threaded={threaded})",
                actual.addr
            );
        }
    }
}

#[test]
fn live_rlyt_layout_matches_fifo_before_and_after_xfb_copy() {
    use gx::host_rlyt::Error;
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive as U8;
    use gx::{Cmd, Raster, Rect};
    use render::{XfbSelection, XfbSnapshot};

    const FIRST: u32 = 0x3000;
    const SECOND: u32 = 0x4000;
    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    let Some(mut reference) = rig() else { return };
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let copy = |stream: &mut Stream, addr| {
        stream.bp(0x49, 56 | (56 << 10)).bp(0x4a, 55 | (47 << 10));
        stream.bp(0x4b, addr >> 5).bp(0x52, 1 << 14);
    };
    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, BLUE);
    copy(&mut prefix, FIRST);
    let mut picture_setup = Stream(Vec::new());
    texture(&mut picture_setup, 0, TEX0, gx::texture::RGB565);
    picture_setup
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9);
    let mut guest_picture = Stream(host_picture::solid_picture_triangles(true));
    guest_picture.0.resize(160, 0);
    let mut suffix = Stream(Vec::new());
    copy(&mut suffix, SECOND);
    suffix
        .cp(0x60, 0)
        .cp(0x70, 9 | (11 << 13))
        .bp(0x00, 0x10)
        .bp(0x28, 0)
        .bp(0xc0, 0x8_fffa)
        .bp(
            0xc1,
            (7 << 13) | (7 << 10) | (7 << 7) | (5 << 4) | (1 << 19),
        )
        .bp(0x41, 0x18);
    suffix.quad(76.0, 64.0, 92.0, 80.0, 0.125, RED);
    let provide_guest_texture = |mem: &mut Mem| {
        mem.ram_mut(0x8000_0000 + TEX0, 128)
            .unwrap()
            .copy_from_slice(&[0x07, 0xe0].repeat(64));
    };
    provide_guest_texture(&mut reference.mem);
    for stream in [&prefix, &picture_setup, &guest_picture, &suffix] {
        reference
            .gpu
            .feed(&stream.0, &reference.mem, &mut Vec::new());
    }
    let expected_output = reference.gpu.take_output();
    let snapshot = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, SECOND, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            [FIRST, SECOND].map(|addr| {
                rig.r
                    .xfb_snapshot(XfbSelection::Exact(addr))
                    .unwrap()
                    .unwrap()
            }),
        )
    };
    let (expected, expected_copies) = snapshot(&mut reference, &expected_output);
    assert_eq!(px(&expected, 68, 68), GREEN);
    assert_eq!(px(&expected, 80, 68), RED);
    let copy_pixel = |xfb: &XfbSnapshot| {
        let x = xfb.width * 3 / 8;
        let y = xfb.height * 3 / 8;
        let index = ((y * xfb.width + x) * 4) as usize;
        <[u8; 4]>::try_from(&xfb.rgba[index..index + 4]).unwrap()
    };
    assert!(near(copy_pixel(&expected_copies[0]), BLUE));
    assert!(near(copy_pixel(&expected_copies[1]), GREEN));

    let bytes = host_picture::solid_picture_archive();
    let archive = U8::parse(&bytes).unwrap();
    for threaded in [false, true] {
        let mut host = rig().expect("reference renderer was available");
        provide_guest_texture(&mut host.mem);
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let layout = gpu
            .load_rlyt_layout(
                &archive,
                b"pack/blyt/plate.brlyt",
                b"pack",
                Raster {
                    blend: 8,
                    zmode: 0x1f,
                    cull: 0,
                    efb_alpha: true,
                },
            )
            .unwrap();
        for field in 0..3 {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            if field == 1 {
                gpu.feed(&picture_setup.0, &host.mem, &mut Vec::new());
                let mut vat = Stream(Vec::new());
                // RGBX8 has the same width as RGBA8. Restore RGBA8 across
                // two feeds to also check the parser's incomplete boundary.
                vat.cp(0x70, 9 | (4 << 13) | (9 << 21));
                gpu.feed(&vat.0, &host.mem, &mut Vec::new());
                let replace = |gpu: &mut GpuPort| {
                    gpu.replace_pure_rlyt_fifo(&guest_picture.0, &layout, efb, efb, 0.375)
                };
                assert_eq!(replace(&mut gpu), Ok(false));
                vat.0.clear();
                vat.cp(0x70, 9 | (11 << 13) | (9 << 21));
                gpu.feed(&vat.0[..2], &host.mem, &mut Vec::new());
                assert_eq!(replace(&mut gpu), Ok(false));
                gpu.feed(&vat.0[2..], &host.mem, &mut Vec::new());
                assert_eq!(replace(&mut gpu), Ok(true));
            } else if field == 2 {
                assert_eq!(
                    gpu.submit_rlyt_layout(&layout, efb, efb, f32::NAN),
                    Err(HostPortError::Layout(Error::InvalidDepth))
                );
                gpu.feed(&picture_setup.0, &host.mem, &mut Vec::new());
                gpu.feed(&guest_picture.0, &host.mem, &mut Vec::new());
            } else {
                assert!(gpu.submit_rlyt_layout(&layout, efb, efb, 0.375).unwrap());
            }
            gpu.feed(&suffix.0, &host.mem, &mut Vec::new());
            gpu.request_output();
            let output = gpu.finish_output();
            assert!(matches!(
                output.cmds.as_slice(),
                [
                    Cmd::Draw(_),
                    Cmd::CopyXfb { addr: FIRST, .. },
                    Cmd::Draw(_),
                    Cmd::CopyXfb { addr: SECOND, .. },
                    Cmd::Draw(_)
                ]
            ));
            assert_eq!(output.new_textures.len(), usize::from(field != 1));
            assert!(output.evicted.is_empty());
            let (actual, copies) = snapshot(&mut host, &output);
            assert!(
                actual.color == expected.color && actual.depth == expected.depth,
                "field {field}, threaded={threaded}"
            );
            for (actual, expected) in copies.iter().zip(&expected_copies) {
                assert_eq!(
                    (actual.addr, actual.width, actual.height),
                    (expected.addr, expected.width, expected.height)
                );
                assert!(
                    actual.rgba == expected.rgba,
                    "XFB {:#x}, field {field}, threaded={threaded}",
                    actual.addr
                );
            }
            gpu.recycle(output);
        }
        gpu.release_rlyt_layout(layout);
        let retired = gpu.take_output();
        assert_eq!(retired.evicted, [1]);
        assert!(retired.cmds.is_empty() && retired.new_textures.is_empty());
        host.r.evict(&retired.evicted);

        let early = gpu
            .load_rlyt_layout(
                &archive,
                b"pack/blyt/plate.brlyt",
                b"pack",
                Raster {
                    blend: 8,
                    zmode: 0x1f,
                    cull: 0,
                    efb_alpha: true,
                },
            )
            .unwrap();
        gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        assert!(gpu.submit_rlyt_layout(&early, efb, efb, 0.375).unwrap());
        gpu.feed(&suffix.0, &host.mem, &mut Vec::new());
        gpu.release_rlyt_layout(early);
        let output = gpu.take_output();
        let [upload] = output.new_textures.as_slice() else {
            panic!("releasing the handle must keep the staged draw's first upload");
        };
        let id = upload.id;
        assert!(output.evicted.is_empty());
        assert!(gpu.take_output().evicted.is_empty());
        let (actual, copies) = snapshot(&mut host, &output);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert!(copies
            .iter()
            .zip(&expected_copies)
            .all(|(a, b)| a.rgba == b.rgba));
        gpu.recycle(output);
        let retired = gpu.take_output();
        assert_eq!(retired.evicted, [id]);
        host.r.evict(&retired.evicted);
    }
}

#[test]
fn authored_brlan_panes_match_fifo_and_xfb() {
    check_authored_brlan_panes(false);
}

#[test]
fn authored_brlan_pane_rotation_and_scale_match_fifo_and_xfb() {
    check_authored_brlan_panes(true);
}

const SIZE_PANE_NAME: &[u8; 16] = b"ResizedPicture01";

#[test]
fn authored_brlan_picture_size_preserves_anchor_and_child() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x5000;
    const DEPTH: f32 = 0.375;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const BG: [u8; 4] = [24, 48, 72, 255];
    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const SIBLING: [f32; 4] = [68.0, 46.0, 60.0, 52.0];
    const CHILD: [f32; 4] = [64.0, 72.0, 56.0, 80.0];

    let Some(mut fifo) = rig() else { return };
    let texels = [
        [0xf8, 0].repeat(16),
        [0, 0x1f].repeat(16),
        [0x07, 0xe0].repeat(16),
        [0xff, 0xe0].repeat(16),
    ]
    .concat();
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(48.0, 36.0, 144.0, 88.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    texture(&mut material, 0, TEX0, RGB565);
    material
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 48 | (36 << 10))
        .bp(0x4a, 95 | (51 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let quad = |stream: &mut Stream, [right, top, left, bottom]: [f32; 4]| {
        stream.0.extend([0x80, 0, 4]);
        for ([x, y], st) in [
            ([right, top], [0.0f32, 0.0]),
            ([left, top], [1.0, 0.0]),
            ([left, bottom], [1.0, 1.0]),
            ([right, bottom], [0.0, 1.0]),
        ] {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend([255; 4]);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // The parent maps (x,y) to (120-2x, 44+y). The target's local origin
    // (12,24) lands at (96,68), which stays its bottom center. The marker
    // stays at its own local offset from (96,68), including at zero width.
    let cases = [
        (-1.0, 0, Some([106.0, 50.0, 86.0, 68.0])),
        (2.0, 0, Some([112.0, 50.0, 80.0, 68.0])),
        (8.0, 0, Some([118.0, 50.0, 74.0, 68.0])),
        (2.0, 1, Some([112.0, 48.0, 80.0, 68.0])),
        (8.0, 1, Some([118.0, 40.0, 74.0, 68.0])),
        (8.0, 2, Some([110.0, 40.0, 82.0, 68.0])),
        (8.0, 3, None),
    ];
    let expected: Vec<_> = cases
        .iter()
        .map(|&(_, _, picture)| {
            let mut draws = Stream(Vec::new());
            quad(&mut draws, SIBLING);
            if let Some(size) = picture {
                quad(&mut draws, size);
            }
            quad(&mut draws, CHILD);
            for stream in [&prefix, &material, &draws, &copy] {
                fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
            }
            let output = fifo.gpu.take_output();
            let (efb, xfb) = capture(&mut fifo, &output);
            assert_eq!((xfb.width, xfb.height), (192, 104)); // Renderer scale 2x.
            let xfb_pixel = |x: usize, y: usize| {
                let i = ((2 * (y - 36)) * 192 + 2 * (x - 48)) * 4;
                &xfb.rgba[i..i + 4]
            };
            assert_eq!(xfb_pixel(62, 74), RED);
            assert_eq!(xfb_pixel(57, 74), BLUE);
            assert_eq!(px(&efb, 66, 47), RED);
            assert_eq!(px(&efb, 62, 74), RED);
            assert_eq!(px(&efb, 57, 74), BLUE);
            assert_eq!(efb.depth[74 * 640 + 62], 0x60_0000);
            if let Some([right, top, left, _]) = picture {
                let y = top as usize + 1;
                assert_eq!(px(&efb, left as usize + 2, y), BLUE);
                assert_eq!(px(&efb, right as usize - 2, y), RED);
                assert_eq!(px(&efb, 96, y - 2), BG);
                assert_eq!(efb.depth[y * 640 + 96], 0x60_0000);
            } else {
                assert_eq!(px(&efb, 96, 60), BG);
                assert_eq!(efb.depth[60 * 640 + 96], 0xe0_0000);
            }
            (efb, xfb)
        })
        .collect();

    let clips = [
        brlan_picture_size_clip(&[(8, 10.0, 22.0)]),
        brlan_picture_size_clip(&[(8, 10.0, 22.0), (9, 12.0, 28.0)]),
        brlan_picture_size_clip(&[(9, 12.0, 28.0)]),
        brlan_picture_size_clip(&[(8, 10.0, 0.0)]),
    ]
    .map(|bytes| PictureAnimation::parse(&bytes).unwrap());
    let negative = PictureAnimation::parse(&brlan_picture_size_clip(&[
        (8, 10.0, 22.0),
        (9, 12.0, -2.0),
    ]))
    .unwrap();
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let bytes = brlan_picture_size_archive(&texels, false);
    let archive = Archive::parse(&bytes).unwrap();
    let window_bytes = brlan_picture_size_archive(&texels, true);
    let window_archive = Archive::parse(&window_bytes).unwrap();
    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let layout = gpu
            .load_rlyt_layout(&archive, b"size.brlyt", b"", raster)
            .unwrap();
        for ((frame, clip, picture), (efb, xfb)) in cases.into_iter().zip(&expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    &layout,
                    AnimationFrame {
                        animation: &clips[clip],
                        frame
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Ok(true)
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let output = gpu.take_output();
            assert_eq!(output.new_textures.len(), usize::from(frame == -1.0));
            assert_eq!(output.cmds.len(), 4 + usize::from(picture.is_some()));
            let assert_positions = |vertices: &[gx::Vertex], [r, t, l, b]: [f32; 4]| {
                for (vertex, [x, y]) in vertices.iter().zip([[r, t], [l, t], [l, b], [r, b]]) {
                    assert!((vertex.pos[0] - (x / 320.0 - 1.0)).abs() < 1.0e-7);
                    assert!((vertex.pos[1] - (y / 264.0 - 1.0)).abs() < 1.0e-7);
                    assert_eq!(vertex.pos[2..], [DEPTH, 1.0]);
                }
            };
            if let Some(bounds) = picture {
                assert_positions(&output.vertices[8..12], bounds);
                assert_positions(&output.vertices[12..16], CHILD);
            } else {
                assert_positions(&output.vertices[8..12], CHILD);
            }
            let (actual, actual_xfb) = capture(&mut host, &output);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frame {frame}, clip={clip}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frame {frame}, clip={clip}, threaded={threaded}"
            );
            gpu.recycle(output);
        }
        let window = gpu
            .load_rlyt_layout(&window_archive, b"size.brlyt", b"", raster)
            .unwrap();
        let uploads = gpu.take_output();
        assert!(uploads.cmds.is_empty());
        gpu.recycle(uploads);
        gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        for (target, animation, error) in [
            (&layout, &negative, Error::InvalidAnimationFrame),
            (
                &window,
                &clips[1],
                Error::UnsupportedAnimationPane(*SIZE_PANE_NAME),
            ),
        ] {
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    target,
                    AnimationFrame {
                        animation,
                        frame: 8.0
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Err(HostPortError::Layout(error))
            );
        }
        gpu.feed(&copy.0, &host.mem, &mut Vec::new());
        let output = gpu.take_output();
        assert!(output.new_textures.is_empty() && output.evicted.is_empty());
        assert!(matches!(
            output.cmds.as_slice(),
            [Cmd::Draw(_), Cmd::CopyXfb { addr: XFB, .. }]
        ));
        let (actual, _) = capture(&mut host, &output);
        assert_eq!(px(&actual, 96, 60), BG);
        assert_eq!(px(&actual, 66, 47), BG);
        assert_eq!(px(&actual, 62, 74), BG);
        assert_eq!(actual.depth[74 * 640 + 62], 0xe0_0000);
        gpu.recycle(output);
    }
}

fn brlan_picture_size_clip(tracks: &[(u8, f32, f32)]) -> Vec<u8> {
    let mut pai = vec![0, 8, 0, 0, 0, 0, 0, 1];
    pai.extend(20u32.to_be_bytes());
    pai.extend(24u32.to_be_bytes());
    pai.extend(SIZE_PANE_NAME);
    pai.extend(b"tail");
    pai.extend([1, 0, 0, 0]);
    pai.extend(28u32.to_be_bytes());
    pai.extend(b"RLPA");
    pai.extend([tracks.len() as u8, 0, 0, 0]);
    for i in 0..tracks.len() as u32 {
        let offset = 8 + tracks.len() as u32 * 4 + i * 36;
        pai.extend(offset.to_be_bytes());
    }
    for &(element, from, to) in tracks {
        pai.extend([0, element, 2, 0, 0, 2, 0, 0]);
        pai.extend(12u32.to_be_bytes());
        pai.extend(
            [0.0, from, 0.0, 4.0, to, 0.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
    }
    let mut bytes = rlyt_sections([(b"pai1", pai)]);
    bytes[..4].copy_from_slice(b"RLAN");
    bytes
}

fn brlan_picture_size_archive(texels: &[u8], window: bool) -> Vec<u8> {
    let [canvas, mut names, materials] = modulate_picture_sections(0);
    names.truncate(12);
    names.extend(b"ink.tpl\0");
    let pane = |name: &[u8], origin, x, y, sx, w, h| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[1, origin, 255]);
        body[4..4 + name.len()].copy_from_slice(name);
        body.extend(
            [x, y, 0.0, 0.0, 0.0, 0.0, sx, 1.0, w, h]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let picture = |name, origin, x, y, w, h| {
        let mut body = pane(name, origin, x, y, 1.0, w, h);
        body.extend([255; 16]);
        body.extend([0, 0, 1, 0]);
        body.extend(
            [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let mut resized = picture(SIZE_PANE_NAME, 7, 12.0, -24.0, 14.0, 18.0);
    if window {
        resized.splice(
            68..68,
            [0; 20]
                .into_iter()
                .chain(0x68u32.to_be_bytes())
                .chain(0u32.to_be_bytes()),
        );
    }
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", names),
        (b"mat1", materials),
        (b"pan1", pane(b"Reflected", 0, 120.0, -44.0, -2.0, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pic1", picture(b"Sibling", 0, 26.0, -2.0, 4.0, 6.0)),
        (if window { b"wnd1" } else { b"pic1" }, resized),
        (b"pas1", Vec::new()),
        (b"pic1", picture(b"Marker", 0, 16.0, -4.0, 4.0, 8.0)),
        (b"pae1", Vec::new()),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(texels);
    window_fixture_archive(&[("size.brlyt", layout), ("ink.tpl", tpl)])
}

fn check_authored_brlan_panes(srt: bool) {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x5000;
    const DEPTH: f32 = 0.375;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let Some(mut fifo) = rig() else { return };
    let texels = [
        [0xf8, 0].repeat(16),
        [0, 0x1f].repeat(16),
        [0x07, 0xe0].repeat(16),
        [0xff, 0xe0].repeat(16),
    ]
    .concat();
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let mut prefix = setup();
    prefix.cp(0x60, 0).xf(0x103f, &[0]).bp(0x40, 0x1f).quad(
        40.0,
        40.0,
        136.0,
        88.0,
        0.875,
        [24, 48, 72, 255],
    );
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (40 << 10))
        .bp(0x4a, 95 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let snapshot = |rig: &mut Rig, out: &gx::Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let mut texture_setup = Stream(Vec::new());
    texture(&mut texture_setup, 0, TEX0, RGB565);
    texture_setup
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21));
    texture_setup.xf(0x103f, &[1]).xf(0x1040, &[5 << 7]);
    texture_setup
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9);
    let rectangle = |x: f32, y: f32| [[x, y], [x + 24.0, y], [x + 24.0, y + 16.0], [x, y + 16.0]];
    let draw_quad = |stream: &mut Stream, positions: [[f32; 2]; 4]| {
        stream.0.extend([0x80, 0, 4]);
        for ([x, y], [s, t]) in
            positions
                .into_iter()
                .zip([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]])
        {
            for value in [x, y, DEPTH] {
                stream.0.extend(value.to_be_bytes());
            }
            stream.0.extend([255; 4]);
            for value in [s, t] {
                stream.0.extend(f32::to_be_bytes(value));
            }
        }
    };
    let cases = if srt {
        // Independently expanded T * Rz * S, then parent X scale and translation.
        // At frame 2 the keyed scales are (-1, 1.5), and the 45-degree
        // SDK lookup gives 0.707107 for both sine and cosine.
        vec![
            (
                -1.0,
                Some([[80.0, 52.0], [68.0, 52.0], [68.0, 72.0], [80.0, 72.0]]),
                [[77, 55], [70, 56], [77, 68]],
            ),
            (
                2.0,
                Some([
                    [80.0, 52.0],
                    [63.029434, 60.485283],
                    [96.970566, 77.45586],
                    [113.94113, 68.970566],
                ]),
                [[82, 56], [74, 61], [102, 66]],
            ),
            (
                8.0,
                Some([[80.0, 52.0], [80.0, 70.0], [136.0, 70.0], [136.0, 52.0]]),
                [[87, 54], [89, 65], [116, 54]],
            ),
        ]
    } else {
        // Hermite X from 6 to 22 over four frames, with initial slope 8,
        // is 18 at frame 2. Visibility steps off at 3 and back on at 6.
        let translated = |frame, x, x_pixel: usize| {
            (
                frame,
                Some(rectangle(x, 48.0)),
                [[x_pixel + 2, 50], [x_pixel + 18, 50], [x_pixel + 2, 61]],
            )
        };
        vec![
            translated(-1.0, 52.0, 52),
            translated(2.0, 76.0, 76),
            (2.9995, None, [[0; 2]; 3]),
            translated(8.0, 84.0, 84),
        ]
    };
    let expected: Vec<_> = cases
        .iter()
        .map(|&(_, child, pins)| {
            let mut triangles = Stream(Vec::new());
            if let Some(positions) = child {
                draw_quad(&mut triangles, positions);
            }
            draw_quad(&mut triangles, rectangle(100.0, 68.0));
            for stream in [&prefix, &texture_setup, &triangles, &copy] {
                fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
            }
            let out = fifo.gpu.take_output();
            let (efb, xfb) = snapshot(&mut fifo, &out);
            assert_eq!(px(&efb, 102, 70), [255, 0, 0, 255]);
            assert_eq!(efb.depth[70 * 640 + 102], 0x60_0000);
            if child.is_some() {
                for ([x, y], color) in
                    pins.into_iter()
                        .zip([[255, 0, 0, 255], [0, 0, 255, 255], [0, 255, 0, 255]])
                {
                    assert_eq!(px(&efb, x, y), color, "FIFO texture at ({x}, {y})");
                    assert_eq!(efb.depth[y * 640 + x], 0x60_0000);
                }
            } else {
                assert_eq!(px(&efb, 78, 50), [24, 48, 72, 255]);
                assert_eq!(efb.depth[50 * 640 + 78], 0xe0_0000);
            }
            (efb, xfb)
        })
        .collect();

    let bytes = brlan_picture_archive(&texels, false, srt);
    let archive = Archive::parse(&bytes).unwrap();
    let clip = if srt {
        brlan_srt_fixture()
    } else {
        brlan_fixture()
    };
    let clip_bytes = window_fixture_archive(&[("slide.brlan", clip.clone())]);
    let clip_archive = Archive::parse(&clip_bytes).unwrap();
    let animation = PictureAnimation::from_u8(&clip_archive, b"slide.brlan").unwrap();
    assert_eq!(animation.frame_count(), 8);
    assert!(matches!(
        PictureAnimation::from_u8(&clip_archive, b"slide"),
        Err(Error::MissingArchiveAnimation)
    ));
    let ambiguous = brlan_picture_archive(&texels, true, srt);
    let ambiguous_archive = Archive::parse(&ambiguous).unwrap();
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let layout = gpu
            .load_rlyt_layout(&archive, b"motion.brlyt", b"", raster)
            .unwrap();
        for (&(frame, child, _), (efb, xfb)) in cases.iter().zip(&expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    &layout,
                    AnimationFrame {
                        animation: &animation,
                        frame
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Ok(true)
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let out = gpu.take_output();
            assert_eq!(out.new_textures.len(), usize::from(frame == -1.0));
            assert!(out.evicted.is_empty());
            if srt {
                for (vertex, [x, y]) in out.vertices[4..8].iter().zip(child.unwrap()) {
                    assert!((vertex.pos[0] - (x / 320.0 - 1.0)).abs() < 1.0e-7);
                    assert!((vertex.pos[1] - (y / 264.0 - 1.0)).abs() < 1.0e-7);
                    assert_eq!(vertex.pos[2..], [DEPTH, 1.0]);
                }
            }
            let (actual, actual_xfb) = snapshot(&mut host, &out);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "BRLAN EFB differs at frame {frame}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "BRLAN XFB differs at frame {frame}"
            );
            gpu.recycle(out);
        }

        let duplicate = gpu
            .load_rlyt_layout(&ambiguous_archive, b"motion.brlyt", b"", raster)
            .unwrap();
        let uploads = gpu.take_output();
        assert!(uploads.cmds.is_empty());
        gpu.recycle(uploads);
        gpu.feed(&prefix.0, &host.mem, &mut Vec::new());

        // A late malformed key cannot leave earlier tracks bound or
        // emit any piece of the native picture.
        let mut malformed = clip.clone();
        let last_key = malformed.len() - if srt { 12 } else { 8 };
        malformed[last_key..last_key + 4].copy_from_slice(&f32::NAN.to_be_bytes());
        assert!(matches!(
            PictureAnimation::parse(&malformed),
            Err(Error::MalformedAnimation { offset: 160 })
        ));
        if srt {
            let mut unsupported_3d = clip.clone();
            unsupported_3d[89] = 2; // Z translation uses the unsupported 3D path.
            assert!(matches!(
                PictureAnimation::parse(&unsupported_3d),
                Err(Error::UnsupportedAnimation { offset: 88 })
            ));
            let mut outside = clip.clone();
            outside[116..120].copy_from_slice(&100_000.0f32.to_be_bytes());
            let outside = PictureAnimation::parse(&outside).unwrap();
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    &layout,
                    AnimationFrame {
                        animation: &outside,
                        frame: 8.0
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Err(HostPortError::Layout(Error::UnsupportedAnimationRotation(
                    *b"Offset\xffPicture01"
                )))
            );
        }
        assert_eq!(
            gpu.submit_animated_rlyt_layout(
                &duplicate,
                AnimationFrame {
                    animation: &animation,
                    frame: 2.0
                },
                EFB,
                EFB,
                DEPTH,
            ),
            Err(HostPortError::Layout(Error::AmbiguousAnimationPane(
                *b"Offset\xffPicture01"
            )))
        );
        assert_eq!(
            gpu.submit_animated_rlyt_layout(
                &layout,
                AnimationFrame {
                    animation: &animation,
                    frame: f32::NAN
                },
                EFB,
                EFB,
                DEPTH,
            ),
            Err(HostPortError::Layout(Error::InvalidAnimationFrame))
        );
        gpu.feed(&copy.0, &host.mem, &mut Vec::new());
        let fallback = gpu.take_output();
        assert!(matches!(
            fallback.cmds.as_slice(),
            [gx::Cmd::Draw(_), gx::Cmd::CopyXfb { addr: XFB, .. }]
        ));
        assert!(fallback.new_textures.is_empty() && fallback.evicted.is_empty());
        let (actual, _) = snapshot(&mut host, &fallback);
        assert_eq!(px(&actual, 78, 50), [24, 48, 72, 255]);
        assert_eq!(actual.depth[50 * 640 + 78], 0xe0_0000);
        gpu.recycle(fallback);
    }
}

fn brlan_fixture() -> Vec<u8> {
    let mut pai = vec![0, 8, 0, 0, 0, 0, 0, 1]; // 8 frames, no texture refs, one pane
    pai.extend(20u32.to_be_bytes()); // content table relative to pai1
    pai.extend(24u32.to_be_bytes()); // first content, relative to pai1
                                     // NW4R binds on the first 16 bytes, despite a 20-byte BRLAN name field.
    pai.extend(b"Offset\xffPicture01tail");
    pai.extend([2, 0, 0, 0]); // two categories, pane target
    pai.extend(32u32.to_be_bytes()); // RLPA relative to content
    pai.extend(108u32.to_be_bytes()); // RLVI relative to content
    pai.extend(b"RLPA\x02\0\0\0");
    pai.extend(16u32.to_be_bytes()); // X target relative to RLPA
    pai.extend(52u32.to_be_bytes()); // Y target relative to RLPA
    pai.extend([0, 0, 2, 0, 0, 2, 0, 0]); // X, two Hermite keys
    pai.extend(12u32.to_be_bytes());
    for value in [0.0f32, 6.0, 8.0, 4.0, 22.0, 0.0] {
        pai.extend(value.to_be_bytes());
    }
    pai.extend([0, 1, 2, 0, 0, 1, 0, 0]); // Y, one Hermite key
    pai.extend(12u32.to_be_bytes());
    for value in [0.0f32, -8.0, 0.0] {
        pai.extend(value.to_be_bytes());
    }
    pai.extend(b"RLVI\x01\0\0\0");
    pai.extend(12u32.to_be_bytes()); // visibility target relative to RLVI
    pai.extend([0, 0, 1, 0, 0, 3, 0, 0]); // three step keys
    pai.extend(12u32.to_be_bytes());
    for (frame, visible) in [(0.0f32, 1u16), (3.0, 0), (6.0, 3)] {
        pai.extend(frame.to_be_bytes());
        pai.extend(visible.to_be_bytes());
        pai.extend([0, 0]);
    }
    let mut rlan = rlyt_sections([(b"pai1", pai)]);
    rlan[..4].copy_from_slice(b"RLAN");
    rlan
}

fn brlan_srt_fixture() -> Vec<u8> {
    let mut pai = vec![0, 8, 0, 0, 0, 0, 0, 1];
    pai.extend(20u32.to_be_bytes());
    pai.extend(24u32.to_be_bytes());
    pai.extend(b"Offset\xffPicture01tail");
    pai.extend([1, 0, 0, 0]); // one category, pane target
    pai.extend(28u32.to_be_bytes());
    pai.extend(b"RLPA\x03\0\0\0");
    for offset in [20u32, 56, 92] {
        pai.extend(offset.to_be_bytes());
    }
    pai.extend([0, 5, 2, 0, 0, 2, 0, 0]); // Z rotation, two Hermite keys
    pai.extend(12u32.to_be_bytes());
    for value in [0.0f32, 0.0, 0.0, 4.0, 90.0, 0.0] {
        pai.extend(value.to_be_bytes());
    }
    for (target, start, end) in [(6, -0.5f32, -1.5), (7, 1.25, 1.75)] {
        pai.extend([0, target, 2, 0, 0, 2, 0, 0]);
        pai.extend(12u32.to_be_bytes());
        for value in [0.0, start, 0.0, 4.0, end, 0.0] {
            pai.extend(value.to_be_bytes());
        }
    }
    let mut rlan = rlyt_sections([(b"pai1", pai)]);
    rlan[..4].copy_from_slice(b"RLAN");
    rlan
}

fn brlan_picture_archive(texels: &[u8], ambiguous: bool, srt: bool) -> Vec<u8> {
    let [canvas, mut resources, material] = modulate_picture_sections(0);
    resources.truncate(12);
    resources.extend(b"ink.tpl\0");
    let pane = |name: &[u8], pose: [f32; 10]| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[1, 0, 255]);
        body[4..4 + name.len()].copy_from_slice(name);
        for value in pose {
            body.extend(value.to_be_bytes());
        }
        body
    };
    let picture = |name, x, y| {
        let mut body = pane(name, [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 12.0, 16.0]);
        body.extend([255; 16]);
        body.extend([0, 0, 1, 0]);
        for value in [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0] {
            body.extend(value.to_be_bytes());
        }
        body
    };
    let moving = b"Offset\xffPicture01";
    let moving_pose = if srt {
        [20.0, -12.0, 0.0, 0.0, 0.0, -90.0, 0.5, 0.75, 0.0, 0.0]
    } else {
        [6.0, -2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0]
    };
    let root = pane(
        b"Root",
        [40.0, -40.0, 0.0, 0.0, 0.0, 0.0, 2.0, 1.0, 0.0, 0.0],
    );
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", resources),
        (b"mat1", material),
        (b"pan1", root),
        (b"pas1", Vec::new()),
        (b"pan1", pane(moving, moving_pose)),
        (b"pas1", Vec::new()),
        (b"pic1", picture(b"Inside", 0.0, 0.0)),
        (b"pae1", Vec::new()),
        (
            b"pic1",
            picture(if ambiguous { moving } else { b"Sibling" }, 30.0, -28.0),
        ),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(texels);
    window_fixture_archive(&[("motion.brlyt", layout), ("ink.tpl", tpl)])
}

#[test]
fn authored_brlan_pane_alpha_matches_fifo_and_xfb() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const XFB: u32 = 0x5000;
    const DEPTH: f32 = 0.375;
    const BACKGROUND: [u8; 4] = [24, 48, 72, 255];
    let Some(mut fifo) = rig() else { return };
    let texels = [0xff; 128]; // Opaque white RGB565.
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 40.0, 120.0, 64.0, 0.875, BACKGROUND);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (40 << 10))
        .bp(0x4a, 79 | (23 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let mut material = Stream(Vec::new());
    texture(&mut material, 0, TEX0, RGB565);
    material
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0xf3, (6 << 16) | (7 << 19) | 61);
    let picture = |stream: &mut Stream, x: f32, rgba| {
        stream.0.extend([0x80, 0, 4]);
        for ([x, y], st) in [
            ([x, 40.0], [0.0, 0.0]),
            ([x + 24.0, 40.0], [1.0, 0.0]),
            ([x + 24.0, 60.0], [1.0, 1.0]),
            ([x, 60.0], [0.0, 1.0]),
        ] {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend(rgba);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // Curve values clamp to 0 and 255 at the outer frames. At the middle
    // frames 128.25 rounds to 128 and sampled 128.5 rounds to 129.
    // A 203 parent and 172 child yield global alpha 68 and 69. Scaling
    // the authored corner alpha 228 in byte space emits 60 and 61.
    let cases = [(-1.0, 0), (2.0, 60), (3.0, 61), (8.0, 121)];
    let expected: Vec<_> = cases
        .iter()
        .map(|&(_, a)| {
            let mut draws = Stream(Vec::new());
            picture(&mut draws, 48.0, [255, 0, 0, a]);
            picture(&mut draws, 88.0, [0, 255, 0, 179]);
            for stream in [&prefix, &material, &draws, &copy] {
                fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
            }
            let output = fifo.gpu.take_output();
            let (efb, xfb) = capture(&mut fifo, &output);
            let accepted = a >= 61;
            assert_eq!(
                px(&efb, 52, 44),
                if accepted { [255, 0, 0, a] } else { BACKGROUND }
            );
            assert_eq!(
                efb.depth[44 * 640 + 52],
                if accepted { 0x60_0000 } else { 0xe0_0000 }
            );
            assert_eq!(px(&efb, 90, 44), [0, 255, 0, 179]);
            assert_eq!(efb.depth[44 * 640 + 90], 0x60_0000);
            (efb, xfb)
        })
        .collect();

    let fade = [
        [0.0, -4.0, 0.0],
        [2.0, 128.25, 0.0],
        [4.0, 128.75, 0.0],
        [6.0, 280.0, 0.0],
    ];
    let alpha = brlan_rlvc_fixture(&[(b"Fade", &[(16, &fade)])]);
    let packed_clip = window_fixture_archive(&[("fade.brlan", alpha)]);
    let archive = Archive::parse(&packed_clip).unwrap();
    let animation = PictureAnimation::from_u8(&archive, b"fade.brlan").unwrap();
    let overflow = [[0.0, f32::MAX, f32::MAX], [8.0, f32::MAX, 0.0]];
    let bad = brlan_rlvc_fixture(&[(b"Fade", &[(16, &fade)]), (b"Late", &[(16, &overflow)])]);
    let invalid_sample = PictureAnimation::parse(&bad).unwrap();
    let mut bad_track = bad;
    let last_slope = bad_track.len() - 4;
    bad_track[last_slope..].copy_from_slice(&f32::NAN.to_be_bytes());
    assert!(matches!(
        PictureAnimation::parse(&bad_track),
        Err(Error::MalformedAnimation { .. })
    ));

    let bytes = brlan_alpha_layout(&texels);
    let archive = Archive::parse(&bytes).unwrap();
    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let layout = gpu
            .load_rlyt_layout(
                &archive,
                b"alpha.brlyt",
                b"",
                Raster {
                    blend: 0x18,
                    zmode: 0x1f,
                    cull: 0,
                    efb_alpha: true,
                },
            )
            .unwrap();
        let submit = |gpu: &mut GpuPort, animation, frame| {
            gpu.submit_animated_rlyt_layout(
                &layout,
                AnimationFrame { animation, frame },
                EFB,
                EFB,
                DEPTH,
            )
        };
        for ((frame, alpha), (efb, xfb)) in cases.into_iter().zip(&expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            if frame == 3.0 {
                assert_eq!(
                    submit(&mut gpu, &invalid_sample, 4.0),
                    Err(HostPortError::Layout(Error::InvalidAnimationFrame))
                );
            }
            assert_eq!(submit(&mut gpu, &animation, frame), Ok(true));
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let output = gpu.take_output();
            assert_eq!(output.draw_ops, 3);
            assert!(matches!(
                output.cmds.last(),
                Some(Cmd::CopyXfb { addr: XFB, .. })
            ));
            assert_eq!(output.new_textures.len(), usize::from(frame == -1.0));
            assert!(output.evicted.is_empty());
            assert_eq!(output.vertices.len(), 12);
            for vertex in &output.vertices[4..8] {
                assert_eq!(vertex.color[0][3], f32::from(alpha) / 255.0);
            }
            for vertex in &output.vertices[8..12] {
                assert_eq!(vertex.color[0][3], 179.0 / 255.0);
            }
            let (actual, actual_xfb) = capture(&mut host, &output);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frame {frame}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frame {frame}, threaded={threaded}"
            );
            gpu.recycle(output);
        }
    }
}

type RlvcTrack<'a> = (u8, &'a [[f32; 3]]);

fn brlan_rlvc_fixture(entries: &[(&[u8], &[RlvcTrack<'_>])]) -> Vec<u8> {
    let mut block = vec![0, 8, 0, 0, 0, 0, 0, entries.len() as u8];
    block.extend(20u32.to_be_bytes());
    block.resize(12 + entries.len() * 4, 0);
    for (index, &(name, tracks)) in entries.iter().enumerate() {
        let offset = (8 + block.len()) as u32;
        block[12 + index * 4..16 + index * 4].copy_from_slice(&offset.to_be_bytes());
        block.extend(name);
        block.resize(block.len() + 20 - name.len(), 0);
        block.extend([1, 0, 0, 0]); // one category, pane target
        block.extend(28u32.to_be_bytes());
        let info_at = block.len();
        block.extend(b"RLVC");
        block.extend([tracks.len() as u8, 0, 0, 0]);
        block.resize(block.len() + tracks.len() * 4, 0);
        for (i, &(target, keys)) in tracks.iter().enumerate() {
            let at = info_at + 8 + i * 4;
            let offset = (block.len() - info_at) as u32;
            block[at..at + 4].copy_from_slice(&offset.to_be_bytes());
            block.extend([0, target, 2, 0]); // ColorElement target, Hermite
            block.extend((keys.len() as u16).to_be_bytes());
            block.extend([0, 0]);
            block.extend(12u32.to_be_bytes());
            block.extend(keys.iter().flatten().copied().flat_map(f32::to_be_bytes));
        }
    }
    let mut rlan = rlyt_sections([(b"pai1", block)]);
    rlan[..4].copy_from_slice(b"RLAN");
    rlan
}

fn brlan_alpha_layout(texels: &[u8]) -> Vec<u8> {
    let [canvas, mut textures, mut material] = modulate_picture_sections(0);
    textures.truncate(12);
    textures.extend(b"ink.tpl\0");
    let config = material.len() - 8;
    material[config..].copy_from_slice(&[0x76, 0, 61, 0, 0, 0, 0, 0]);
    let pane = |name: &[u8], flags, alpha, x, y| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[flags, 0, alpha]);
        body[4..4 + name.len()].copy_from_slice(name);
        body.extend(
            [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 24.0, 20.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let picture = |name, x, alpha, rgba: [u8; 4]| {
        let mut body = pane(name, 1, alpha, x, -40.0);
        body.extend(rgba.repeat(4));
        body.extend([0, 0, 1, 0]);
        body.extend(
            [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", textures),
        (b"mat1", material),
        (b"pan1", pane(b"Root", 1, 255, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pan1", pane(b"Fixed", 3, 203, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pan1", pane(b"Fade", 3, 240, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pan1", pane(b"Bridge", 1, 64, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pic1", picture(b"Inherited", 48.0, 172, [255, 0, 0, 228])),
        (b"pae1", Vec::new()),
        (b"pae1", Vec::new()),
        (b"pae1", Vec::new()),
        (b"pic1", picture(b"Sibling", 88.0, 255, [0, 255, 0, 179])),
        (b"pan1", pane(b"Late", 1, 255, 0.0, 0.0)),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(texels);
    window_fixture_archive(&[("alpha.brlyt", layout), ("ink.tpl", tpl)])
}

#[test]
fn authored_brlan_picture_color_matches_fifo_and_xfb() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const XFB: u32 = 0x5000;
    const DEPTH: f32 = 0.375;
    const BG: [u8; 4] = [24, 48, 72, 255];
    const SIBLING: [u8; 4] = [0, 255, 0, 179];
    let Some(mut fifo) = rig() else { return };
    let white = [0xff; 128]; // Opaque white RGB565.
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, white.len())
        .unwrap()
        .copy_from_slice(&white);
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 40.0, 120.0, 64.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    texture(&mut material, 0, TEX0, RGB565);
    material
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0xf3, (6 << 16) | (7 << 19) | 64);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (40 << 10))
        .bp(0x4a, 79 | (23 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let quad = |stream: &mut Stream, x: f32, colors| {
        stream.0.extend([0x80, 0, 4]);
        for (([x, y], st), rgba) in [
            ([x, 40.0], [0.0, 0.0]),
            ([x + 24.0, 40.0], [1.0, 0.0]),
            ([x + 24.0, 60.0], [1.0, 1.0]),
            ([x, 60.0], [0.0, 1.0]),
        ]
        .into_iter()
        .zip(colors)
        {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend(rgba);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // GX winding is LT, RT, RB, LB. Corner alpha here already includes the
    // inherited animated pane factor of 128, e.g. midpoint RT = 129*128/255.
    let cases = [
        (
            -1.0,
            [
                [12, 80, 120, 105],
                [180, 30, 60, 0],
                [200, 10, 20, 85],
                [50, 160, 255, 70],
            ],
            BG,
        ),
        (
            2.0,
            [
                [129, 80, 120, 105],
                [180, 30, 60, 64],
                [200, 129, 20, 85],
                [50, 160, 129, 70],
            ],
            [177, 48, 61, 71],
        ),
        (
            8.0,
            [
                [245, 80, 120, 105],
                [180, 30, 60, 128],
                [200, 247, 20, 85],
                [50, 160, 0, 70],
            ],
            [189, 62, 61, 120],
        ),
    ];
    let expected: Vec<_> = cases
        .iter()
        .map(|&(frame, colors, top_right)| {
            let mut draws = Stream(Vec::new());
            quad(&mut draws, 48.0, colors);
            quad(&mut draws, 88.0, [SIBLING; 4]);
            for stream in [&prefix, &material, &draws, &copy] {
                fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
            }
            let output = fifo.gpu.take_output();
            let (efb, xfb) = capture(&mut fifo, &output);
            assert!(
                near(px(&efb, 69, 42), top_right),
                "FIFO top right at frame {frame}: {:?}",
                px(&efb, 69, 42)
            );
            assert_eq!(
                efb.depth[42 * 640 + 69],
                if frame < 0.0 { 0xe0_0000 } else { 0x60_0000 }
            );
            assert_eq!(px(&efb, 90, 44), SIBLING);
            assert_eq!(efb.depth[44 * 640 + 90], 0x60_0000);
            (efb, xfb)
        })
        .collect();

    let fade = [[0.0, 128.0, 0.0]];
    let red = [[0.0, 12.25, 0.0], [4.0, 244.75, 0.0]];
    let top_alpha = [[0.0, -4.0, 0.0], [4.0, 261.0, 0.0]];
    let bottom_blue = [[0.0, 261.0, 0.0], [4.0, -4.0, 0.0]];
    let bottom_green = [[0.0, 10.25, 0.0], [4.0, 246.75, 0.0]];
    let bottom_alpha = [[0.0, 170.0, 0.0]];
    let rgba: [RlvcTrack<'_>; 5] = [
        (0, &red),
        (7, &top_alpha),
        (10, &bottom_blue),
        (13, &bottom_green),
        (15, &bottom_alpha),
    ];
    let tracks: &[(&[u8], &[RlvcTrack<'_>])] = &[(b"Fade", &[(16, &fade)]), (b"Color", &rgba)];
    let clip = brlan_rlvc_fixture(tracks);
    let clip_bytes = window_fixture_archive(&[("color.brlan", clip)]);
    let clip_archive = Archive::parse(&clip_bytes).unwrap();
    let animation = PictureAnimation::from_u8(&clip_archive, b"color.brlan").unwrap();
    let late = [(0, &red[..])];
    let invalid_parameters = [&b"Late"[..], &b"Window"[..]].map(|name| {
        let mut invalid = tracks.to_vec();
        invalid.push((name, &late));
        let clip = PictureAnimation::parse(&brlan_rlvc_fixture(&invalid)).unwrap();
        let mut fixed_name = [0; 16];
        fixed_name[..name.len()].copy_from_slice(name);
        (clip, fixed_name)
    });
    assert!(matches!(
        PictureAnimation::parse(&brlan_rlvc_fixture(&[(b"Color", &[(17, &red)])])),
        Err(Error::UnsupportedAnimation { .. })
    ));
    let bytes = brlan_color_layout(&white);
    let archive = Archive::parse(&bytes).unwrap();
    let raster = Raster {
        blend: 0x18,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let layout = gpu
            .load_rlyt_layout(&archive, b"color.brlyt", b"", raster)
            .unwrap();
        let submit = |gpu: &mut GpuPort, animation, frame| {
            gpu.submit_animated_rlyt_layout(
                &layout,
                AnimationFrame { animation, frame },
                EFB,
                EFB,
                DEPTH,
            )
        };
        for ((frame, colors, _), (efb, xfb)) in cases.into_iter().zip(&expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            if frame == 2.0 {
                for (clip, name) in &invalid_parameters {
                    assert_eq!(
                        submit(&mut gpu, clip, frame),
                        Err(HostPortError::Layout(Error::UnsupportedAnimationPane(
                            *name
                        )))
                    );
                }
            }
            assert_eq!(submit(&mut gpu, &animation, frame), Ok(true));
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let out = gpu.take_output();
            assert_eq!(out.draw_ops, 3);
            assert_eq!(out.vertices.len(), 12);
            assert!(matches!(
                out.cmds.last(),
                Some(Cmd::CopyXfb { addr: XFB, .. })
            ));
            assert_eq!(out.new_textures.len(), usize::from(frame == -1.0));
            assert!(out.evicted.is_empty());
            for (vertex, rgba) in out.vertices[4..]
                .iter()
                .zip(colors.into_iter().chain([SIBLING; 4]))
            {
                assert_eq!(
                    vertex.color[0],
                    rgba.map(|channel| f32::from(channel) / 255.0)
                );
            }
            let (actual, actual_xfb) = capture(&mut host, &out);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frame {frame}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frame {frame}, threaded={threaded}"
            );
            gpu.recycle(out);
        }
    }
}

fn brlan_color_layout(texels: &[u8]) -> Vec<u8> {
    let [canvas, mut textures, mut material] = modulate_picture_sections(0);
    textures.truncate(12);
    textures.extend(b"ink.tpl\0");
    let config = material.len() - 8;
    material[config..].copy_from_slice(&[0x76, 0, 64, 0, 0, 0, 0, 0]);
    let pane = |name: &[u8], flags, alpha, x, y| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[flags, 0, alpha]);
        body[4..4 + name.len()].copy_from_slice(name);
        body.extend(
            [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 24.0, 20.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let picture = |name, x, colors: [[u8; 4]; 4]| {
        let mut body = pane(name, 1, 255, x, -40.0);
        body.extend(colors.into_iter().flatten());
        body.extend([0, 0, 1, 0]);
        body.extend(
            [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let mut window = picture(b"Window", 0.0, [[255; 4]; 4]);
    window[0] = 0; // hidden content-only window
    window.splice(
        68..68,
        [0; 20]
            .into_iter()
            .chain(0x68u32.to_be_bytes())
            .chain(0u32.to_be_bytes()),
    );
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", textures),
        (b"mat1", material),
        (b"pan1", pane(b"Root", 1, 255, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pan1", pane(b"Fade", 3, 232, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        // Resource order is LT, RT, LB, RB.
        (
            b"pic1",
            picture(
                b"Color",
                48.0,
                [
                    [40, 80, 120, 210],
                    [180, 30, 60, 190],
                    [50, 160, 90, 140],
                    [200, 100, 20, 170],
                ],
            ),
        ),
        (b"pae1", Vec::new()),
        (b"pic1", picture(b"Sibling", 88.0, [[0, 255, 0, 179]; 4])),
        (b"pan1", pane(b"Late", 1, 255, 0.0, 0.0)),
        (b"wnd1", window),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(texels);
    window_fixture_archive(&[("color.brlyt", layout), ("ink.tpl", tpl)])
}

const RLTS_MATERIAL_NAME: &[u8; 20] = b"same-prefix-1234\xffInk";

#[test]
fn authored_brlan_material_texture_srt_matches_xf_and_xfb() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x5000;
    const DEPTH: f32 = 0.375;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const BG: [u8; 4] = [24, 48, 72, 255];
    const RED: [u8; 4] = [255, 0, 0, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    const YELLOW: [u8; 4] = [255, 255, 0, 255];
    let Some(mut fifo) = rig() else { return };
    let texels = [
        [0xf8, 0].repeat(16),
        [0x07, 0xe0].repeat(16),
        [0, 0x1f].repeat(16),
        [0xff, 0xe0].repeat(16),
    ]
    .concat();
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 40.0, 120.0, 64.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    texture(&mut material, 0, TEX0, RGB565);
    material
        .bp(0x80, 5) // repeat S and T
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x1018, &[30 << 6])
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (40 << 10))
        .bp(0x4a, 79 | (23 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let quad = |stream: &mut Stream, x: f32, rows: [f32; 8]| {
        stream.xf(120, &rows.map(f32::to_bits));
        stream.0.extend([0x80, 0, 4]);
        for ([x, y], st) in [
            ([x, 40.0], [0.0, 0.0]),
            ([x + 24.0, 40.0], [1.0, 0.0]),
            ([x + 24.0, 60.0], [1.0, 1.0]),
            ([x, 60.0], [0.0, 1.0]),
        ] {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend([255; 4]);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // TexSRT rotates the signed scale about (0.5, 0.5) before translating.
    // Expand the independent XF rows from the authored cardinal angle and
    // the two sparse clips. Decoy retains all five original values.
    let decoy = [0.0, -0.75, 0.0, 1.0, -0.5, 0.0, 0.0, 0.625];
    let cases = [
        (
            -1.0,
            false,
            [0.0, -0.5, 0.0, 0.625, -0.5, 0.0, 0.0, 0.625],
            [RED, GREEN],
        ),
        (
            2.0,
            false,
            [0.0, -0.75, 0.0, 0.875, -0.5, 0.0, 0.0, 0.625],
            [GREEN, GREEN],
        ),
        (
            8.0,
            false,
            [0.0, -1.0, 0.0, 1.125, -0.5, 0.0, 0.0, 0.625],
            [GREEN, RED],
        ),
        (
            0.0,
            true,
            [0.0, -0.75, 0.0, 1.0, -1.5, 0.0, 0.0, 1.0],
            [YELLOW, YELLOW],
        ),
    ];
    let expected: Vec<_> = cases
        .iter()
        .map(|&(_, _, rows, colors)| {
            let mut draws = Stream(Vec::new());
            quad(&mut draws, 48.0, rows);
            quad(&mut draws, 88.0, decoy);
            for stream in [&prefix, &material, &draws, &copy] {
                fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
            }
            let output = fifo.gpu.take_output();
            let (efb, xfb) = capture(&mut fifo, &output);
            assert_eq!(px(&efb, 55, 45), colors[0], "rows {rows:?}");
            assert_eq!(px(&efb, 55, 41), colors[1], "rows {rows:?}");
            assert_eq!(px(&efb, 95, 45), GREEN);
            assert_eq!(efb.depth[45 * 640 + 55], 0x60_0000);
            assert_eq!(efb.depth[45 * 640 + 95], 0x60_0000);
            (efb, xfb)
        })
        .collect();

    let slide = brlan_rlts_clip([(0, -0.125, 0.125), (4, 0.5, 1.0)]);
    let clip_archive = window_fixture_archive(&[("scroll.brlan", slide.clone())]);
    let clips = Archive::parse(&clip_archive).unwrap();
    let animation = PictureAnimation::from_u8(&clips, b"scroll.brlan").unwrap();
    let alternate = brlan_rlts_clip([(1, -0.25, 0.25), (3, -1.5, -0.5)]);
    let alternate = PictureAnimation::parse(&alternate).unwrap();
    for (field, value) in [(84, 1), (85, 2), (86, 1)] {
        let mut invalid = slide.clone();
        invalid[field] = value;
        assert!(matches!(
            PictureAnimation::parse(&invalid),
            Err(Error::UnsupportedAnimation { offset: 84 })
        ));
    }
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let bytes = brlan_rlts_layout(&texels, false, false);
    let archive = Archive::parse(&bytes).unwrap();
    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let layout = gpu
            .load_rlyt_layout(&archive, b"scroll.brlyt", b"", raster)
            .unwrap();
        for ((frame, alt, rows, _), (efb, xfb)) in cases.into_iter().zip(&expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            let sample = AnimationFrame {
                animation: if alt { &alternate } else { &animation },
                frame,
            };
            assert_eq!(
                gpu.submit_animated_rlyt_layout(&layout, sample, EFB, EFB, DEPTH),
                Ok(true)
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let out = gpu.take_output();
            assert_eq!(out.new_textures.len(), usize::from(frame == -1.0));
            assert!(out.evicted.is_empty());
            for (verts, rows) in [(&out.vertices[4..8], rows), (&out.vertices[8..12], decoy)] {
                let [_, ds, _, s, dt, _, _, t] = rows;
                let expected = [
                    [s, t, 1.0],
                    [s, t + dt, 1.0],
                    [s + ds, t + dt, 1.0],
                    [s + ds, t, 1.0],
                ];
                assert!(verts.iter().zip(expected).all(|(v, uv)| v.tex[0] == uv));
            }
            let (actual, actual_xfb) = capture(&mut host, &out);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frame {frame}, alt={alt}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frame {frame}, threaded={threaded}"
            );
            gpu.recycle(out);
        }
        for (duplicate_name, shared_record) in [(true, false), (false, true)] {
            let bytes = brlan_rlts_layout(&texels, duplicate_name, shared_record);
            let archive = Archive::parse(&bytes).unwrap();
            let invalid = gpu
                .load_rlyt_layout(&archive, b"scroll.brlyt", b"", raster)
                .unwrap();
            let uploads = gpu.take_output();
            assert!(uploads.cmds.is_empty());
            gpu.recycle(uploads);
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    &invalid,
                    AnimationFrame {
                        animation: &animation,
                        frame: 2.0
                    },
                    EFB,
                    EFB,
                    DEPTH
                ),
                Err(HostPortError::Layout(Error::AmbiguousAnimationMaterial(
                    *RLTS_MATERIAL_NAME
                )))
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let out = gpu.take_output();
            assert!(matches!(
                out.cmds.as_slice(),
                [Cmd::Draw(_), Cmd::CopyXfb { addr: XFB, .. }]
            ));
            assert!(out.new_textures.is_empty() && out.evicted.is_empty());
            let (actual, _) = capture(&mut host, &out);
            assert_eq!(px(&actual, 55, 45), BG);
            assert_eq!(actual.depth[45 * 640 + 55], 0xe0_0000);
            gpu.recycle(out);
        }
    }
}

fn brlan_rlts_clip(targets: [(u8, f32, f32); 2]) -> Vec<u8> {
    let mut pai = vec![0, 8, 0, 0, 0, 0, 0, 1];
    pai.extend(20u32.to_be_bytes());
    pai.extend(24u32.to_be_bytes());
    pai.extend(RLTS_MATERIAL_NAME);
    pai.extend([1, 1, 0, 0]); // one category, material target
    pai.extend(28u32.to_be_bytes());
    pai.extend(b"RLTS\x02\0\0\0");
    for offset in [16u32, 52] {
        pai.extend(offset.to_be_bytes());
    }
    for (element, from, to) in targets {
        pai.extend([0, element, 2, 0, 0, 2, 0, 0]);
        pai.extend(12u32.to_be_bytes());
        pai.extend(
            [0.0, from, 0.0, 4.0, to, 0.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
    }
    let mut rlan = rlyt_sections([(b"pai1", pai)]);
    rlan[..4].copy_from_slice(b"RLAN");
    rlan
}

fn brlan_rlts_layout(texels: &[u8], duplicate_name: bool, shared_record: bool) -> Vec<u8> {
    let [canvas, mut names, standard] = modulate_picture_sections(1);
    names.truncate(12);
    names.extend(b"ink.tpl\0");
    let mut record = standard[8..].to_vec();
    record[63] |= 0x10; // One authored texture SRT.
    record[67] |= 1; // Repeat T as well as S.
    record[70] = 30; // GX_TEXMTX0, selected by TEX0's matrix generator.
    record.splice(
        68..68,
        [0.125f32, -0.125, 90.0, -0.5, 0.75]
            .into_iter()
            .flat_map(f32::to_be_bytes),
    );
    let mut materials = vec![0, 2, 0, 0];
    materials.extend(20u32.to_be_bytes());
    materials.extend((20 + record.len() as u32).to_be_bytes());
    for name in [
        RLTS_MATERIAL_NAME,
        if duplicate_name {
            RLTS_MATERIAL_NAME
        } else {
            b"same-prefix-1234\xfeInk"
        },
    ] {
        record[..20].copy_from_slice(name);
        materials.extend(&record);
    }
    let pane = |x, y| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[1, 0, 255]);
        body.extend(
            [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 24.0, 20.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let pic = |x, material| {
        let mut body = pane(x, -40.0);
        body.extend([255; 16]);
        body.extend([0, material, 1, 0]);
        body.extend(
            [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", names),
        (b"mat1", materials),
        (b"pan1", pane(0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pic1", pic(48.0, 0)),
        (b"pic1", pic(88.0, u8::from(!shared_record))),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(texels);
    window_fixture_archive(&[("scroll.brlyt", layout), ("ink.tpl", tpl)])
}

#[test]
fn authored_brlan_texture_pattern_preserves_sampler_and_xfb() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{sh, texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x5000;
    const DEPTH: f32 = 0.375;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const BG: [u8; 4] = [24, 48, 72, 255];
    const RED: [u8; 4] = [255, 0, 0, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const YELLOW: [u8; 4] = [255, 255, 0, 255];

    let Some(mut fifo) = rig() else { return };
    let tiles =
        |left: [u8; 2], right: [u8; 2]| [left.repeat(16), right.repeat(16)].concat().repeat(2);
    let base = tiles([0xf8, 0], [0x07, 0xe0]);
    let alternative = tiles([0, 0x1f], [0xff, 0xe0]);
    for (addr, data) in [(TEX0, &base), (TEX1, &alternative)] {
        fifo.mem
            .ram_mut(0x8000_0000 + addr, data.len())
            .unwrap()
            .copy_from_slice(data);
    }
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 40.0, 120.0, 64.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    material
        .xf(
            0xf0,
            &[1.0f32.to_bits(), 0, 0, 0, 0, 1.0f32.to_bits(), 0, 0],
        )
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x1018, &[60 << 6])
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (40 << 10))
        .bp(0x4a, 79 | (23 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let quad = |stream: &mut Stream, x: f32, addr| {
        texture(stream, 0, addr, RGB565);
        stream.bp(0x80, 1); // the RLYT material's nearest/repeat S sampler
        stream.0.extend([0x80, 0, 4]);
        for ([x, y], st) in [
            ([x, 40.0], [0.75, 0.0]),
            ([x + 24.0, 40.0], [1.75, 0.0]),
            ([x + 24.0, 60.0], [1.75, 1.0]),
            ([x, 60.0], [0.75, 1.0]),
        ] {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend([255; 4]);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // The second key snaps inside the SDK's strict 0.001-frame tolerance.
    let cases = [
        (-1.0, false),
        (2.998, false),
        (2.9995, true),
        (3.0, true),
        (8.0, false),
    ];
    let expected: Vec<_> = [false, true]
        .into_iter()
        .map(|alternate| {
            let mut draws = Stream(Vec::new());
            quad(&mut draws, 48.0, if alternate { TEX1 } else { TEX0 });
            quad(&mut draws, 88.0, TEX0);
            for stream in [&prefix, &material, &draws, &copy] {
                fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
            }
            let output = fifo.gpu.take_output();
            let (efb, xfb) = capture(&mut fifo, &output);
            let [left, right] = if alternate {
                [BLUE, YELLOW]
            } else {
                [RED, GREEN]
            };
            assert_eq!(px(&efb, 60, 48), left);
            assert_eq!(px(&efb, 65, 48), left); // nearest, just below the repeating tile seam
            assert_eq!(px(&efb, 68, 48), right);
            assert_eq!(px(&efb, 100, 48), RED);
            assert_eq!(px(&efb, 108, 48), GREEN);
            assert_eq!(efb.depth[48 * 640 + 60], 0x60_0000);
            assert_eq!(efb.depth[48 * 640 + 100], 0x60_0000);
            (efb, xfb)
        })
        .collect();
    let bytes = brlan_rltp_archive(&base, &alternative, false);
    let archive = Archive::parse(&bytes).unwrap();
    let animation = PictureAnimation::from_u8(&archive, b"timg/pattern.brlan").unwrap();
    let clip = archive.file(b"timg/pattern.brlan").unwrap().unwrap();
    // A filename offset into the pointer table or a u16 file index of 257.
    for (field, value) in [(16 + 20 + 3, 0), (clip.len() - 12, 1)] {
        let mut invalid = clip.to_vec();
        invalid[field] = value;
        assert!(matches!(
            PictureAnimation::parse(&invalid),
            Err(Error::MalformedAnimation { offset: 16 })
        ));
    }
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let malformed = brlan_rltp_archive(&base, &alternative, true);
    let malformed = Archive::parse(&malformed).unwrap();

    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        // Reject a valid standalone TPL whose dimensions do not match the
        // base image, after the earlier pattern entry has been checked.
        assert!(matches!(
            gpu.load_rlyt_pattern_layout(
                &malformed,
                b"pattern.brlyt",
                b"timg/pattern.brlan",
                b"",
                raster,
            ),
            Err(HostPortError::Layout(Error::UnsupportedPatternTexture(1)))
        ));
        let output = gpu.take_output();
        assert!(output.new_textures.is_empty() && output.evicted.is_empty());
        gpu.recycle(output);

        let layout = gpu
            .load_rlyt_pattern_layout(
                &archive,
                b"pattern.brlyt",
                b"timg/pattern.brlan",
                b"",
                raster,
            )
            .unwrap();
        for (case, (frame, alternate)) in cases.into_iter().enumerate() {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(
                gpu.submit_rlyt_pattern_layout(&layout, f32::NAN, EFB, EFB, DEPTH),
                Err(HostPortError::Layout(Error::InvalidAnimationFrame))
            );
            assert_eq!(
                gpu.submit_rlyt_pattern_layout(&layout, frame, EFB, EFB, DEPTH),
                Ok(true)
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let output = gpu.take_output();
            let ids: Vec<_> = output
                .new_textures
                .iter()
                .map(|texture| texture.id)
                .collect();
            assert_eq!(ids.as_slice(), if case == 0 { &[1, 2, 3][..] } else { &[] });
            assert!(output.evicted.is_empty());
            let [Cmd::Draw(_), Cmd::Draw(animated), Cmd::Draw(sibling), Cmd::CopyXfb { addr: XFB, .. }] =
                output.cmds.as_slice()
            else {
                panic!("unexpected FIFO, layout, copy order on frame {frame}");
            };
            assert_eq!(
                output.shadings[animated.shading as usize].0[sh::TEX],
                if alternate { 3 } else { 2 }
            );
            assert_eq!(output.shadings[sibling.shading as usize].0[sh::TEX], 1);
            let (actual, actual_xfb) = capture(&mut host, &output);
            let (efb, xfb) = &expected[usize::from(alternate)];
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frame {frame}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frame {frame}, threaded={threaded}"
            );
            gpu.recycle(output);
        }

        let static_layout = gpu
            .load_rlyt_layout(&archive, b"pattern.brlyt", b"", raster)
            .unwrap();
        assert_eq!(
            gpu.submit_animated_rlyt_layout(
                &static_layout,
                AnimationFrame {
                    animation: &animation,
                    frame: 3.0
                },
                EFB,
                EFB,
                DEPTH,
            ),
            Err(HostPortError::Layout(Error::UnboundAnimationPattern))
        );
        let output = gpu.take_output();
        gpu.recycle(output);

        gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        assert_eq!(
            gpu.submit_rlyt_pattern_layout(&layout, 3.0, EFB, EFB, DEPTH),
            Ok(true)
        );
        gpu.feed(&copy.0, &host.mem, &mut Vec::new());
        drop(layout);
        let output = gpu.take_output();
        assert!(gpu.take_output().evicted.is_empty());
        let (actual, actual_xfb) = capture(&mut host, &output);
        let (efb, xfb) = &expected[1];
        assert!(
            actual.color == efb.color && actual.depth == efb.depth && actual_xfb.rgba == xfb.rgba
        );
        gpu.recycle(output);
        let mut evicted = gpu.take_output().evicted;
        evicted.sort_unstable();
        assert_eq!(evicted, [1, 2, 3]);
    }
}

fn brlan_rltp_archive(base: &[u8], alternative: &[u8], malformed: bool) -> Vec<u8> {
    let [canvas, mut names, standard] = modulate_picture_sections(1);
    names.truncate(12);
    names.extend(b"ink.tpl\0");
    let mut record = standard[8..].to_vec();
    let mut materials = vec![0, 2, 0, 0];
    materials.extend(20u32.to_be_bytes());
    materials.extend((20 + record.len() as u32).to_be_bytes());
    for name in [RLTS_MATERIAL_NAME, b"same-prefix-1234\xfeInk"] {
        record[..20].copy_from_slice(name);
        materials.extend(&record);
    }
    let pane = |x| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[1, 0, 255]);
        body.extend(
            [x, -40.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 24.0, 20.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let pic = |x, material| {
        let mut body = pane(x);
        body.extend([255; 16]);
        body.extend([0, material, 1, 0]);
        body.extend(
            [0.75f32, 0.0, 1.75, 0.0, 0.75, 1.0, 1.75, 1.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let mut root = pane(0.0);
    root[32..36].fill(0);
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", names),
        (b"mat1", materials),
        (b"pan1", root),
        (b"pas1", Vec::new()),
        (b"pic1", pic(48.0, 0)),
        (b"pic1", pic(88.0, 1)),
        (b"pae1", Vec::new()),
    ]);
    let mut pai = vec![0, 8, 0, 0, 0, 2, 0, 1];
    let names = b"first.tpl\0second.tpl\0";
    let table = (20 + 8 + names.len() as u32).next_multiple_of(4);
    pai.extend(table.to_be_bytes());
    pai.extend(8u32.to_be_bytes());
    pai.extend(18u32.to_be_bytes());
    pai.extend(names);
    pai.resize(table as usize - 8, 0);
    pai.extend((table + 4).to_be_bytes());
    pai.extend(RLTS_MATERIAL_NAME);
    pai.extend([1, 1, 0, 0]); // one category, material target
    pai.extend(28u32.to_be_bytes());
    pai.extend(b"RLTP\x01\0\0\0");
    pai.extend(12u32.to_be_bytes());
    pai.extend([0, 0, 1, 0, 0, 3, 0, 0]); // map 0, element 0, three u16 step keys
    pai.extend(12u32.to_be_bytes());
    for (frame, index) in [(0.0f32, 0u16), (3.0, 1), (6.0, 0)] {
        pai.extend(frame.to_be_bytes());
        pai.extend(index.to_be_bytes());
        pai.extend([0, 0]);
    }
    let mut clip = rlyt_sections([(b"pai1", pai)]);
    clip[..4].copy_from_slice(b"RLAN");
    let tpl = |texels: &[u8]| {
        let mut tpl = vec![0; 64];
        tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
        tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
        // Clamp and linear in TPL, deliberately unlike the RLYT sampler.
        tpl[43] = 1;
        tpl[47] = 1;
        tpl.extend(texels);
        tpl
    };
    let mut replacement = tpl(alternative);
    if malformed {
        replacement[21] = 4;
    }
    window_fixture_archive(&[
        ("pattern.brlyt", layout),
        ("pattern.brlan", clip),
        ("ink.tpl", tpl(base)),
        ("first.tpl", tpl(base)),
        ("second.tpl", replacement),
    ])
}

#[test]
fn authored_brlan_material_color_matches_fifo_and_xfb() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{sh, texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x5000;
    const DEPTH: f32 = 0.375;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const BG: [u8; 4] = [24, 48, 72, 255];
    const SIBLING: [u8; 4] = [126, 148, 222, 110];
    const SIBLING_C1: u32 = 0x0b_1006;
    const SIBLING_BG: u32 = 0x7f_4016; // G=-12, B=22.
    let Some(mut fifo) = rig() else { return };
    let texels = [[0xff, 0xff].repeat(16), [0x07, 0xff].repeat(16)]
        .concat()
        .repeat(2);
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 40.0, 120.0, 64.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    texture(&mut material, 0, TEX0, RGB565);
    material
        .xf(
            0xf0,
            &[1.0f32.to_bits(), 0, 0, 0, 0, 1.0f32.to_bits(), 0, 0],
        )
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x1018, &[60 << 6])
        .xf(0x100e, &[0])
        .xf(0x1010, &[0])
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8a4) // texture times MAT RGB plus signed C1
        .bp(0xc1, 0x8_f2f0) // texture times MAT alpha
        .bp(0xf3, 0x3e_0030) // alpha >= 48 AND always
        .bp(0x41, 0xf4b8); // color/alpha writes, blend disabled
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (40 << 10))
        .bp(0x4a, 79 | (23 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let quad = |stream: &mut Stream, x: f32, mat: [u8; 4], [ra, bg]: [u32; 2]| {
        stream
            .xf(0x100c, &[u32::from_be_bytes(mat)])
            .bp(0xe4, ra)
            .bp(0xe5, bg);
        stream.0.extend([0x80, 0, 4]);
        for ([x, y], st) in [
            ([x, 40.0], [0.0f32, 0.0]),
            ([x + 24.0, 40.0], [1.0, 0.0]),
            ([x + 24.0, 60.0], [1.0, 1.0]),
            ([x, 60.0], [0.0, 1.0]),
        ] {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend([255; 4]);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // MAT alpha samples to 0, 148, 255, then parent opacity 128 yields
    // 0, 74, 128. Signed C1.R samples to -96, -39, +16, and C1.G to
    // -12, +4, +21. The sparse tracks leave MAT.G/B and C1.B/A authored.
    let cases = [
        (
            -1.0,
            [100, 142, 184, 0],
            [0x0b_17a0, 0x7f_4016],
            BG,
            BG,
            0xe0_0000,
        ),
        (
            2.0,
            [122, 142, 184, 74],
            [0x0b_17d9, 0x00_4016],
            [83, 146, 206, 74],
            [0, 146, 206, 74],
            0x60_0000,
        ),
        (
            8.0,
            [144, 142, 184, 128],
            [0x0b_1010, 0x01_5016],
            [160, 163, 206, 128],
            [16, 163, 206, 128],
            0x60_0000,
        ),
    ];
    let expected: Vec<_> = cases
        .iter()
        .map(|&(_, rgba, c1, left, right, depth)| {
            let mut draws = Stream(Vec::new());
            quad(&mut draws, 48.0, rgba, c1);
            quad(
                &mut draws,
                88.0,
                [120, 160, 200, 110],
                [SIBLING_C1, SIBLING_BG],
            );
            for stream in [&prefix, &material, &draws, &copy] {
                fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
            }
            let output = fifo.gpu.take_output();
            let (efb, xfb) = capture(&mut fifo, &output);
            assert_eq!(px(&efb, 54, 48), left);
            assert_eq!(px(&efb, 68, 48), right);
            assert_eq!(px(&efb, 94, 48), SIBLING);
            assert_eq!(efb.depth[48 * 640 + 54], depth);
            assert_eq!(efb.depth[48 * 640 + 94], 0x60_0000);
            (efb, xfb)
        })
        .collect();

    let clip = |signed_element, final_red| {
        brlan_rlmc_clip(&[
            (0, 100.0, 144.0),
            (3, -4.5, 300.5),
            (signed_element, -96.75, final_red),
            (9, -12.5, 20.5),
        ])
    };
    let animation = PictureAnimation::parse(&clip(8, 16.25)).unwrap();
    let out_of_range = PictureAnimation::parse(&clip(8, -2048.0)).unwrap();
    assert!(matches!(
        PictureAnimation::parse(&clip(7, 16.25)),
        Err(Error::UnsupportedAnimation { .. })
    ));
    let raster = Raster {
        blend: 0x18,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let bytes = brlan_rlmc_archive(&texels, false, false);
    let archive = Archive::parse(&bytes).unwrap();
    let ambiguous = brlan_rlmc_archive(&texels, true, false);
    let ambiguous = Archive::parse(&ambiguous).unwrap();
    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let layout = gpu
            .load_rlyt_layout(&archive, b"tint.brlyt", b"", raster)
            .unwrap();
        for ((frame, rgba, c1, _, _, _), (efb, xfb)) in cases.into_iter().zip(&expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    &layout,
                    AnimationFrame {
                        animation: &animation,
                        frame
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Ok(true)
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let output = gpu.take_output();
            assert_eq!(output.new_textures.len(), usize::from(frame == -1.0));
            let [Cmd::Draw(_), Cmd::Draw(target), Cmd::Draw(decoy), Cmd::CopyXfb { addr: XFB, .. }] =
                output.cmds.as_slice()
            else {
                panic!("unexpected FIFO, layout and copy order");
            };
            for (draw, c1) in [(target, c1), (decoy, [SIBLING_C1, SIBLING_BG])] {
                let words = &output.shadings[draw.shading as usize].0;
                assert_eq!(words[sh::TEX], 1);
                assert_eq!(words[sh::TEV_COLOR + 4..sh::TEV_COLOR + 6], c1);
            }
            // Pin inherited MAT alpha at the vertex boundary as well as in the EFB.
            for (vertices, alpha) in [
                (&output.vertices[4..8], rgba[3]),
                (&output.vertices[8..12], 110),
            ] {
                assert!(vertices
                    .iter()
                    .all(|v| v.color[0][3] == f32::from(alpha) / 255.0));
            }
            let (actual, actual_xfb) = capture(&mut host, &output);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frame {frame}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frame {frame}, threaded={threaded}"
            );
            gpu.recycle(output);
        }
        let duplicate = gpu
            .load_rlyt_layout(&ambiguous, b"tint.brlyt", b"", raster)
            .unwrap();
        let uploads = gpu.take_output();
        assert!(uploads.cmds.is_empty());
        gpu.recycle(uploads);
        gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        for (layout, animation, error) in [
            (
                &duplicate,
                &animation,
                Error::AmbiguousAnimationMaterial(*RLTS_MATERIAL_NAME),
            ),
            (&layout, &out_of_range, Error::InvalidAnimationFrame),
        ] {
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    layout,
                    AnimationFrame {
                        animation,
                        frame: 8.0
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Err(HostPortError::Layout(error))
            );
        }
        gpu.feed(&copy.0, &host.mem, &mut Vec::new());
        let output = gpu.take_output();
        assert!(output.new_textures.is_empty() && output.evicted.is_empty());
        assert!(matches!(
            output.cmds.as_slice(),
            [Cmd::Draw(_), Cmd::CopyXfb { addr: XFB, .. }]
        ));
        let (actual, _) = capture(&mut host, &output);
        assert_eq!(px(&actual, 54, 48), BG);
        assert_eq!(px(&actual, 94, 48), BG);
        assert_eq!(actual.depth[48 * 640 + 94], 0xe0_0000);
        gpu.recycle(output);
    }
}

fn brlan_rlmc_clip(tracks: &[(u8, f32, f32)]) -> Vec<u8> {
    let mut pai = vec![0, 8, 0, 0, 0, 0, 0, 1];
    pai.extend(20u32.to_be_bytes());
    pai.extend(24u32.to_be_bytes());
    pai.extend(RLTS_MATERIAL_NAME);
    pai.extend([1, 1, 0, 0]);
    pai.extend(28u32.to_be_bytes());
    pai.extend(b"RLMC");
    pai.extend([tracks.len() as u8, 0, 0, 0]);
    for i in 0..tracks.len() as u32 {
        // Header and offset table, then one 12-byte target header and two
        // 12-byte Hermite keys per target.
        let offset = 8 + tracks.len() as u32 * 4 + i * 36;
        pai.extend(offset.to_be_bytes());
    }
    for &(element, from, to) in tracks {
        pai.extend([0, element, 2, 0, 0, 2, 0, 0]);
        pai.extend(12u32.to_be_bytes());
        pai.extend(
            [0.0, from, 0.0, 4.0, to, 0.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
    }
    let mut clip = rlyt_sections([(b"pai1", pai)]);
    clip[..4].copy_from_slice(b"RLAN");
    clip
}

fn brlan_rlmc_archive(texels: &[u8], duplicate_name: bool, konst: bool) -> Vec<u8> {
    let [canvas, mut names, standard] = modulate_picture_sections(0);
    names.truncate(12);
    names.extend(b"ink.tpl\0");
    let mut record = standard[8..].to_vec();
    record[60] |= 8; // Explicit MAT color.
    record[72..76].fill(0); // Unlit RGB and alpha both come from MAT.
    record.splice(76..76, [0; 4]); // MAT RGBA8 follows the channel control.
    record[89] = 0x4a; // Consumes signed C1 as the TEV D input.
    if konst {
        record[44..60].copy_from_slice(&[
            10, 20, 30, 40, 50, 60, 70, 80, 96, 150, 90, 110, 130, 90, 160, 180,
        ]);
        record[89] = 0x4e; // RGB factor is K2, with the same signed C1 addend.
        record[91] = 0x71;
        record[93] = 0x76; // Alpha factor is K3.G.
        record[95] = 0xb9;
    }
    let tail = record.len() - 8;
    record[tail..].copy_from_slice(&[0x76, 0, 48, 0, 0, 4, 5, 15]); // Alpha >=48, no blend.
    let mut materials = vec![0, 2, 0, 0];
    materials.extend(20u32.to_be_bytes());
    materials.extend((20 + record.len() as u32).to_be_bytes());
    for (name, rgba, c1r) in [
        (RLTS_MATERIAL_NAME, [100, 142, 184, 220], 4i16),
        (
            if duplicate_name {
                RLTS_MATERIAL_NAME
            } else {
                b"same-prefix-1234\xfeInk"
            },
            [120, 160, 200, 220],
            6,
        ),
    ] {
        record[..20].copy_from_slice(name);
        record[28..36].copy_from_slice(
            &[c1r, -12, 22, 177]
                .into_iter()
                .flat_map(i16::to_be_bytes)
                .collect::<Vec<_>>(),
        );
        record[76..80].copy_from_slice(&rgba);
        materials.extend(&record);
    }
    let pane = |flags, alpha, x, y| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[flags, 0, alpha]);
        body.extend(
            [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 24.0, 20.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let pic = |x, material| {
        let mut body = pane(1, 255, x, -40.0);
        body.extend([255; 16]);
        body.extend([0, material, 1, 0]);
        body.extend(
            [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        body
    };
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", names),
        (b"mat1", materials),
        (b"pan1", pane(3, 128, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pic1", pic(48.0, 0)),
        (b"pic1", pic(88.0, 1)),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(texels);
    window_fixture_archive(&[("tint.brlyt", layout), ("ink.tpl", tpl)])
}

#[test]
fn authored_brlan_material_konst_matches_fifo_and_xfb() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{sh, texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x5000;
    const DEPTH: f32 = 0.375;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const BG: [u8; 4] = [24, 48, 72, 255];
    const SIBLING: [u8; 4] = [102, 138, 112, 90];
    const C1_BG: u32 = 0x7f_4016;
    const SIBLING_C1: u32 = 0x0b_1006;
    const AUTHORED_K: [u32; 8] = [
        0x82_800a, 0x81_401e, 0x85_0032, 0x83_c046, 0x86_e060, 0x89_605a, 0x8b_4082, 0x85_a0a0,
    ];

    let Some(mut fifo) = rig() else { return };
    let texels = [[0xff, 0xff].repeat(16), [0x07, 0xff].repeat(16)]
        .concat()
        .repeat(2);
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 40.0, 120.0, 64.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    texture(&mut material, 0, TEX0, RGB565);
    material
        .xf(
            0xf0,
            &[1.0f32.to_bits(), 0, 0, 0, 0, 1.0f32.to_bits(), 0, 0],
        )
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x1018, &[60 << 6])
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8e4)
        .bp(0xc1, 0x8_f370) // TEX * K2 + C1, TEX alpha * K3.G
        .bp(0xf6, 0x2ee4)
        .bp(0xf3, 0x3e_0030)
        .bp(0x41, 0xf4b8);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (40 << 10))
        .bp(0x4a, 79 | (23 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let quad = |stream: &mut Stream, x: f32, ra, k: [u32; 8]| {
        // E4/E5 also carry K2. Type bit 23 selects the other BP bank.
        stream.bp(0xe4, ra).bp(0xe5, C1_BG);
        for (reg, word) in (0xe0..=0xe7).zip(k) {
            stream.bp(reg, word);
        }
        stream.0.extend([0x80, 0, 4]);
        for ([x, y], st) in [
            ([x, 40.0], [0.0f32, 0.0]),
            ([x + 24.0, 40.0], [1.0, 0.0]),
            ([x + 24.0, 60.0], [1.0, 1.0]),
            ([x, 60.0], [0.0, 1.0]),
        ] {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend([255; 4]);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // With zero tangents at frames 0 and 4, frame 2 is the exact halfway
    // sample. K2.B becomes 0, 136, 255 and K3.G becomes 0, 94, 190.
    let cases = [
        (-1.0, 0x0b_17e0, [0x89_6000, 0x80_00a0], BG, BG, 0xe0_0000),
        (
            2.0,
            0x0b_17e8,
            [0x89_6088, 0x85_e0a0],
            [72, 138, 158, 94],
            [0, 138, 158, 94],
            0x60_0000,
        ),
        (
            8.0,
            0x0b_17f0,
            [0x89_60ff, 0x8b_e0a0],
            [80, 138, 255, 190],
            [0, 138, 255, 190],
            0x60_0000,
        ),
    ];
    let expected: Vec<_> = cases
        .iter()
        .map(|&(_, ra, [k2_bg, k3_bg], left, right, depth)| {
            let mut k = AUTHORED_K;
            k[5] = k2_bg;
            k[7] = k3_bg;
            let mut draws = Stream(Vec::new());
            quad(&mut draws, 48.0, ra, k);
            quad(&mut draws, 88.0, SIBLING_C1, AUTHORED_K);
            for stream in [&prefix, &material, &draws, &copy] {
                fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
            }
            let output = fifo.gpu.take_output();
            let (efb, xfb) = capture(&mut fifo, &output);
            assert_eq!(px(&efb, 54, 48), left);
            assert_eq!(px(&efb, 68, 48), right);
            assert_eq!(px(&efb, 94, 48), SIBLING);
            assert_eq!(efb.depth[48 * 640 + 54], depth);
            assert_eq!(efb.depth[48 * 640 + 94], 0x60_0000);
            (k, efb, xfb)
        })
        .collect();

    let clip = |alpha_element| {
        brlan_rlmc_clip(&[
            (8, -32.5, -16.5),
            (26, -8.75, 280.25),
            (alpha_element, -2.25, 190.25),
        ])
    };
    let animation = PictureAnimation::parse(&clip(29)).unwrap();
    let inactive = [27, 31].map(|element| PictureAnimation::parse(&clip(element)).unwrap());
    for malformed in [26, 32] {
        assert!(matches!(
            PictureAnimation::parse(&clip(malformed)),
            Err(Error::UnsupportedAnimation { .. })
        ));
    }
    let raster = Raster {
        blend: 0x18,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let bytes = brlan_rlmc_archive(&texels, false, true);
    let archive = Archive::parse(&bytes).unwrap();
    let static_bytes = brlan_rlmc_archive(&texels, false, false);
    let without_konst = Archive::parse(&static_bytes).unwrap();

    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let layout = gpu
            .load_rlyt_layout(&archive, b"tint.brlyt", b"", raster)
            .unwrap();
        for ((frame, ra, _, _, _, _), (k, efb, xfb)) in cases.into_iter().zip(&expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    &layout,
                    AnimationFrame {
                        animation: &animation,
                        frame
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Ok(true)
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let output = gpu.take_output();
            assert_eq!(output.new_textures.len(), usize::from(frame == -1.0));
            let [Cmd::Draw(_), Cmd::Draw(target), Cmd::Draw(decoy), Cmd::CopyXfb { addr: XFB, .. }] =
                output.cmds.as_slice()
            else {
                panic!("unexpected FIFO, layout and copy order");
            };
            for (draw, ra, k) in [(target, ra, k), (decoy, SIBLING_C1, &AUTHORED_K)] {
                let words = &output.shadings[draw.shading as usize].0;
                assert_eq!(words[sh::TEX], 1);
                assert_eq!(words[sh::KSEL], 0x2ee4);
                assert_eq!(words[sh::TEV_COLOR + 4..sh::TEV_COLOR + 6], [ra, C1_BG]);
                assert_eq!(&words[sh::TEV_KONST..sh::TEV_KONST + 8], k);
            }
            let (actual, actual_xfb) = capture(&mut host, &output);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frame {frame}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frame {frame}, threaded={threaded}"
            );
            gpu.recycle(output);
        }

        let no_k = gpu
            .load_rlyt_layout(&without_konst, b"tint.brlyt", b"", raster)
            .unwrap();
        let uploads = gpu.take_output();
        assert!(uploads.cmds.is_empty());
        gpu.recycle(uploads);
        gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        for (layout, animation) in [
            (&layout, &inactive[0]),
            (&layout, &inactive[1]),
            (&no_k, &animation),
        ] {
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    layout,
                    AnimationFrame {
                        animation,
                        frame: 8.0
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Err(HostPortError::Layout(Error::UnsupportedAnimationMaterial(
                    *RLTS_MATERIAL_NAME
                )))
            );
        }
        gpu.feed(&copy.0, &host.mem, &mut Vec::new());
        let output = gpu.take_output();
        assert!(output.new_textures.is_empty() && output.evicted.is_empty());
        assert!(matches!(
            output.cmds.as_slice(),
            [Cmd::Draw(_), Cmd::CopyXfb { addr: XFB, .. }]
        ));
        let (actual, _) = capture(&mut host, &output);
        assert_eq!(px(&actual, 54, 48), BG);
        assert_eq!(px(&actual, 94, 48), BG);
        assert_eq!(actual.depth[48 * 640 + 94], 0xe0_0000);
        gpu.recycle(output);
    }
}

fn check_model_archive_texture(format: u32, authored_sampler: bool) {
    use gx::brres::Archive as Brres;
    use gx::texture::{self as formats, C14X2, C4, C8, I8};
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd};

    let Some(mut fifo) = rig() else { return };
    let colors = [0xfc, 0, 0x80, 0x1f]; // RGB5A3 opaque red, opaque blue
    let indexed = formats::is_paletted(format);
    let pixels = match format {
        I8 if authored_sampler => [64, 64, 224, 224, 64, 64, 224, 224].repeat(8),
        C4 if authored_sampler => [0x00, 0x11, 0x00, 0x11].repeat(8),
        I8 => [64, 64, 224, 224, 224, 224, 224, 224].repeat(8),
        C4 => [0x00, 0x11, 0x11, 0x11].repeat(8),
        C8 => [0, 0, 1, 1, 1, 1, 1, 1].repeat(8),
        C14X2 => {
            let left = [0x80, 0, 0x40, 0, 0xc0, 1, 0x80, 1].repeat(4);
            let right = [0xc0, 1].repeat(16);
            [left, right].concat().repeat(2)
        }
        _ => panic!("unexpected fixture format {format}"),
    };
    let (mut left, mut right) = if indexed {
        ([255, 0, 0, 255], [0, 0, 255, 255])
    } else {
        ([64, 64, 64, 255], [224, 224, 224, 255])
    };
    if authored_sampler {
        std::mem::swap(&mut left, &mut right);
    }
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, pixels.len())
        .unwrap()
        .copy_from_slice(&pixels);
    let mut stream = setup();
    texture(&mut stream, 0, TEX0, format);
    if indexed {
        let tlut = fifo.mem.ram_mut(0x8000_0000 + TEX1, 32).unwrap();
        tlut[..4].copy_from_slice(&colors);
        stream.bp(0x64, TEX1 >> 5).bp(0x65, 0x100 | (1 << 10));
        stream.bp(0x98, 0x100 | (2 << 10));
    }
    texgen(&mut stream);
    stream.bp(0x80, if authored_sampler { 0x102 } else { 1 });
    stream.bp(0x00, 0x11).bp(0x28, 0x40).bp(0xc0, 0x8_fff8);
    stream.bp(0x40, 0x1f);
    stream.0.extend([0x90, 0, 3]);
    for point in [
        [64.0f32, 64.0, 0.25],
        [96.0, 64.0, 0.50],
        [64.0, 96.0, 0.75],
    ] {
        for value in point {
            stream.0.extend(value.to_be_bytes());
        }
        stream.0.extend([255; 4]);
    }
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(draw)] = reference.cmds.as_slice() else {
        panic!("expected one FIFO triangle");
    };
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();
    assert_eq!(px(&expected, 68, 68), left);
    assert_eq!(px(&expected, 80, 68), right);
    assert_eq!(px(&expected, 96, 64), [0, 0, 0, 255]);
    assert_eq!(expected.depth[64 * 640 + 96], 0xff_ffff);
    let delta = expected.depth[68 * 640 + 80] - expected.depth[68 * 640 + 68];
    assert!(
        delta.abs_diff(0x18_0000) <= 1,
        "unexpected depth gradient: {delta:#x}"
    );

    let bytes = model_archive(&pixels, format, &colors, false);
    let archive = U8::parse(&bytes).unwrap();
    let packed = archive.file(b"shapes.brres").unwrap().unwrap();
    let archive = Brres::parse(packed).unwrap();
    assert!(archive.rigid_model(b"fin-\xef\xbf\xbd").unwrap().is_none());
    let model = archive.rigid_model(b"fin-\xff").unwrap().unwrap();
    assert_eq!(model.object_count(), 1);
    let mesh = model.mesh(0).unwrap();
    assert_eq!(mesh.bind_matrix(), 0);
    let transform = brres_transform(0.0, 0.0);
    assert!(archive
        .upload_tex0(b"ink-\xef\xbf\xbd", &mut fifo.gpu)
        .unwrap()
        .is_none());
    let mut shading = reference.shadings[draw.shading as usize];
    if authored_sampler {
        assert!(archive
            .upload_mdl0_sampler(b"fin-\xff", b"coat-\xef\xbf\xbd", &mut fifo.gpu)
            .unwrap()
            .is_none());
        // The authored path must restore all four binding words independently.
        for field in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
            shading.0[field] = 0;
        }
        let material_targets = BRRES_MATERIAL_DIR + 32;
        let selected_name = u32::from_be_bytes(
            packed[material_targets + 16..material_targets + 20]
                .try_into()
                .unwrap(),
        );
        for (at, value) in [
            (material_targets, selected_name), // duplicate dictionary key
            (BRRES_DECOY_MATERIAL_AT, 0x5e4),  // record overlaps slot 1
            (BRRES_MATERIAL_AT + 0x0c, 0),
            (BRRES_MATERIAL_AT + 0x30, 0x410),
            (BRRES_MATERIAL_AT + 0x3c, 0x470),
            (BRRES_MATERIAL_AT + 0x418 + 0x20, 2),
            (BRRES_MATERIAL_AT + 0x418 + 4, u32::MAX),
        ] {
            let mut invalid = packed.to_vec();
            set_archive_words(&mut invalid, at, &[value]);
            let bad = Brres::parse(&invalid).unwrap();
            assert!(bad
                .upload_mdl0_sampler(b"fin-\xff", b"coat-\xfd", &mut fifo.gpu)
                .is_err());
            let output = fifo.gpu.take_output();
            assert!(output.new_textures.is_empty() && output.evicted.is_empty());
        }
        let material = archive
            .upload_mdl0_sampler(b"fin-\xff", b"coat-\xfd", &mut fifo.gpu)
            .unwrap()
            .unwrap();
        material.bind(&mut shading);
        let id = shading.0[sh::TEX];
        assert_eq!(id, reference.new_textures[0].id + 1);
        assert_eq!(shading.0[sh::SAMPLER], 0x102);
        let mut native = fifo.gpu.take_output();
        assert_eq!(native.new_textures.len(), 1);
        mesh.append_to(&mut native, &transform, shading, draw.raster, draw.scissor)
            .unwrap();
        let mut host = check_brres_render(native, expected);
        material.release(&mut fifo.gpu);
        let released = fifo.gpu.take_output();
        assert_eq!(released.evicted, [id]);
        host.r.evict(&released.evicted);
        return;
    }
    let tex = if indexed {
        assert_eq!(
            archive
                .upload_indexed_tex0(b"ink-\xfe", b"ink-\xef\xbf\xbd", &mut fifo.gpu)
                .err(),
            Some(gx::brres::Error::MissingPalette)
        );
        archive.upload_indexed_tex0(b"ink-\xfe", b"dye-\xff", &mut fifo.gpu)
    } else {
        archive.upload_tex0(b"ink-\xfe", &mut fifo.gpu)
    }
    .unwrap()
    .unwrap();
    let binding = tex.binding();
    assert_eq!((binding.width, binding.height), (8, 8));
    assert_ne!(binding.id, reference.new_textures[0].id);
    shading.0[sh::TEX] = binding.id;
    let mut native = fifo.gpu.take_output();
    mesh.append_to(&mut native, &transform, shading, draw.raster, draw.scissor)
        .unwrap();
    let mut host = check_brres_render(native, expected);
    tex.release(&mut fifo.gpu);
    let released = fifo.gpu.take_output();
    assert_eq!(released.evicted, [binding.id]);
    host.r.evict(&released.evicted);
}

#[test]
fn authored_mdl0_mips_match_fifo_level_selection() {
    use gx::brres::{Archive as Brres, Error};
    use gx::texture::{C14X2, C4, C8, RGB565};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd};

    const MIN_FILTER_AT: usize = BRRES_MATERIAL_AT + 0x418 + 0x20;
    const LOD_BIAS_AT: usize = MIN_FILTER_AT + 8;
    for (format, bias, fifo_bias, sampled_levels) in [
        (RGB565, 0.0f32, 0, [0, 1, 2]),
        (C4, 0.0, 0, [0, 1, 2]),
        (C8, 0.0, 0, [0, 1, 2]),
        (C14X2, 0.0, 0, [0, 1, 2]),
        (RGB565, 1.75, 0x7000, [1, 2, 2]),
        (C4, -1.75, 0x19000, [0, 0, 0]),
    ] {
        let Some(mut fifo) = rig() else { return };
        let mut palette = vec![0xfc, 0, 0x80, 0x1f]; // opaque red and opaque blue
        let red = [255, 0, 0, 255];
        let green = [0, 255, 0, 255];
        let blue = [0, 0, 255, 255];
        let (pixels, level_colors) = match format {
            RGB565 => (
                [
                    [0xf8, 0].repeat(64 * 64),
                    [0x07, 0xe0].repeat(32 * 32),
                    [0, 0x1f].repeat(16 * 16),
                ]
                .concat(),
                [red, green, blue],
            ),
            C4 => (
                [vec![0; 2048], vec![0x11; 512], vec![0; 128]].concat(),
                [red, blue, red],
            ),
            C8 => (
                [vec![0; 4096], vec![1; 1024], vec![0; 256]].concat(),
                [red, blue, red],
            ),
            C14X2 => {
                palette.resize(0x400, 0);
                palette[0x200..0x206].copy_from_slice(&[0xfc, 0, 0x83, 0xe0, 0x80, 0x1f]);
                (
                    [
                        [1, 0].repeat(64 * 64),
                        [1, 1].repeat(32 * 32),
                        [1, 2].repeat(16 * 16),
                    ]
                    .concat(),
                    [red, green, blue],
                )
            }
            _ => unreachable!(),
        };
        const RAM_IMAGE: u32 = 0x4000;
        fifo.mem
            .ram_mut(0x8000_0000 + RAM_IMAGE, pixels.len())
            .unwrap()
            .copy_from_slice(&pixels);
        let mut stream = setup();
        stream
            .cp(0x60, 1)
            .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22))
            .xf(0x103f, &[1])
            .xf(0x1040, &[5 << 7]); // pass direct ST through identity
        stream
            .bp(0x80, 0x122 | fifo_bias) // mirrored S, nearest texel and nearest mip
            .bp(0x84, 0x2000) // maximum LOD 2.0
            .bp(0x88, 63 | (63 << 10) | (format << 20))
            .bp(0x94, RAM_IMAGE >> 5)
            .bp(0x30, 63)
            .bp(0x31, 63)
            .bp(0x00, 0x11)
            .bp(0x28, 0x40)
            .bp(0xc0, 0x8_fff8)
            .bp(0x40, 0x1f);
        if format != RGB565 {
            fifo.mem
                .ram_mut(0x8000_0000 + TEX1, palette.len())
                .unwrap()
                .copy_from_slice(&palette);
            let blocks = palette.len().div_ceil(32) as u32;
            stream.bp(0x64, TEX1 >> 5).bp(0x65, 0x100 | (blocks << 10));
            stream.bp(0x98, 0x100 | (2 << 10));
        }

        // Rig renders at 2x. Covering 32 texels per axis makes the three
        // triangles' LODs -1, 1, and 2 before bias and nearest-level selection.
        let placements = [(64.0f32, 32.0f32), (112.0, 8.0), (144.0, 4.0)];
        for (x, span) in placements {
            stream.0.extend([0x90, 0, 3]);
            for ([x, y, z], uv) in [
                ([x, 64.0, 0.25], [1.0f32, 1.0]),
                ([x + span, 64.0, 0.50], [1.5, 1.0]),
                ([x, 64.0 + span, 0.75], [1.0, 1.5]),
            ] {
                for value in [x, y, z] {
                    stream.0.extend(value.to_be_bytes());
                }
                stream.0.extend([255; 4]);
                for value in uv {
                    stream.0.extend(value.to_be_bytes());
                }
            }
        }
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        let reference = fifo.gpu.take_output();
        let Cmd::Draw(draw) = &reference.cmds[0] else {
            panic!("expected FIFO triangle draw");
        };
        fifo.r
            .render(&reference, &reference.vertices, true, 0, 0, 0)
            .unwrap();
        let expected = fifo.r.efb_snapshot().unwrap();
        for ((x, y), rgba) in [(68, 68), (113, 65), (145, 65)]
            .into_iter()
            .zip(sampled_levels.map(|level| level_colors[level]))
        {
            assert_eq!(
                px(&expected, x, y),
                rgba,
                "format {format}, bias {bias}, pixel ({x}, {y})"
            );
        }
        assert_eq!(px(&expected, 152, 72), [0, 0, 0, 255]);
        assert_eq!(expected.depth[72 * 640 + 152], 0xff_ffff);

        let bytes = model_archive(&pixels, format, &palette, false);
        let packed = U8::parse(&bytes)
            .unwrap()
            .file(b"shapes.brres")
            .unwrap()
            .unwrap();
        let mut packed = packed.to_vec();
        let model_size = u32::from_be_bytes(
            packed[BRRES_MODEL_AT + 4..BRRES_MODEL_AT + 8]
                .try_into()
                .unwrap(),
        ) as usize;
        let tex = BRRES_MODEL_AT + model_size;
        assert_eq!(&packed[tex..tex + 4], b"TEX0");
        set_archive_words(
            &mut packed,
            tex + 0x1c,
            &[0x0040_0040, format, 3, 0, 2.0f32.to_bits()],
        );
        set_archive_words(&mut packed, MIN_FILTER_AT, &[2]);
        set_archive_words(&mut packed, LOD_BIAS_AT, &[bias.to_bits()]);

        let mut host = rig().expect("reference renderer was available");
        let mut gpu = GpuPort::default();
        if bias != 0.0 || matches!(format, C8 | C14X2) {
            gpu.start_thread(host.mem.view(), || {});
        }
        if format != RGB565 {
            let mut bad = packed.clone();
            let (first_two_levels, invalid_texel): (usize, &[u8]) = match format {
                C4 => (2560, &[0x20]),
                C8 => (5120, &[2]),
                C14X2 => (10240, &[2, 0]),
                _ => unreachable!(),
            };
            let offset = tex + 0x40 + first_two_levels;
            bad[offset..offset + invalid_texel.len()].copy_from_slice(invalid_texel);
            assert_eq!(
                gpu.upload_mdl0_sampler(&Brres::parse(&bad).unwrap(), b"fin-\xff", b"coat-\xfd")
                    .err(),
                Some(HostPortError::Resource(Error::PaletteIndexOutOfBounds))
            );
            assert!(gpu.take_output().new_textures.is_empty());
            for filter in [4, 5] {
                let mut bad = packed.clone();
                set_archive_words(&mut bad, MIN_FILTER_AT, &[filter]);
                assert_eq!(
                    gpu.upload_mdl0_sampler(
                        &Brres::parse(&bad).unwrap(),
                        b"fin-\xff",
                        b"coat-\xfd"
                    )
                    .err(),
                    Some(HostPortError::Resource(Error::UnsupportedMaterial(
                        "MDL0 indexed mip-level interpolation"
                    )))
                );
                assert!(gpu.take_output().new_textures.is_empty());
            }
        }
        if format == C14X2 {
            let mut bad = packed.clone();
            set_archive_words(&mut bad, tex + 0x1c, &[0x003f_0040]);
            assert_eq!(
                gpu.upload_mdl0_sampler(&Brres::parse(&bad).unwrap(), b"fin-\xff", b"coat-\xfd")
                    .err(),
                Some(HostPortError::Resource(Error::UnsupportedTexture(
                    "TEX0 C14X2 mip dimensions"
                )))
            );
            assert!(gpu.take_output().new_textures.is_empty());
        }
        if bias != 0.0 {
            for unsupported in [0.1f32, 2.03125] {
                let mut bad = packed.clone();
                set_archive_words(&mut bad, LOD_BIAS_AT, &[unsupported.to_bits()]);
                assert_eq!(
                    gpu.upload_mdl0_sampler(
                        &Brres::parse(&bad).unwrap(),
                        b"fin-\xff",
                        b"coat-\xfd"
                    )
                    .err(),
                    Some(HostPortError::Resource(Error::UnsupportedMaterial(
                        "MDL0 sampler mode"
                    )))
                );
                let output = gpu.take_output();
                assert!(output.new_textures.is_empty() && output.evicted.is_empty());
            }
        }
        let archive = Brres::parse(&packed).unwrap();
        let model = archive.rigid_model(b"fin-\xff").unwrap().unwrap();
        let mesh = model.mesh(0).unwrap();
        let material = gpu
            .upload_mdl0_sampler(&archive, b"fin-\xff", b"coat-\xfd")
            .unwrap()
            .unwrap();
        let mut shading = reference.shadings[draw.shading as usize];
        for field in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
            shading.0[field] = 0;
        }
        material.bind(&mut shading);
        assert_eq!(shading.0[sh::TEX], 1);
        assert_eq!(shading.0[sh::SAMPLER], 0x20_0122 | fifo_bias);
        let mut actual = gpu.take_output();
        let [upload] = actual.new_textures.as_slice() else {
            panic!("expected one authored upload");
        };
        assert_eq!(upload.levels.len(), 3);
        assert_eq!(upload.levels, reference.new_textures[0].levels);
        for (x, span) in placements {
            let mut transform = brres_transform(0.0, 0.0);
            let scale = span / 4.0;
            transform.model_to_view[0] = [scale, 0.0, 0.0, x - 2.0 * scale];
            transform.model_to_view[1] = [0.0, scale, 0.0, 64.0 - 3.0 * scale];
            mesh.append_to(&mut actual, &transform, shading, draw.raster, draw.scissor)
                .unwrap();
        }
        host.r
            .render(&actual, &actual.vertices, true, 0, 0, 0)
            .unwrap();
        let observed = host.r.efb_snapshot().unwrap();
        assert!(
            observed.color == expected.color && observed.depth == expected.depth,
            "format {format}, bias {bias}"
        );
        gpu.release_mdl0_sampler(material);
        assert!(gpu.take_output().evicted.is_empty());
        gpu.recycle(actual);
        assert_eq!(gpu.take_output().evicted, [1]);
    }
}

fn check_brres_render(native: gx::Output, expected: render::EfbSnapshot) -> Rig {
    assert_eq!(native.draw_ops, 1);
    let mut host = rig().expect("reference renderer was available");
    host.r
        .render(&native, &native.vertices, true, 0, 0, 0)
        .unwrap();
    let actual = host.r.efb_snapshot().unwrap();
    assert!(
        actual.color == expected.color,
        "BRRES and FIFO colors differ"
    );
    assert!(
        actual.depth == expected.depth,
        "BRRES and FIFO depths differ"
    );
    host
}

fn set_archive_words(bytes: &mut [u8], at: usize, words: &[u32]) {
    bytes[at..at + 4 * words.len()]
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(words)
        .for_each(|(field, word)| *field = word.to_be_bytes());
}

fn brres_transform(dx: f32, dz: f32) -> gx::host_mesh::Transform {
    gx::host_mesh::Transform {
        model_to_view: [
            [8.0, 0.0, 0.0, 48.0 + dx],
            [0.0, 8.0, 0.0, 40.0],
            [0.0, 0.0, 1.0, dz],
        ],
        view_to_clip: [
            [1.0 / 320.0, 0.0, 0.0, -1.0],
            [0.0, 1.0 / 264.0, 0.0, -1.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    }
}

#[test]
fn authored_chr0_transforms_match_parented_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, MaterialSampler, ModelDrawMaterial, ModelDrawPlan};
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const COPY: u32 = 0x7000;
    let Some(mut fifo) = rig() else { return };
    let pixels = [72; 64];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&pixels);
    let asset = model_archive(&pixels, gx::texture::I8, &[0; 4], true);
    let mut packed = U8::parse(&asset)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    write_mdl0_node_pose_fixture(&mut packed);
    let model = Brres::parse(&packed).unwrap();
    let plan = model.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let root_to_view = brres_transform(-8.0, -0.125);
    let animation_bytes = chr0_fixture(ChrFixture::Translation);
    let animations = Brres::parse(&animation_bytes).unwrap();
    let clip = animations
        .bind_mdl0_translation_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    assert_eq!(clip.frame_count(), 5);
    let fractional = clip.pose_at(0.5, root_to_view.model_to_view).unwrap();
    assert_eq!(
        fractional
            .draw_pose(root_to_view.view_to_clip)
            .model_to_view[0][0][3],
        39.5
    );
    for frame in [-1.0, 5.0, f32::NAN] {
        assert!(clip.pose_at(frame, root_to_view.model_to_view).is_err());
    }
    let mut constant = animation_bytes.clone();
    set_archive_words(&mut constant, 0xe4 + 4, &[0x0100_0039, 3.0_f32.to_bits()]);
    let constant = Brres::parse(&constant).unwrap();
    let constant = constant
        .bind_mdl0_translation_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    let constant = constant.pose_at(2.0, root_to_view.model_to_view).unwrap();
    assert_eq!(
        constant.draw_pose(root_to_view.view_to_clip).model_to_view[0][0][3],
        48.0
    );
    for (offset, word) in [
        (0x80 + 8, 4),                         // Unsupported resource revision.
        (0xe4 + 4, 0x8130_0039),               // Float curve advertised as packed 48-bit.
        (0xe4 + 4, 0xc130_00b9),               // Requests a model scale patch.
        (0xe4 + 8, 0),                         // Curve aliases its track record.
        (0x10c + 4, 0.5_f32.to_bits()),        // Search hint can exceed the key count.
        (0x10c + 20, 3.0_f32.to_bits()),       // Nondyadic key interval.
        (0x10c + 24, f32::INFINITY.to_bits()), // Nonfinite key value.
    ] {
        let mut bad = animation_bytes.clone();
        set_archive_words(&mut bad, offset, &[word]);
        assert!(
            Brres::parse(&bad)
                .unwrap()
                .bind_mdl0_translation_animation(b"shift-\xff", &model, b"fin-\xff")
                .is_err(),
            "invalid field at {offset:x}"
        );
    }

    let scale_bytes = chr0_fixture(ChrFixture::Scale);
    let scale_archive = Brres::parse(&scale_bytes).unwrap();
    assert!(scale_archive
        .bind_mdl0_translation_animation(b"shift-\xff", &model, b"fin-\xff")
        .is_err());
    let scaled = scale_archive
        .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    let mut scale_only = scale_bytes.clone();
    set_archive_words(&mut scale_only, 0x108, &[0x0040_0075]);
    let scale_only = Brres::parse(&scale_only)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap()
        .pose_at(2.0, root_to_view.model_to_view)
        .unwrap();
    assert_eq!(
        scale_only
            .draw_pose(root_to_view.view_to_clip)
            .model_to_view[0],
        [
            [6.0, 0.0, 0.0, 64.0],
            [0.0, 2.0, 0.0, 48.0],
            [0.0, 0.0, 1.0, 0.0]
        ]
    );
    for (offset, word) in [
        (0xe8, 0x0740_d021), // Softimage scale mode.
        (0xe8, 0x0740_c029), // Nonunit authored scale marked as unit.
        (0xe8, 0x07c0_c021), // Authored rotation marked as zero.
        (0xe8, 0x0340_c021), // Float scale curve advertised as packed 32-bit.
        (0xe8, 0x0740_c061), // Authored translation marked as zero.
        (0xec, 0x20),        // Scale curve aliases a different node record.
        (0x10c, f32::INFINITY.to_bits()),
    ] {
        let mut bad = scale_bytes.clone();
        set_archive_words(&mut bad, offset, &[word]);
        assert!(
            Brres::parse(&bad)
                .unwrap()
                .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
                .is_err(),
            "invalid scale or translation field at {offset:x}",
        );
    }

    let rotation_bytes = chr0_fixture(ChrFixture::Rotation);
    let rotation_archive = Brres::parse(&rotation_bytes).unwrap();
    let rotated = rotation_archive
        .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    for (offset, word) in [
        (0xe8, 0x29c3_0001), // Unsupported sampled 16-bit rotation.
        (0xe8, 0x19c3_0201), // Patch translation from the model.
        (0xe8, 0x19c3_0021), // Authored rotation marked as zero.
        (0x100, 0x2c),       // Key offset points into the next node.
        (0x11c, f32::INFINITY.to_bits()),
    ] {
        let mut bad = rotation_bytes.clone();
        set_archive_words(&mut bad, offset, &[word]);
        assert!(
            Brres::parse(&bad)
                .unwrap()
                .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
                .is_err(),
            "invalid rotation field at {offset:x}",
        );
    }
    let mut too_large = rotation_bytes.clone();
    set_archive_words(&mut too_large, 0x11c, &[100_000.0_f32.to_bits()]);
    let too_large = Brres::parse(&too_large)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    assert!(too_large.pose_at(2.0, root_to_view.model_to_view).is_err());

    let packed_32_bytes = chr0_fixture(ChrFixture::Packed32);
    let packed_48_bytes = chr0_fixture(ChrFixture::Packed48);
    let packed_32 = Brres::parse(&packed_32_bytes)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    let packed_48 = Brres::parse(&packed_48_bytes)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    let mut fused_decode = packed_32_bytes.clone();
    set_archive_words(
        &mut fused_decode,
        0x114,
        &[0x3f00_0001, (-1024.5_f32).to_bits(), 0x0080_1fe0],
    );
    let fused_decode = Brres::parse(&fused_decode)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];
    // Half of a packed frame tick after the middle key. The fractional
    // sample uses the second interval and retains its unquantized time.
    let fractional_packed = packed_48.pose_at(2.515625, identity).unwrap();
    assert_eq!(
        fractional_packed
            .draw_pose(root_to_view.view_to_clip)
            .model_to_view[1][0][3]
            .to_bits(),
        0x4040_c4f7,
    );
    let fused_pose = fused_decode.pose_at(0.0, identity).unwrap();
    assert_eq!(
        fused_pose
            .draw_pose(root_to_view.view_to_clip)
            .model_to_view[1][0][3]
            .to_bits(),
        0x3900_1000,
    );
    for (bytes, offset, field) in [
        (&packed_32_bytes, 0x10c, 0xffff_0000), // Truncated key block.
        (&packed_32_bytes, 0x114, f32::INFINITY.to_bits()),
        (&packed_32_bytes, 0x120, 0x0080_4000), // Duplicate frame.
        (&packed_48_bytes, 0x118, f32::NAN.to_bits()),
        (&packed_48_bytes, 0x11c, 0xffff_8000), // Negative signed frame.
        (&packed_48_bytes, 0x11c, 0x0011_8000), // Nondyadic interval.
    ] {
        let mut bad = bytes.clone();
        set_archive_words(&mut bad, offset, &[field]);
        assert!(
            Brres::parse(&bad)
                .unwrap()
                .bind_mdl0_transform_animation(b"shift-\xff", &model, b"fin-\xff")
                .is_err(),
            "invalid packed key field at {offset:x}",
        );
    }

    let compound_u8 = model_archive_with_arrays(
        &pixels,
        gx::texture::I8,
        &[0; 4],
        true,
        None,
        None,
        None,
        true,
    );
    let compound_bytes = U8::parse(&compound_u8)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap();
    let compound = Brres::parse(compound_bytes).unwrap();
    let compound_plan = compound.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let authored_ssc = compound
        .mdl0_static_pose(b"fin-\xff", root_to_view.model_to_view)
        .unwrap()
        .unwrap();
    assert_eq!(
        authored_ssc
            .draw_pose(root_to_view.view_to_clip)
            .model_to_view[2],
        [
            [16.0, 0.0, 0.0, -16.0],
            [0.0, 8.0, 0.0, 32.0],
            [0.0, 0.0, 1.0, 0.0]
        ],
    );
    let clip_overrides_node = scale_archive
        .bind_mdl0_transform_animation(b"shift-\xff", &compound, b"fin-\xff")
        .unwrap()
        .unwrap()
        .pose_at(2.0, root_to_view.model_to_view)
        .unwrap();
    let mut no_default = compound_bytes.to_vec();
    set_archive_words(
        &mut no_default,
        BRRES_MODEL_AT + MDL_BONE_0 + 0x14,
        &[0x004],
    );
    let no_default = Brres::parse(&no_default).unwrap();
    let mut clip_ssc = scale_bytes.clone();
    set_archive_words(&mut clip_ssc, 0xa8, &[2]); // Maya scaling.
    set_archive_words(&mut clip_ssc, 0xe8, &[0x0740_c821]); // Parent marker only.
    set_archive_words(&mut clip_ssc, 0x108, &[0x0140_0431]); // Child applies SSC.
    let clip_ssc = Brres::parse(&clip_ssc)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &no_default, b"fin-\xff")
        .unwrap()
        .unwrap()
        .pose_at(2.0, root_to_view.model_to_view)
        .unwrap();
    let mut rotated_ssc = rotation_bytes.clone();
    set_archive_words(
        &mut rotated_ssc,
        0x104,
        &[2.0_f32, 1.0, 0.125].map(f32::to_bits),
    );
    set_archive_words(&mut rotated_ssc, 0x114, &[0x0180_0419]);
    set_archive_words(
        &mut rotated_ssc,
        0x118,
        &[0.0_f32, 0.0, -90.0, -1.0, 11.0, -0.0625].map(f32::to_bits),
    );
    let rotated_ssc = Brres::parse(&rotated_ssc)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &no_default, b"fin-\xff")
        .unwrap()
        .unwrap()
        .pose_at(0.0, root_to_view.model_to_view)
        .unwrap();
    let mut rotated_parent = rotation_bytes.clone();
    set_archive_words(
        &mut rotated_parent,
        0x104,
        &[2.0_f32, 0.0, 0.125].map(f32::to_bits),
    );
    set_archive_words(&mut rotated_parent, 0x114, &[0x0100_0439]);
    set_archive_words(
        &mut rotated_parent,
        0x118,
        &[6.125_f32, -2.625, 0.0].map(f32::to_bits),
    );
    let rotated_parent = Brres::parse(&rotated_parent)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &no_default, b"fin-\xff")
        .unwrap()
        .unwrap()
        .pose_at(2.0, root_to_view.model_to_view)
        .unwrap();
    let mut unsupported_model = compound_bytes.to_vec();
    set_archive_words(&mut unsupported_model, BRRES_MODEL_AT + 0x54, &[1]);
    assert!(Brres::parse(&unsupported_model)
        .unwrap()
        .mdl0_static_pose(b"fin-\xff", root_to_view.model_to_view)
        .is_err());
    let mut unsupported_clip = scale_bytes.clone();
    set_archive_words(&mut unsupported_clip, 0xa8, &[1]);
    assert!(Brres::parse(&unsupported_clip)
        .unwrap()
        .bind_mdl0_transform_animation(b"shift-\xff", &compound, b"fin-\xff")
        .is_err());

    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(40.0, 32.0, 152.0, 136.0, 0.875, [8, 36, 128, 255]);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (32 << 10))
        .bp(0x4a, 111 | (103 << 10))
        .bp(0x4b, COPY >> 5)
        .bp(0x52, 1 << 14);
    let capture = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, COPY, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(COPY))
                .unwrap()
                .unwrap(),
        )
    };
    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    let sampler = port
        .upload_mdl0_sampler(&model, b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    let compound_sampler = port
        .upload_mdl0_sampler(&compound, b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    let mut compare = |plan: &ModelDrawPlan<'_>,
                       sampler: &MaterialSampler,
                       pose: &gx::brres::Mdl0NodePose,
                       visibility: &[bool],
                       vertices: [[f32; 3]; 3],
                       gx_matrix: Option<gx::affine::Matrix3x4>,
                       pins: &[(usize, usize, bool)]| {
        let mut mesh = Stream(Vec::new());
        if let Some(matrix) = gx_matrix {
            let words = matrix.map(|row| row.map(f32::to_bits));
            mesh.xf(0, words.as_flattened());
        }
        texture(&mut mesh, 0, TEX0, gx::texture::I8);
        texgen(&mut mesh);
        mesh.bp(0x00, 0x11)
            .bp(0x28, 0x40)
            .bp(0xc0, 0x8_fff8)
            .bp(0xc1, 0x8_ffe0);
        mesh.0.extend([0x90, 0, 3]);
        for vertex in vertices {
            mesh.0
                .extend(vertex.map(f32::to_be_bytes).into_iter().flatten());
            mesh.0.extend([255; 4]);
        }
        for stream in [&prefix, &mesh, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let [Cmd::Draw(_), Cmd::Draw(draw), Cmd::CopyXfb { .. }] = reference.cmds.as_slice() else {
            panic!("expected parented mesh before XFB copy");
        };
        let (expected, expected_xfb) = capture(&mut fifo, &reference);
        for &(x, y, covered) in pins {
            let color = if covered {
                [72, 72, 72, 255]
            } else {
                [8, 36, 128, 255]
            };
            assert_eq!(px(&expected, x, y), color);
            assert_eq!(expected.depth[y * 640 + x] != 0xe0_0000, covered);
        }

        let mut shading = reference.shadings[draw.shading as usize];
        for word in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
            shading.0[word] = 0;
        }
        let pose = pose.draw_pose(root_to_view.view_to_clip);
        assert_eq!(pose.visible_bones, visibility);
        let materials = [
            None,
            Some(ModelDrawMaterial {
                sampler,
                shading,
                raster: draw.raster,
            }),
        ];
        port.feed(&prefix.0, &host.mem, &mut Vec::new());
        port.submit_model_draws(plan, &pose, &materials, draw.scissor)
            .unwrap();
        port.feed(&copy.0, &host.mem, &mut Vec::new());
        let out = port.take_output();
        assert_eq!(out.draw_ops, 2);
        let (actual, actual_xfb) = capture(&mut host, &out);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!(
            (actual_xfb.addr, actual_xfb.width, actual_xfb.height),
            (expected_xfb.addr, expected_xfb.width, expected_xfb.height)
        );
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        port.recycle(out);
    };
    // Root X = 1, 4, 5 (the midpoint includes the nonzero incoming tangent).
    // The untracked child adds -2, then the caller applies X scale 8 + offset 40.
    for (frame, x) in [(0.0_f32, 48.0_f32), (2.0, 72.0), (4.0, 80.0)] {
        let pose = clip.pose_at(frame, root_to_view.model_to_view).unwrap();
        assert_eq!(
            pose.draw_pose(root_to_view.view_to_clip).model_to_view[0][0][3],
            x - 16.0
        );
        compare(
            &plan,
            &sampler,
            &pose,
            &[false, true],
            [[x, 64.0, 0.25], [x + 32.0, 64.0, 0.5], [x, 96.0, 0.75]],
            None,
            &[
                (x as usize + 4, 68, true),
                (51, 66, frame == 0.0),
                (76, 66, frame != 4.0),
            ],
        );
    }
    // Parent scale is [1, 0.5, 2], [1.5, 0.5, 2] and [2, 0.5, 2].
    // It changes the child's translation and combines with its 0.5 scale.
    for (frame, x, end_x) in [
        (0.0_f32, 88.0_f32, 104.0_f32),
        (2.0, 100.0, 124.0),
        (4.0, 112.0, 144.0),
    ] {
        let pose = scaled.pose_at(frame, root_to_view.model_to_view).unwrap();
        let expected = [
            [(end_x - x) / 4.0, 0.0, 0.0, x - (end_x - x) / 2.0],
            [0.0, 2.0, 0.0, 60.0],
            [0.0, 0.0, 1.0, -0.125],
        ];
        assert_eq!(
            pose.draw_pose(root_to_view.view_to_clip).model_to_view[0],
            expected
        );
        compare(
            &plan,
            &sampler,
            &pose,
            &[false, true],
            [[x, 66.0, 0.125], [end_x, 66.0, 0.375], [x, 74.0, 0.625]],
            None,
            &[
                (x as usize + 2, 68, true),
                (92, 67, frame == 0.0),
                (116, 67, frame != 0.0),
            ],
        );
    }
    // FIdx angles 0, 32.5 and 65, using SDK lookup bits and the
    // half-step fused interpolation of row 32. The child's Y half turn
    // reverses the local X and Z columns before the parent Z rotation.
    for (frame, (sin_bits, cos_bits), (x, y)) in [
        (0.0, (0, 0x3f80_0000), (90, 109)),
        (2.0, (0x3f37_369c, 0x3f32_c55d), (72, 88)),
        (4.0, (0x3f7f_ec46, 0xbcc9_0a35), (74, 63)),
    ] {
        let s = f32::from_bits(sin_bits);
        let c = f32::from_bits(cos_bits);
        let xf_matrix = [
            [
                -8.0 * c,
                -4.0 * s,
                0.0,
                40.0 + 8.0 * (8.0 + (-s * 0.5).mul_add(3.0, c)),
            ],
            [
                -8.0 * s,
                4.0 * c,
                0.0,
                40.0 + 8.0 * (5.0 + (c * 0.5).mul_add(3.0, s)),
            ],
            [0.0, 0.0, -1.0, 0.875],
        ];
        let pose = rotated.pose_at(frame, root_to_view.model_to_view).unwrap();
        assert_eq!(
            pose.draw_pose(root_to_view.view_to_clip).model_to_view[0],
            xf_matrix
        );
        compare(
            &plan,
            &sampler,
            &pose,
            &[false, true],
            [[2.0, 3.0, 0.25], [6.0, 3.0, 0.5], [2.0, 7.0, 0.75]],
            Some(xf_matrix),
            &[
                (x, y, true),
                (90, 109, frame == 0.0),
                (74, 63, frame == 4.0),
            ],
        );
    }
    // The unsigned packed values decode to 1, 3, 5. The two layouts
    // have different signed slopes and use integer versus half-frame keys.
    for (decoded, frames, expected_x) in [
        (
            &packed_32,
            [0.0, 1.0, 2.0, 3.0, 4.0],
            [48.0_f32, 54.0, 64.0, 74.0, 80.0],
        ),
        (
            &packed_48,
            [0.5, 1.5, 2.5, 3.5, 4.5],
            [48.0_f32, 52.0, 64.0, 75.5, 80.0],
        ),
    ] {
        for (sample, (frame, x)) in frames.into_iter().zip(expected_x).enumerate() {
            let pose = decoded.pose_at(frame, root_to_view.model_to_view).unwrap();
            assert_eq!(
                pose.draw_pose(root_to_view.view_to_clip).model_to_view[0][0][3],
                x - 16.0
            );
            if (1..4).contains(&sample) {
                compare(
                    &plan,
                    &sampler,
                    &pose,
                    &[false, true],
                    [[x, 64.0, 0.25], [x + 32.0, 64.0, 0.5], [x, 96.0, 0.75]],
                    None,
                    &[(x as usize + 4, 68, true), (50, 67, false)],
                );
            }
        }
    }
    // The root's scale of two reaches the leaf basis in every case. The
    // intermediate node's nonuniform scale reaches the offset even when
    // the leaf cancels it in the basis.
    for (pose, xf, pins) in [
        (
            authored_ssc,
            [
                [8.0, 0.0, 0.0, 32.0],
                [0.0, 8.0, 0.0, 56.0],
                [0.0, 0.0, 0.5, 0.25],
            ],
            [(50, 86, true), (42, 86, false)],
        ),
        (
            clip_overrides_node,
            [
                [12.0, 0.0, 0.0, 80.0],
                [0.0, 2.0, 0.0, 52.0],
                [0.0, 0.0, 1.0, 0.0],
            ],
            [(106, 60, true), (98, 68, false)],
        ),
        (
            clip_ssc,
            [
                [8.0, 0.0, 0.0, 80.0],
                [0.0, 4.0, 0.0, 52.0],
                [0.0, 0.0, 0.5, 0.0],
            ],
            [(98, 68, true), (106, 60, false)],
        ),
        (
            rotated_ssc,
            [
                [0.0, 16.0, 0.0, 0.0],
                [-8.0, 0.0, 0.0, 84.0],
                [0.0, 0.0, 1.0, 0.0625],
            ],
            [(60, 62, true), (55, 38, false)],
        ),
        (
            rotated_parent,
            // Lookup row 32 and the paired (X+Z)+(Y+T) translation rounding.
            [
                [0x4132_c55d, 0xc137_369c, 0, 0x42c6_ee10].map(f32::from_bits),
                [0x40b7_369c, 0x40b2_c55d, 0, 0x426e_f16e].map(f32::from_bits),
                [0.0, 0.0, 1.0, 0.125],
            ],
            [(87, 99, true), (120, 91, false)],
        ),
    ] {
        let draw_pose = pose.draw_pose(root_to_view.view_to_clip);
        assert_eq!(draw_pose.model_to_view[0], xf);
        compare(
            &compound_plan,
            &compound_sampler,
            &pose,
            &[false, true, false],
            [[2.0, 3.0, 0.25], [6.0, 3.0, 0.5], [2.0, 7.0, 0.75]],
            Some(xf),
            &pins,
        );
    }
    port.release_mdl0_sampler(sampler);
    port.release_mdl0_sampler(compound_sampler);
}

#[derive(Clone, Copy)]
enum ChrFixture {
    Translation,
    Scale,
    Rotation,
    Packed32,
    Packed48,
}

fn chr0_fixture(kind: ChrFixture) -> Vec<u8> {
    let (child_at, curve_at) = match kind {
        ChrFixture::Translation => (0xf8, 0x10c),
        ChrFixture::Scale => (0x104, 0x11c),
        ChrFixture::Rotation => (0x110, 0x130),
        ChrFixture::Packed32 | ChrFixture::Packed48 => (0xf8, 0x10c),
    };
    let end: usize = curve_at
        + match kind {
            ChrFixture::Packed32 => 28,
            ChrFixture::Packed48 => 34,
            _ => 32,
        };
    let end = end.next_multiple_of(4);
    let mut bytes = vec![0; end];
    let mut name = |raw: &[u8]| {
        let at = bytes.len() + 4;
        bytes.extend((raw.len() as u32).to_be_bytes());
        bytes.extend(raw);
        bytes.push(0);
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        at
    };
    let folder = name(b"AnmChr(NW4R)");
    let clip = name(b"shift-\xff");
    let root = name(b"rig-b");
    let child = name(
        if matches!(
            kind,
            ChrFixture::Translation | ChrFixture::Packed32 | ChrFixture::Packed48
        ) {
            b"spare-\xfe"
        } else {
            b"rig-a"
        },
    );
    bytes.resize(bytes.len().next_multiple_of(32), 0);
    let size = bytes.len() as u32;
    set_archive_words(
        &mut bytes,
        0,
        &[0x6272_6573, 0xfeff_0000, size, 0x0010_0002],
    );
    set_archive_words(&mut bytes, 0x10, &[0x726f_6f74, 0x58]);
    for (dir, name, at) in [(0x18, folder, 0x40), (0x40, clip, 0x80)] {
        set_archive_words(&mut bytes, dir, &[40, 1, 0xffff_0000, 0x0001_0000]);
        set_archive_words(
            &mut bytes,
            dir + 32,
            &[(name - dir) as u32, (at - dir) as u32],
        );
    }
    set_archive_words(
        &mut bytes,
        0x80,
        &[
            0x4348_5230,
            (end - 0x80) as u32,
            5,
            0xffff_ff80,
            0x2c,
            0,
            (clip - 0x80) as u32,
            0,
            0x0005_0002,
            0,
            0,
        ],
    );
    set_archive_words(&mut bytes, 0xac, &[56, 2, 0xffff_0000, 0x0001_0000]);
    set_archive_words(
        &mut bytes,
        0xac + 32,
        &[(child - 0xac) as u32, (child_at - 0xac) as u32],
    );
    set_archive_words(&mut bytes, 0xac + 48, &[(root - 0xac) as u32, 0x38]);
    let curve_offset = (curve_at - 0xe4) as u32;
    if matches!(kind, ChrFixture::Packed32 | ChrFixture::Packed48) {
        let wide = matches!(kind, ChrFixture::Packed48);
        let format = if wide { 2 } else { 1 };
        set_archive_words(
            &mut bytes,
            0xe4,
            &[
                (root - 0xe4) as u32,
                0x0130_0039 | (format << 30),
                curve_offset,
                (-1.0_f32).to_bits(),
                0.25_f32.to_bits(),
            ],
        );
        set_archive_words(
            &mut bytes,
            child_at,
            &[
                (child - child_at) as u32,
                0x0100_0039,
                9.0_f32.to_bits(),
                9.0_f32.to_bits(),
                9.0_f32.to_bits(),
            ],
        );
        let bias = if wide { -16_383.0_f32 } else { -1023.0_f32 };
        set_archive_words(
            &mut bytes,
            curve_at,
            &[
                0x0003_0000,
                0.25_f32.to_bits(),
                0.5_f32.to_bits(),
                bias.to_bits(),
            ],
        );
        if wide {
            for (index, key) in [
                [16_u16, 32_768, 0xfec0],
                [80, 32_772, 192],
                [144, 32_776, 0xff00],
            ]
            .into_iter()
            .enumerate()
            {
                let at = curve_at + 16 + index * 6;
                bytes[at..at + 6].copy_from_slice(key.map(u16::to_be_bytes).as_flattened());
            }
        } else {
            set_archive_words(
                &mut bytes,
                curve_at + 16,
                &[0x0080_0fe0, 0x0280_4000, 0x0480_8fe0],
            );
        }
        return bytes;
    }
    let keys = match kind {
        ChrFixture::Scale => {
            set_archive_words(
                &mut bytes,
                0xe4,
                &[(root - 0xe4) as u32, 0x0740_c021, curve_offset],
            );
            set_archive_words(
                &mut bytes,
                0xf0,
                &[0.5_f32, 2.0, 3.0, 1.0, 0.125].map(f32::to_bits),
            );
            set_archive_words(
                &mut bytes,
                child_at,
                &[(child - child_at) as u32, 0x0140_0031],
            );
            set_archive_words(
                &mut bytes,
                child_at + 8,
                &[0.5_f32, 2.0, 3.0, -0.0625].map(f32::to_bits),
            );
            [0.0_f32, 1.0, 0.0, 4.0, 2.0, 0.0]
        }
        ChrFixture::Translation => {
            set_archive_words(
                &mut bytes,
                0xe4,
                &[
                    (root - 0xe4) as u32,
                    0xc130_0039,
                    curve_offset,
                    (-1.0_f32).to_bits(),
                    0.25_f32.to_bits(),
                ],
            );
            set_archive_words(
                &mut bytes,
                child_at,
                &[
                    (child - child_at) as u32,
                    0x0100_0039,
                    9.0_f32.to_bits(),
                    9.0_f32.to_bits(),
                    9.0_f32.to_bits(),
                ],
            );
            [0.0_f32, 1.0, 2.0, 4.0, 5.0, 0.0]
        }
        ChrFixture::Rotation => {
            set_archive_words(&mut bytes, 0xe4, &[(root - 0xe4) as u32, 0x19c3_0001]);
            set_archive_words(
                &mut bytes,
                0xec,
                &[1.0_f32, 0.5, 1.0, 0.0, 0.0].map(f32::to_bits),
            );
            set_archive_words(&mut bytes, 0x100, &[curve_offset]);
            set_archive_words(&mut bytes, 0x104, &[8.0_f32, 5.0, 1.0].map(f32::to_bits));
            set_archive_words(
                &mut bytes,
                child_at,
                &[(child - child_at) as u32, 0x0180_0019],
            );
            set_archive_words(
                &mut bytes,
                child_at + 8,
                &[0.0_f32, 180.0, 0.0, 1.0, 3.0, 0.0].map(f32::to_bits),
            );
            [0.0_f32, 0.0, 0.0, 4.0, 91.40625, 0.0]
        }
        ChrFixture::Packed32 | ChrFixture::Packed48 => unreachable!(),
    };
    set_archive_words(&mut bytes, curve_at, &[0x0002_0000, 0.25_f32.to_bits()]);
    set_archive_words(&mut bytes, curve_at + 8, &keys.map(f32::to_bits));
    bytes
}

#[test]
fn authored_vis0_tracks_toggle_rigid_fifo_and_xfb() {
    use gx::brres::{Archive as Brres, ModelDrawMaterial, ModelDrawPose};
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use gx::{sh, Cmd, Output};
    use render::XfbSelection;

    const COPY: u32 = 0x7000;
    let Some(mut fifo) = rig() else { return };
    let pixels = [84; 64];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&pixels);
    let bytes = model_archive(&pixels, gx::texture::I8, &[0; 4], true);
    let mut packed = U8::parse(&bytes)
        .unwrap()
        .file(b"shapes.brres")
        .unwrap()
        .unwrap()
        .to_vec();
    write_mdl0_node_pose_fixture(&mut packed);
    let model = Brres::parse(&packed).unwrap();
    let plan = model.opaque_draw_plan(b"fin-\xff").unwrap().unwrap();
    let base = brres_transform(-8.0, -0.125);
    let nodes = model
        .mdl0_static_pose(b"fin-\xff", base.model_to_view)
        .unwrap()
        .unwrap();
    let pose = nodes.draw_pose(base.view_to_clip);

    let (animation_bytes, track_name) = vis0_fixture();
    let animations = Brres::parse(&animation_bytes).unwrap();
    let clip = animations
        .bind_mdl0_visibility(b"mask-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    assert_eq!(clip.frame_count(), 34);
    for (frame, enabled) in [(0, false), (1, true), (31, false), (32, true), (33, false)] {
        let mut visibility = [true, false];
        clip.apply(frame, &mut visibility).unwrap();
        assert_eq!(visibility, [false, enabled]);
    }
    let mut visibility = [true, true];
    assert!(clip.apply(34, &mut visibility).is_err());
    assert!(clip.apply(32, &mut visibility[..1]).is_err());
    assert_eq!(visibility, [true, true]);
    assert!(animations
        .bind_mdl0_visibility(b"mask", &model, b"fin-\xff")
        .unwrap()
        .is_none());

    // A valid track need not bind. Rename the constant track to an absent
    // node and check the prior caller visibility survives a frame sample.
    let mut unmatched = animation_bytes.clone();
    unmatched[track_name..track_name + 5].copy_from_slice(b"spare");
    let unmatched = Brres::parse(&unmatched).unwrap();
    let unmatched = unmatched
        .bind_mdl0_visibility(b"mask-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    unmatched.apply(31, &mut visibility).unwrap();
    assert_eq!(visibility, [true, false]);
    let mut always = animation_bytes.clone();
    always[0x10f] = 3;
    let always = Brres::parse(&always).unwrap();
    let always = always
        .bind_mdl0_visibility(b"mask-\xff", &model, b"fin-\xff")
        .unwrap()
        .unwrap();
    let mut visibility = [false, true];
    always.apply(31, &mut visibility).unwrap();
    assert_eq!(visibility, [true, false]);

    for (at, corrupt) in [
        (0x80 + 0x0b, 3),  // Wrong resource revision.
        (0x80 + 0x17, 4),  // Unsupported user data.
        (0x80 + 0x23, 4),  // Track count differs from dictionary.
        (0xa8 + 55, 0x48), // Aliased animated and constant records.
        (0xf8 + 7, 4),     // Unsupported flags.
        (0x80 + 7, 0x4c),  // Bounded section ends before the tracks.
    ] {
        let mut bad = animation_bytes.clone();
        assert_ne!(bad[at], corrupt);
        bad[at] = corrupt;
        assert!(
            Brres::parse(&bad)
                .unwrap()
                .bind_mdl0_visibility(b"mask-\xff", &model, b"fin-\xff")
                .is_err(),
            "mutation at {at:x}"
        );
    }

    let mut prefix = setup();
    prefix
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 112.0, 104.0, 0.875, [8, 36, 128, 255]);
    let mut mesh_fifo = Stream(Vec::new());
    texture(&mut mesh_fifo, 0, TEX0, gx::texture::I8);
    texgen(&mut mesh_fifo);
    mesh_fifo
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_fff8)
        .bp(0xc1, 0x8_ffe0);
    mesh_fifo.0.extend([0x90, 0, 3]);
    for vertex in [
        [64.0_f32, 64.0, 0.25],
        [96.0, 64.0, 0.5],
        [64.0, 96.0, 0.75],
    ] {
        mesh_fifo
            .0
            .extend(vertex.map(f32::to_be_bytes).into_iter().flatten());
        mesh_fifo.0.extend([255; 4]);
    }
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 55 | (47 << 10))
        .bp(0x4b, COPY >> 5)
        .bp(0x52, 1 << 14);
    let capture = |rig: &mut Rig, out: &Output| {
        rig.r.render(out, &out.vertices, true, COPY, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(COPY))
                .unwrap()
                .unwrap(),
        )
    };
    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    let sampler = port
        .upload_mdl0_sampler(&model, b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    let mut mesh_state = None;
    for (frame, visible) in [(32, true), (31, false)] {
        fifo.gpu.feed(&prefix.0, &fifo.mem, &mut Vec::new());
        if visible {
            fifo.gpu.feed(&mesh_fifo.0, &fifo.mem, &mut Vec::new());
        }
        fifo.gpu.feed(&copy.0, &fifo.mem, &mut Vec::new());
        let reference = fifo.gpu.take_output();
        if visible {
            let [Cmd::Draw(_), Cmd::Draw(draw), Cmd::CopyXfb { .. }] = reference.cmds.as_slice()
            else {
                panic!("expected the visible reference mesh before XFB");
            };
            let mut shading = reference.shadings[draw.shading as usize];
            for word in [sh::TEX, sh::SAMPLER, sh::TEX_SIZE, sh::SU_SIZE] {
                shading.0[word] = 0;
            }
            mesh_state = Some((shading, draw.raster, draw.scissor));
        }
        let (shading, raster, scissor) = mesh_state.unwrap();
        let (expected, expected_xfb) = capture(&mut fifo, &reference);
        assert_eq!(
            px(&expected, 68, 68),
            if visible {
                [84, 84, 84, 255]
            } else {
                [8, 36, 128, 255]
            }
        );
        assert_eq!(expected.depth[68 * 640 + 68] < 0xe0_0000, visible);

        let mut visibility = pose.visible_bones.to_vec();
        clip.apply(frame, &mut visibility).unwrap();
        let animated = ModelDrawPose {
            visible_bones: &visibility,
            ..pose
        };
        let materials = [
            None,
            Some(ModelDrawMaterial {
                sampler: &sampler,
                shading,
                raster,
            }),
        ];
        port.feed(&prefix.0, &host.mem, &mut Vec::new());
        port.submit_model_draws(&plan, &animated, &materials, scissor)
            .unwrap();
        port.feed(&copy.0, &host.mem, &mut Vec::new());
        let output = port.take_output();
        assert_eq!(output.draw_ops, 1 + u32::from(visible));
        let (actual, actual_xfb) = capture(&mut host, &output);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!(
            (actual_xfb.addr, actual_xfb.width, actual_xfb.height),
            (expected_xfb.addr, expected_xfb.width, expected_xfb.height)
        );
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        port.recycle(output);
    }
    port.release_mdl0_sampler(sampler);
}

fn vis0_fixture() -> (Vec<u8>, usize) {
    let mut bytes = vec![0; 0x110];
    let mut name = |raw: &[u8]| {
        let at = bytes.len() + 4;
        bytes.extend((raw.len() as u32).to_be_bytes());
        bytes.extend(raw);
        bytes.push(0);
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        at
    };
    let folder = name(b"AnmVis(NW4R)");
    let clip = name(b"mask-\xff");
    let tracks = [name(b"other-\xff"), name(b"rig-b"), name(b"rig-a")];
    bytes.resize(bytes.len().next_multiple_of(32), 0);
    let size = bytes.len() as u32;
    set_archive_words(
        &mut bytes,
        0,
        &[0x6272_6573, 0xfeff_0000, size, 0x0010_0002],
    );
    set_archive_words(&mut bytes, 0x10, &[0x726f_6f74, 0x58]);
    for (dir, name, target) in [(0x18, folder, 0x40), (0x40, clip, 0x80)] {
        set_archive_words(&mut bytes, dir, &[40, 1, 0xffff_0000, 0x0001_0000]);
        set_archive_words(
            &mut bytes,
            dir + 32,
            &[(name - dir) as u32, (target - dir) as u32],
        );
    }
    set_archive_words(
        &mut bytes,
        0x80,
        &[
            0x5649_5330,
            0x90,
            4,
            0xffff_ff80,
            0x28,
            0,
            (clip - 0x80) as u32,
            0,
            0x0022_0003,
            1,
        ],
    );
    set_archive_words(&mut bytes, 0xa8, &[72, 3, 0xffff_0000, 0x0001_0000]);
    for (slot, (name, at, flags)) in [
        (tracks[0], 0xf0, 3),
        (tracks[1], 0xf8, 0),
        (tracks[2], 0x108, 2),
    ]
    .into_iter()
    .enumerate()
    {
        set_archive_words(
            &mut bytes,
            0xa8 + 32 + 16 * slot,
            &[(name - 0xa8) as u32, (at - 0xa8) as u32],
        );
        set_archive_words(&mut bytes, at, &[(name - at) as u32, flags]);
    }
    set_archive_words(&mut bytes, 0x100, &[0x4000_0000, 0x8000_0000]);
    (bytes, tracks[2])
}

fn write_mdl0_node_pose_fixture(packed: &mut [u8]) {
    // Node IDs are reversed relative to their matrix slots. Slot 0 starts
    // with the scene base, then receives node 1 before node 0 reads it.
    packed[BRRES_MODEL_AT + MDL_NODE_TREE..BRRES_MODEL_AT + MDL_DRAW_OPA]
        .copy_from_slice(&[2, 0, 1, 0, 0, 2, 0, 0, 0, 0, 1]);
    let root = BRRES_MODEL_AT + MDL_BONE_1;
    let child = BRRES_MODEL_AT + MDL_BONE_0;
    for (bone, flags, translation) in [
        (root, 0x11c, [3.0_f32, -1.0, 0.25]),
        (child, 0x01c, [-2.0, 1.0, -0.125]),
    ] {
        set_archive_words(packed, bone + 0x14, &[flags]);
        set_archive_words(packed, bone + 0x20, &[1.0_f32.to_bits(); 3]);
        set_archive_words(packed, bone + 0x38, &translation.map(f32::to_bits));
    }
    set_archive_words(packed, child + 0x5c, &[(root - child) as u32]);
    set_archive_words(packed, root + 0x60, &[(child as i32 - root as i32) as u32]);
}

fn assert_mdl0_node_pose_guards(packed: &[u8], root_to_view: gx::affine::Matrix3x4) {
    use gx::brres::Archive as Brres;
    let tree = BRRES_MODEL_AT + MDL_NODE_TREE;
    let child = BRRES_MODEL_AT + MDL_BONE_0;
    for (at, corrupt) in [
        (tree, 6),                  // Matrix duplication or unknown command.
        (tree + 2, 0),              // Child before its authored parent.
        (tree + 9, 1),              // Parent matrix points back to the child.
        (tree + 10, 0),             // Missing terminator at the bounded end.
        (child + 0x2c, 0x3f),       // Nonzero rotation despite ROT_ZERO.
        (child + 0x1b, 1),          // Billboard mode.
        (child + 0x24, 0),          // Nonunit scale despite its fast-path flag.
        (child + 0x38, 0x7f),       // Nonfinite translation with the change below.
        (BRRES_MODEL_AT + 0x93, 0), // Matrix-to-node table disagrees with the node.
    ] {
        let mut bytes = packed.to_vec();
        assert_ne!(bytes[at], corrupt);
        bytes[at] = corrupt;
        if at == child + 0x38 {
            bytes[at + 1] = 0x80;
        }
        assert!(
            Brres::parse(&bytes)
                .unwrap()
                .mdl0_static_pose(b"fin-\xff", root_to_view)
                .is_err(),
            "mutation at {at:x}"
        );
    }
}

fn assert_mdl0_shader_guards(packed: &[u8], mut incoming: gx::Shading) {
    use gx::brres::Archive as Brres;
    use gx::sh;

    let shader = BRRES_MATERIAL_AT + 0x40;
    for (at, corrupt) in [
        (BRRES_TWO_MAP_MATERIAL_AT + 0x2b, 0), // Material link disagrees with dictionary.
        (BRRES_MATERIAL_AT + 55, 0),           // Wrong named dictionary target.
        (shader + 0x0c, 3),                    // Shader and material stage counts differ.
        (shader + 0x11, 0),                    // Mismatched coordinate-to-map slots.
        (shader + 0x24, 0x1f),                 // Swap mask includes a selector bit.
        (shader + 0x8e, 0x41),                 // Active stage uses map 1 and coord 0.
        (shader + 0xa7, 1),                    // Nonzero indirect texture command.
        (shader + 0xb0, 0x61),                 // Unexpected command in trailing alignment.
    ] {
        let mut bad = packed.to_vec();
        assert_ne!(bad[at], corrupt);
        bad[at] = corrupt;
        assert!(
            Brres::parse(&bad)
                .unwrap()
                .mdl0_tev_program(b"fin-\xff", b"coat-\xfd")
                .is_err(),
            "mutation at {at:x}"
        );
    }

    // A single active stage keeps the inactive combiner/indirect words.
    let mut one = packed.to_vec();
    one[BRRES_TWO_MAP_MATERIAL_AT + 0x16] = 1;
    one[shader + 0x0c] = 1;
    set_archive_words(&mut one, shader + 0x8b, &[0x283b_f049]);
    for at in [0x94, 0x9e, 0xa8] {
        one[shader + at..shader + at + 5].fill(0);
    }
    let plan = Brres::parse(&one)
        .unwrap()
        .mdl0_tev_program(b"fin-\xff", b"coat-\xfd")
        .unwrap()
        .unwrap();
    incoming.0[sh::ENV + 2..sh::ENV + 4].copy_from_slice(&[0x12_3456, 0x65_4321]);
    incoming.0[sh::IND_CMD + 1] = 0x9876;
    plan.apply(&mut incoming);
    assert_eq!(incoming.0[sh::GENMODE] & (0xf << 10), 0);
    assert_eq!(
        &incoming.0[sh::ENV + 2..sh::ENV + 4],
        &[0x12_3456, 0x65_4321]
    );
    assert_eq!(incoming.0[sh::IND_CMD + 1], 0x9876);
}

fn write_mdl0_shader_fixture(packed: &mut [u8], compare: bool) {
    // The old single-map material's space is free in the paired model fixture.
    let directory = BRRES_MATERIAL_AT;
    let shader = directory + 0x40;
    set_archive_words(
        packed,
        BRRES_MODEL_AT + 0x34,
        &[(directory - BRRES_MODEL_AT) as u32],
    );
    set_archive_words(packed, directory, &[56, 2, 0xffff_0000, 0x0001_0000]);
    for (i, material) in [BRRES_DECOY_MATERIAL_AT, BRRES_TWO_MAP_MATERIAL_AT]
        .into_iter()
        .enumerate()
    {
        let name_field = BRRES_MATERIAL_DIR + 32 + 16 * i;
        let name = BRRES_MATERIAL_DIR
            + u32::from_be_bytes(packed[name_field..name_field + 4].try_into().unwrap()) as usize;
        set_archive_words(
            packed,
            directory + 32 + 16 * i,
            &[(name - directory) as u32, 0x40],
        );
        set_archive_words(
            packed,
            material + 0x28,
            &[(shader as i32 - material as i32) as u32],
        );
    }
    set_archive_words(packed, BRRES_TWO_MAP_MATERIAL_AT + 0x14, &[0x0201_0200]);
    set_archive_words(
        packed,
        shader,
        &[
            0x200,
            (BRRES_MODEL_AT as i32 - shader as i32) as u32,
            0,
            0x0200_0000,
            0x0001_ffff,
            0xffff_ffff,
        ],
    );
    let mut common = Stream(Vec::new());
    for (i, swap) in [4, 14, 6, 12, 4, 13, 8, 14].into_iter().enumerate() {
        common.bp(0xfe, 15).bp(0xf6 + i as u8, swap);
    }
    common.bp(0x27, 0xff_ffff);
    packed[shader + 0x20..shader + 0x20 + common.0.len()].copy_from_slice(&common.0);

    let (order, color, alpha) = if compare {
        (0x4_9040, [0x4b_8d8d, 0x8_f28f], [0x8_ffe0, 0x8_ff84])
    } else {
        (0x4_0049, [0x8_fff8, 0x8_f8c0], [0x8_ffe4, 0x8_ff80])
    };
    let mut pair = Stream(Vec::new());
    pair.bp(0xfe, 0xff_fff0)
        .bp(0xf6, 0x800)
        .bp(0x28, order)
        .bp(0xc0, color[0])
        .bp(0xc2, color[1])
        .bp(0xc1, alpha[0])
        .bp(0xc3, alpha[1])
        .bp(0x10, 0)
        .bp(0x11, 0);
    packed[shader + 0x80..shader + 0x80 + pair.0.len()].copy_from_slice(&pair.0);
}

fn write_mdl0_long_shader_fixture(packed: &mut [u8], stages: u8) {
    let shader = BRRES_MATERIAL_AT + 0x40;
    packed[shader + 0x0c] = stages;
    packed[BRRES_TWO_MAP_MATERIAL_AT + 0x16] = stages;
    packed[shader + 0x80..shader + 0x200].fill(0);
    for pair in 0..stages.div_ceil(2) {
        let even = pair * 2;
        let stage_words = |stage| match stage {
            0 => [0x40, 0x800, 0x8_fff8, 0x8_ffe0],
            1 => [0x3bf, 0, 0x38_fff0, 0x8_ff80],
            i if i == stages - 1 => [0x49, 0, 0x8_f8d0, 0x38_ff84],
            i if i < stages => [0x3bf, u32::from(12 + (i & 3)) << 4, 0x8_fec0, 0x8_ff80],
            _ => [0x3bf, 0, 0, 0],
        };
        let [ea, ek, ec, ealpha] = stage_words(even);
        let [oa, ok, oc, oalpha] = stage_words(even + 1);
        // Each hardware packet occupies five bytes, including NOPs for
        // absent odd combiner words. The 48-byte pair ends in three NOPs.
        let mut record = Stream(Vec::new());
        record
            .bp(0xfe, 0xff_fff0)
            .bp(0xf6 + pair, ek | (ok << 10))
            .bp(0x28 + pair, ea | (oa << 12))
            .bp(0xc0 + 2 * even, ec)
            .bp(0xc2 + 2 * even, oc)
            .bp(0xc1 + 2 * even, ealpha)
            .bp(0xc3 + 2 * even, oalpha)
            .bp(0x10 + even, 0)
            .bp(0x11 + even, 0);
        if even + 1 == stages {
            for at in [20, 30, 40] {
                record.0[at..at + 5].fill(0);
            }
        }
        let start = shader + 0x80 + usize::from(pair) * 48;
        packed[start..start + 45].copy_from_slice(&record.0);
    }
}

fn assert_mdl0_long_shader_guards(
    packed: &[u8],
    stages: usize,
    program: &gx::brres::Mdl0TevProgram,
    mut shading: gx::Shading,
) {
    use gx::{
        brres::{Archive as Brres, Error},
        sh,
    };

    let shader = BRRES_MATERIAL_AT + 0x40;
    let pair = shader + 0x80 + (stages.div_ceil(2) - 1) * 48;
    let mut mutations = vec![
        (pair + 6, 0xf6), // KSEL register belongs to an earlier pair.
        (pair + 39, 1),   // Nonzero indirect command in an active stage.
        (pair + 47, 1),   // Pair alignment must be NOPs.
    ];
    if stages % 2 == 1 {
        mutations.extend([
            (pair + 8, 0x40),  // Nonzero konst selector for the inactive odd stage.
            (pair + 20, 0x61), // Inactive odd color command.
            (pair + 48, 0x61), // First byte of the unused following pair.
        ]);
        shading.0[sh::TREF + 7] = 0x8_8000;
        shading.0[sh::KSEL + 7] = 0x90_000e;
        shading.0[sh::ENV + 30..sh::ENV + 32].fill(0x8_fff0);
        shading.0[sh::IND_CMD + 15] = 0x100;
        let before = shading;
        program.apply(&mut shading);
        assert_eq!(shading.0, before.0, "inactive caller state");
    }
    for (at, value) in mutations {
        let mut invalid = packed.to_vec();
        assert_ne!(invalid[at], value);
        invalid[at] = value;
        assert_eq!(
            Brres::parse(&invalid)
                .unwrap()
                .mdl0_tev_program(b"fin-\xff", b"coat-\xfd"),
            Err(Error::UnsupportedMaterial("MDL0 direct TEV program"))
        );
    }
}

fn model_archive(pixels: &[u8], format: u32, colors: &[u8], with_draws: bool) -> Vec<u8> {
    model_archive_with_arrays(pixels, format, colors, with_draws, None, None, None, false)
}

#[allow(
    clippy::too_many_arguments,
    reason = "Fixture inputs independently control the encoded arrays and pose."
)]
fn model_archive_with_arrays(
    pixels: &[u8],
    format: u32,
    colors: &[u8],
    with_draws: bool,
    vertex_colors: Option<[[u8; 4]; 2]>,
    second_uv: Option<[[i16; 2]; 2]>,
    second_palette: Option<[u8; 4]>,
    compound_pose: bool,
) -> Vec<u8> {
    let mut mdl = vec![0; 0xee0];
    set_archive_words(&mut mdl, 0, &[0x4d44_4c30, 0xee0, 11]);
    set_archive_words(&mut mdl, 0x18, &[0xa0]);
    set_archive_words(&mut mdl, 0x24, &[0x240]);
    set_archive_words(&mut mdl, 0x30, &[0x2e0]);
    set_archive_words(&mut mdl, 0x38, &[0xc8]);
    set_archive_words(&mut mdl, 0x4c, &[0x40]);
    set_archive_words(&mut mdl, 0x5c, &[3, 1]);
    set_archive_words(&mut mdl, 0x68, &[1]);
    set_archive_words(&mut mdl, 0x70, &[0x40]);
    set_archive_words(&mut mdl, 0x8c, &[1, 0]);
    // Geometry dictionaries point to the XYZ array, object, and ST array.
    for (group, data) in [(0xa0, 0x100), (0xc8, 0x180), (0x240, 0x280)] {
        set_archive_words(&mut mdl, group, &[40, 1, 0xffff_0000, 0x0001_0000]);
        set_archive_words(&mut mdl, group + 36, &[(data - group) as u32]);
    }
    set_archive_words(
        &mut mdl,
        0x100,
        &[0x64, 0xffff_ff00, 0x40, 0, 0, 1, 4, 0x000c_0003],
    );
    set_archive_words(
        &mut mdl,
        0x140,
        &[
            2.0f32.to_bits(),
            3.0f32.to_bits(),
            0.25f32.to_bits(),
            6.0f32.to_bits(),
            3.0f32.to_bits(),
            0.50f32.to_bits(),
            2.0f32.to_bits(),
            7.0f32.to_bits(),
            0.75f32.to_bits(),
        ],
    );
    let object = &mut mdl[0x180..0x240];
    set_archive_words(object, 0, &[0xc0, 0xffff_fe80, 0, 0x400, 2, 0x10]);
    set_archive_words(object, 0x18, &[0x30, 27, 0x58, 0x10, 9, 0x8c, 0x2200]);
    set_archive_words(object, 0x40, &[3, 1]);
    object[0x4a..0x64].fill(0xff);
    object[0x50..0x52].fill(0);
    set_archive_words(object, 0x64, &[0x68]);
    object[0x70..0x8b].copy_from_slice(&[
        0x08, 0x50, 0, 0, 4, 0, 0x08, 0x60, 0, 0, 0, 2, 0x08, 0x70, 1, 0x20, 0, 9, 0x10, 0, 0,
        0x10, 0x08, 0, 0, 0, 0x10,
    ]);
    object[0xb0..0xb9].copy_from_slice(&[0x90, 0, 3, 0, 0, 1, 1, 2, 2]);
    set_archive_words(
        &mut mdl,
        0x280,
        &[0x58, 0xffff_fd80, 0x40, 0, 0, 1, 4, 0x0008_0003],
    );
    set_archive_words(
        &mut mdl,
        0x2c0,
        &[1.0f32, 1.0, 1.5, 1.0, 1.0, 1.5].map(f32::to_bits),
    );
    if with_draws {
        mdl.resize(0x1260, 0);
        set_archive_words(&mut mdl, 4, &[0x1260]);
        set_archive_words(&mut mdl, 0x10, &[MDL_DEFS as u32, MDL_BONES as u32]);
        set_archive_words(&mut mdl, 0x38, &[MDL_SHAPES as u32]);
        set_archive_words(&mut mdl, 0x5c, &[6, 2]);
        set_archive_words(&mut mdl, 0x68, &[2]);
        set_archive_words(&mut mdl, 0x8c, &[2, 1, 0]);
        mdl.copy_within(0x180..0x240, MDL_SHAPE_1);
        set_archive_words(
            &mut mdl,
            MDL_SHAPE_1 + 4,
            &[(-(MDL_SHAPE_1 as i32)) as u32, 1],
        );
        set_archive_words(&mut mdl, MDL_SHAPE_1 + 0x3c, &[1]);
        mdl[MDL_NODE_TREE..MDL_DRAW_OPA].copy_from_slice(&[2, 0, 0, 0, 0, 2, 0, 1, 0, 0, 1]);
        mdl[MDL_DRAW_OPA..MDL_DRAW_OPA + 17]
            .copy_from_slice(&[4, 0, 1, 0, 1, 0, 1, 3, 4, 0, 0, 0, 0, 0, 0, 7, 1]);
        mdl[MDL_DRAW_XLU..MDL_DRAW_XLU + 17]
            .copy_from_slice(&[4, 0, 0, 0, 0, 0, 0, 7, 4, 0, 1, 0, 1, 0, 1, 3, 1]);
    }

    if let Some(vertex_colors) = vertex_colors {
        let dir = mdl.len();
        let array = dir + 0x40;
        mdl.resize(array + 0x40, 0);
        let size = mdl.len() as u32;
        set_archive_words(&mut mdl, 4, &[size]);
        set_archive_words(&mut mdl, 0x20, &[dir as u32]);
        set_archive_words(&mut mdl, dir, &[40, 1, 0xffff_0000, 0x0001_0000]);
        set_archive_words(&mut mdl, dir + 36, &[(array - dir) as u32]);
        set_archive_words(
            &mut mdl,
            array,
            &[
                0x40,
                (-(array as i32)) as u32,
                0x20,
                0,
                0,
                1,
                5,
                0x0400_0002,
            ],
        );
        mdl[array + 0x20..array + 0x28].copy_from_slice(vertex_colors.as_flattened());
    }

    if let Some(second_uv) = second_uv {
        assert_eq!(mdl.len(), MDL_SECOND_UV);
        mdl.resize(MDL_SECOND_UV + 0x60, 0);
        let size = mdl.len() as u32;
        set_archive_words(&mut mdl, 4, &[size]);
        set_archive_words(&mut mdl, 0x240, &[56, 2]);
        set_archive_words(&mut mdl, 0x274, &[(MDL_SECOND_UV - 0x240) as u32]);
        set_archive_words(
            &mut mdl,
            MDL_SECOND_UV,
            &[
                0x60,
                (-(MDL_SECOND_UV as i32)) as u32,
                0x40,
                0,
                1,
                1,
                3,
                0x0304_0002,
            ],
        );
        for (dst, n) in mdl[MDL_SECOND_UV + 0x40..MDL_SECOND_UV + 0x48]
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(second_uv.as_flattened())
        {
            *dst = n.to_be_bytes();
        }
    }

    if compound_pose {
        assert!(with_draws && mdl.len() == MDL_POSE_ROOT && second_palette.is_none());
        mdl.resize(MDL_COMPOUND_TREE + 16, 0);
        set_archive_words(&mut mdl, 4, &[(MDL_COMPOUND_TREE + 16) as u32]);
        set_archive_words(&mut mdl, 0x38, &[(MDL_SHAPES + 8) as u32]);
        set_archive_words(&mut mdl, 0x54, &[2]); // Maya scaling.
        set_archive_words(&mut mdl, 0x68, &[3]);
        set_archive_words(&mut mdl, 0x8c, &[3, 2, 0, 1]);
        mdl[MDL_COMPOUND_TREE..].copy_from_slice(&[2, 0, 2, 0, 0, 2, 0, 1, 0, 0, 2, 0, 0, 0, 2, 1]);
    }

    let material_at = if second_palette.is_some() {
        assert_eq!(mdl.len(), MDL_SECOND_UV + 0x60);
        let start = mdl.len();
        mdl.resize(start + 0x600, 0);
        let size = mdl.len() as u32;
        set_archive_words(&mut mdl, 4, &[size]);
        BRRES_TWO_MAP_MATERIAL_AT
    } else {
        BRRES_MATERIAL_AT
    };

    // Separate MDL0, TEX0 and PLT0 members in the U8 file `shapes.brres`.
    let mut brres = vec![0; BRRES_MODEL_AT];
    brres.extend(mdl);
    let tex_at = brres.len();
    brres.resize(tex_at + 0x40, 0);
    brres.extend(pixels);
    let tex_size = (brres.len() - tex_at) as u32;
    let palette_at = brres.len();
    let palette_size = 0x40 + colors.len().next_multiple_of(32);
    brres.resize(palette_at + 0x40, 0);
    brres.extend_from_slice(colors);
    brres.resize(palette_at + palette_size, 0xff);
    let decoy_at = brres.len();
    brres.resize(decoy_at + 0x60, 0);
    brres[decoy_at + 0x40..decoy_at + 0x44]
        .copy_from_slice(&second_palette.unwrap_or([0x83, 0xe0, 0xff, 0xe0]));
    let mut name = |raw: &[u8]| {
        let at = brres.len() + 4;
        brres.extend((raw.len() as u32).to_be_bytes());
        brres.extend(raw);
        brres.push(0);
        brres.resize(brres.len().next_multiple_of(4), 0);
        at
    };
    let group_name = name(b"3DModels(NW4R)");
    let model_name = name(b"fin-\xff");
    let tex_group_name = name(b"Textures(NW4R)");
    let tex_name = name(b"ink-\xfe");
    let palette_group_name = name(b"Palettes(NW4R)");
    let palette_name = name(b"dye-\xff");
    let material_name = name(b"coat-\xfd");
    let decoy_material_name = name(b"under-\xfb");
    if with_draws {
        let tree = name(b"NodeTree");
        let opa = name(b"DrawOpa");
        let xlu = name(b"DrawXlu");
        let bones = [
            (name(b"rig-a"), MDL_BONE_0),
            (name(b"rig-b"), MDL_BONE_1),
            (
                if compound_pose { name(b"rig-root") } else { 0 },
                MDL_POSE_ROOT,
            ),
        ];
        let bones = &bones[..if compound_pose { 3 } else { 2 }];
        let node_tree = if compound_pose {
            MDL_COMPOUND_TREE
        } else {
            MDL_NODE_TREE
        };
        let shapes = [name(b"plate-a"), name(b"plate-b")];
        for (directory, entries) in [
            (
                MDL_DEFS,
                &[(tree, node_tree), (opa, MDL_DRAW_OPA), (xlu, MDL_DRAW_XLU)][..],
            ),
            (MDL_BONES, bones),
            (
                if compound_pose {
                    MDL_SHAPES + 8
                } else {
                    MDL_SHAPES
                },
                &[(shapes[0], 0x180), (shapes[1], MDL_SHAPE_1)][..],
            ),
        ] {
            let base = BRRES_MODEL_AT + directory;
            let count = entries.len() as u32;
            set_archive_words(
                &mut brres,
                base,
                &[24 + 16 * count, count, 0xffff_0000, 0x0001_0000],
            );
            for (i, &(name, target)) in entries.iter().enumerate() {
                set_archive_words(
                    &mut brres,
                    base + 32 + 16 * i,
                    &[
                        (name - base) as u32,
                        (target as i32 - directory as i32) as u32,
                    ],
                );
            }
        }
        for (i, &(name, bone)) in bones.iter().enumerate() {
            let start = BRRES_MODEL_AT + bone;
            let matrix_slot = if compound_pose {
                [1, 2, 0][i]
            } else {
                1 - i as u32
            };
            set_archive_words(
                &mut brres,
                start,
                &[
                    0xd0,
                    (-(bone as i32)) as u32,
                    (name - start) as u32,
                    i as u32,
                    matrix_slot,
                    0x100,
                ],
            );
        }
        if compound_pose {
            let compound_nodes = [
                (
                    MDL_BONE_0,
                    0x024,
                    [0.5_f32, 1.0, 0.5],
                    [2.0_f32, 1.0, 0.125],
                    MDL_BONE_1,
                ),
                (
                    MDL_BONE_1,
                    0x144,
                    [0.5_f32, 2.0, 2.0],
                    [2.0_f32, 1.0, 0.0],
                    MDL_POSE_ROOT,
                ),
                (
                    MDL_POSE_ROOT,
                    0x024,
                    [2.0_f32, 1.0, 1.0],
                    [-7.0_f32, -1.0, 0.125],
                    0,
                ),
            ];
            for (bone, flags, scale, translation, parent) in compound_nodes {
                let start = BRRES_MODEL_AT + bone;
                set_archive_words(&mut brres, start + 0x14, &[flags]);
                set_archive_words(&mut brres, start + 0x20, &scale.map(f32::to_bits));
                set_archive_words(&mut brres, start + 0x38, &translation.map(f32::to_bits));
                if parent != 0 {
                    set_archive_words(&mut brres, start + 0x5c, &[(parent - bone) as u32]);
                    set_archive_words(
                        &mut brres,
                        BRRES_MODEL_AT + parent + 0x60,
                        &[(bone as i32 - parent as i32) as u32],
                    );
                }
            }
        }
    }
    brres.resize(brres.len().next_multiple_of(32), 0);
    let size = brres.len() as u32;
    set_archive_words(
        &mut brres,
        0,
        &[0x6272_6573, 0xfeff_0000, size, 0x0010_0005],
    );
    set_archive_words(&mut brres, 0x10, &[0x726f_6f74, 0xd8]);
    set_archive_words(&mut brres, 0x18, &[72, 3, 0xffff_0000, 0x0001_0000]);
    set_archive_words(&mut brres, 0x38, &[(group_name - 0x18) as u32, 0x48]);
    set_archive_words(&mut brres, 0x48, &[(tex_group_name - 0x18) as u32, 0x70]);
    set_archive_words(
        &mut brres,
        0x58,
        &[(palette_group_name - 0x18) as u32, 0x98],
    );
    for (dir, name, member) in [(0x60, model_name, BRRES_MODEL_AT), (0x88, tex_name, tex_at)] {
        set_archive_words(&mut brres, dir, &[40, 1, 0xffff_0000, 0x0001_0000]);
        set_archive_words(
            &mut brres,
            dir + 32,
            &[(name - dir) as u32, (member - dir) as u32],
        );
    }
    set_archive_words(&mut brres, 0xb0, &[56, 2, 0xffff_0000, 0x0001_0000]);
    set_archive_words(
        &mut brres,
        0xd0,
        &[(tex_name - 0xb0) as u32, (decoy_at - 0xb0) as u32],
    );
    set_archive_words(
        &mut brres,
        0xe0,
        &[(palette_name - 0xb0) as u32, (palette_at - 0xb0) as u32],
    );
    set_archive_words(
        &mut brres,
        BRRES_MODEL_AT + 12,
        &[(-(BRRES_MODEL_AT as i32)) as u32],
    );
    set_archive_words(
        &mut brres,
        BRRES_MODEL_AT + 0x48,
        &[(model_name - BRRES_MODEL_AT) as u32],
    );
    set_archive_words(
        &mut brres,
        tex_at,
        &[
            0x5445_5830,
            tex_size,
            3,
            (-(tex_at as i32)) as u32,
            0x40,
            (tex_name - tex_at) as u32,
            u32::from(gx::texture::is_paletted(format)),
            0x0008_0008,
            format,
            1,
        ],
    );
    set_archive_words(
        &mut brres,
        palette_at,
        &[
            0x504c_5430,
            palette_size as u32,
            1,
            (-(palette_at as i32)) as u32,
            0x40,
            (palette_name - palette_at) as u32,
            2,
            ((colors.len() / 2) as u32) << 16,
        ],
    );
    set_archive_words(
        &mut brres,
        decoy_at,
        &[
            0x504c_5430,
            0x60,
            1,
            (-(decoy_at as i32)) as u32,
            0x40,
            (tex_name - decoy_at) as u32,
            2,
            0x0002_0000,
        ],
    );
    let directory = BRRES_MATERIAL_DIR;
    set_archive_words(&mut brres, directory, &[56, 2, 0xffff_0000, 0x0001_0000]);
    for (i, (material_at, name, palette, wrap_s)) in [
        (BRRES_DECOY_MATERIAL_AT, decoy_material_name, tex_name, 1),
        (material_at, material_name, palette_name, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let paired = i == 1 && second_palette.is_some();
        let display_list_at = if paired { 0x480 } else { 0x460 };
        set_archive_words(
            &mut brres,
            directory + 32 + 16 * i,
            &[(name - directory) as u32, (material_at - directory) as u32],
        );
        set_archive_words(
            &mut brres,
            material_at,
            &[
                display_list_at + 0x180,
                (-(material_at as i32 - BRRES_MODEL_AT as i32)) as u32,
                (name - material_at) as u32,
                i as u32,
            ],
        );
        set_archive_words(
            &mut brres,
            material_at + 0x2c,
            &[if paired { 2 } else { 1 }, 0x418, 0, 0, display_list_at],
        );
        let sampler_at = material_at + 0x418;
        let palette_offset = if gx::texture::is_paletted(format) {
            (palette - sampler_at) as u32
        } else {
            0
        };
        set_archive_words(
            &mut brres,
            sampler_at,
            &[
                (tex_name - sampler_at) as u32,
                palette_offset,
                0,
                0,
                0,
                0,
                wrap_s,
            ],
        );
        if paired {
            let second = sampler_at + 0x34;
            set_archive_words(
                &mut brres,
                second,
                &[
                    (tex_name - second) as u32,
                    (tex_name - second) as u32,
                    0,
                    0,
                    1,
                    1,
                    1,
                ],
            );
        }
    }

    let names = b"\0shapes.brres\0";
    let mut u8 = vec![0; 96];
    set_archive_words(
        &mut u8,
        0,
        &[0x55aa_382d, 32, (24 + names.len()) as u32, 96],
    );
    set_archive_words(&mut u8, 32, &[0x0100_0000, 0, 2, 1, 96, size]);
    u8[56..56 + names.len()].copy_from_slice(names);
    u8.extend(brres);
    u8
}

#[test]
fn transformed_layout_quad_matches_textured_fifo_pixels() {
    use gx::host_layout::{Quad, TransformedQuad, Viewport};
    use gx::{Cmd, Output, Rect};

    let Some(mut fifo) = rig() else { return };
    let mut texels = [0u8; 64];
    for (i, texel) in texels.iter_mut().enumerate() {
        *texel = 16 + 20 * (i % 8) as u8 + 8 * (i / 8) as u8;
    }
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&texels);
    let mut stream = setup();
    texture(&mut stream, 0, TEX0, 1);
    // Direct ST f32, passed through XF's identity matrix from source TEX0.
    stream
        .cp(0x60, 1)
        .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22));
    stream.xf(0x103F, &[1]).xf(0x1040, &[5 << 7]);
    stream.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    stream.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    stream.bp(0x40, 1 | (7 << 1) | 0x10);
    stream.bp(0x20, (36 + 342) | ((32 + 342) << 12));
    stream.bp(0x21, (83 + 342) | ((95 + 342) << 12));

    stream.0.extend([0x80, 0x00, 0x04]);
    for ([x, y], [u, v]) in [
        ([60.125f32, 24.0], [0.0f32, 0.0]),
        ([108.125, 72.0], [1.0, 0.0]),
        ([76.125, 104.0], [1.0, 1.0]),
        ([28.125, 56.0], [0.0, 1.0]),
    ] {
        for coord in [x, y, 0.5] {
            stream.0.extend(coord.to_be_bytes());
        }
        stream.0.extend([255; 4]);
        for coord in [u, v] {
            stream.0.extend(coord.to_be_bytes());
        }
    }
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(draw)] = reference.cmds.as_slice() else {
        panic!("expected one textured FIFO quad");
    };
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();
    for (x, y, value, depth) in [
        (31, 56, 0, 0xff_ffff),
        (33, 56, 72, 0x80_0000),
        (55, 34, 0, 0xff_ffff),
        (60, 42, 52, 0x80_0000),
        (95, 64, 136, 0x80_0000),
        (96, 64, 0, 0xff_ffff),
        (64, 82, 164, 0x80_0000),
        (64, 84, 0, 0xff_ffff),
    ] {
        assert_eq!(
            px(&expected, x, y),
            [value, value, value, 255],
            "color at ({x}, {y})"
        );
        assert_eq!(expected.depth[y * 640 + x], depth, "depth at ({x}, {y})");
    }

    let viewport = Viewport {
        logical_size: [96.0; 2],
        pixels: Rect {
            x: 32,
            y: 36,
            w: 96,
            h: 96,
        },
    };
    let crop = Rect {
        x: 24,
        y: 28,
        w: 72,
        h: 56,
    };
    let placed = TransformedQuad {
        quad: Quad {
            bounds: [[0.0; 2], [48.0, 32.0]],
            uv: [[0.0; 2], [1.0; 2]],
            color: [1.0; 4],
            depth: 0.5,
        },
        local_to_viewport: [[1.0, -1.0, 28.125], [1.0, 1.0, -12.0]],
    };
    let render_quad = |placed, crop, expected_scissor| {
        let mut native = Output {
            new_textures: reference.new_textures.clone(),
            ..Output::default()
        };
        native
            .append_transformed_layout_quad(
                viewport,
                placed,
                reference.shadings[draw.shading as usize],
                draw.raster,
                crop,
            )
            .unwrap();
        let [Cmd::Draw(native_draw)] = native.cmds.as_slice() else {
            panic!("expected one transformed quad draw");
        };
        assert_eq!(native_draw.scissor, expected_scissor);
        let mut host = rig().expect("reference renderer was available");
        host.r
            .render(&native, &native.vertices, true, 0, 0, 0)
            .unwrap();
        host.r.efb_snapshot().unwrap()
    };
    let actual = render_quad(placed, crop, draw.scissor);
    assert!(
        actual.color == expected.color,
        "transformed quad and FIFO colors differ"
    );
    assert!(
        actual.depth == expected.depth,
        "transformed quad and FIFO depths differ"
    );

    let unrotated = render_quad(
        TransformedQuad {
            local_to_viewport: [[1.0, 0.0, 28.125], [0.0, 1.0, -12.0]],
            ..placed
        },
        crop,
        draw.scissor,
    );
    assert_eq!(px(&unrotated, 95, 64), [0, 0, 0, 255]);
    assert_eq!(unrotated.depth[64 * 640 + 95], 0xff_ffff);
    let unclipped = render_quad(placed, viewport.pixels, viewport.pixels);
    assert_eq!(px(&unclipped, 96, 64), [136, 136, 136, 255]);
    assert_eq!(unclipped.depth[64 * 640 + 96], 0x80_0000);
}

#[test]
fn affine_layout_panes_match_reflected_fifo_child() {
    use gx::host_layout::{AffinePane, PaneQuad, Quad, Viewport};
    use gx::host_rlyt::{Material, PictureLayout};
    use gx::{Cmd, Output, Rect};

    let Some(mut fifo) = rig() else { return };
    let texels: [u8; 64] = std::array::from_fn(|i| 16 + 20 * (i % 8) as u8 + 8 * (i / 8) as u8);
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&texels);
    let mut stream = setup();
    texture(&mut stream, 0, TEX0, 1);
    stream
        .cp(0x60, 1)
        .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22));
    stream.xf(0x103F, &[1]).xf(0x1040, &[5 << 7]);
    stream.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    stream.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    stream.bp(0x40, 1 | (7 << 1) | 0x10);
    stream.bp(0x20, (56 + 342) | ((46 + 342) << 12));
    stream.bp(0x21, (107 + 342) | ((109 + 342) << 12));
    // Final corners and direct ST in reflected winding.
    stream.0.extend([0x80, 0x00, 0x04]);
    for ([x, y], [u, v]) in [
        ([120.125f32, 94.0], [0.0f32, 0.0]),
        ([72.125, 46.0], [1.0, 0.0]),
        ([40.125, 78.0], [1.0, 1.0]),
        ([88.125, 126.0], [0.0, 1.0]),
    ] {
        for coord in [x, y, 0.5] {
            stream.0.extend(coord.to_be_bytes());
        }
        stream.0.extend([255; 4]);
        for coord in [u, v] {
            stream.0.extend(coord.to_be_bytes());
        }
    }
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(draw)] = reference.cmds.as_slice() else {
        panic!("expected one reflected FIFO quad");
    };
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();
    for (x, y, value, depth) in [
        (45, 79, 0, 0xff_ffff),
        (46, 79, 212, 0x80_0000),
        (80, 55, 0, 0xff_ffff),
        (80, 56, 136, 0x80_0000),
        (80, 80, 120, 0x80_0000),
        (88, 107, 76, 0x80_0000),
        (88, 108, 0, 0xff_ffff),
        (109, 88, 36, 0x80_0000),
        (110, 88, 0, 0xff_ffff),
    ] {
        assert_eq!(
            px(&expected, x, y),
            [value, value, value, 255],
            "color at ({x}, {y})"
        );
        assert_eq!(expected.depth[y * 640 + x], depth, "depth at ({x}, {y})");
    }

    let viewport = Viewport {
        logical_size: [96.0; 2],
        pixels: Rect {
            x: 32,
            y: 36,
            w: 96,
            h: 96,
        },
    };
    let parent = AffinePane {
        parent: None,
        local_to_parent: [[1.0, -1.0, 64.125], [1.0, 1.0, 10.0]],
        scissor: Some(Rect {
            x: 46,
            y: 44,
            w: 70,
            h: 64,
        }),
        visible: true,
        opacity: 1.0,
        children_inherit_opacity: true,
        content: None,
    };
    let child = AffinePane {
        parent: Some(0),
        local_to_parent: [[-1.0, 0.0, 36.0], [0.0, 1.0, 12.0]],
        scissor: Some(Rect {
            x: 36,
            y: 56,
            w: 74,
            h: 62,
        }),
        content: Some(PaneQuad {
            quad: Quad {
                bounds: [[0.0; 2], [48.0, 32.0]],
                uv: [[0.0; 2], [1.0; 2]],
                color: [1.0; 4],
                depth: 0.5,
            },
            shading: &reference.shadings[draw.shading as usize],
            raster: draw.raster,
        }),
        ..parent
    };
    let render_panes = |parent| {
        let mut native = Output {
            new_textures: reference.new_textures.clone(),
            ..Output::default()
        };
        native
            .append_affine_layout_panes(viewport, &[parent, child], viewport.pixels)
            .unwrap();
        let [Cmd::Draw(native_draw)] = native.cmds.as_slice() else {
            panic!("expected one transformed child draw");
        };
        assert_eq!(native_draw.scissor, draw.scissor);
        let mut host = rig().expect("reference renderer was available");
        host.r
            .render(&native, &native.vertices, true, 0, 0, 0)
            .unwrap();
        host.r.efb_snapshot().unwrap()
    };
    let actual = render_panes(parent);
    assert!(
        actual.color == expected.color,
        "affine pane and FIFO colors differ"
    );
    assert!(
        actual.depth == expected.depth,
        "affine pane and FIFO depths differ"
    );

    let layout = PictureLayout::parse(&reflected_child_rlyt()).unwrap();
    let mut parsed = Output {
        new_textures: reference.new_textures.clone(),
        ..Output::default()
    };
    layout
        .append_to(
            &mut parsed,
            viewport.pixels,
            draw.scissor,
            &[Material {
                shading: reference.shadings[draw.shading as usize],
                raster: draw.raster,
            }],
            0.5,
        )
        .unwrap();
    let mut reader = rig().expect("reference renderer was available");
    reader
        .r
        .render(&parsed, &parsed.vertices, true, 0, 0, 0)
        .unwrap();
    let actual = reader.r.efb_snapshot().unwrap();
    assert!(
        actual.color == expected.color,
        "RLYT picture and FIFO colors differ"
    );
    assert!(
        actual.depth == expected.depth,
        "RLYT picture and FIFO depths differ"
    );

    let without_parent_pose = render_panes(AffinePane {
        local_to_parent: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        ..parent
    });
    assert_eq!(px(&without_parent_pose, 80, 80), [0, 0, 0, 255]);
    assert_eq!(without_parent_pose.depth[80 * 640 + 80], 0xff_ffff);
}

fn reflected_child_rlyt() -> Vec<u8> {
    // Each section body is authored in the resource's Y-up coordinate system.
    let mut canvas = vec![0; 4];
    canvas.extend(96.0f32.to_be_bytes());
    canvas.extend(96.0f32.to_be_bytes());
    let mut material = vec![0; 72];
    material[1] = 1;
    material[4..8].copy_from_slice(&16u32.to_be_bytes());
    let pane = |flags, tx, ty, rz, sx, sy, width, height| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[flags, 0, 255]);
        for v in [tx, ty, 0.0f32, 0.0, 0.0, rz, sx, sy, width, height] {
            body.extend(v.to_be_bytes());
        }
        body
    };
    let scale = std::f32::consts::SQRT_2;
    let group = pane(3, 64.125, -10.0, -45.0, scale, scale, 0.0, 0.0);
    let mut picture = pane(1, 36.0, -12.0, 0.0, -1.0, 1.0, 48.0, 32.0);
    picture.extend([255; 16]);
    picture.extend([0, 0, 1, 0]);
    for v in [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0] {
        picture.extend(v.to_be_bytes());
    }
    rlyt_sections([
        (b"lyt1", canvas),
        (b"mat1", material),
        (b"pan1", group),
        (b"pas1", Vec::new()),
        (b"pic1", picture),
        (b"pae1", Vec::new()),
    ])
}

#[test]
fn rlyt_and_tpl_match_blended_fifo_pixels() {
    let Some(mut fifo) = rig() else { return };
    let row = [240, 240, 240, 240, 128, 128, 128, 128];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&row.repeat(8));
    let rgba = [128, 160, 224, 128];
    let mut stream = setup();
    texture(&mut stream, 0, TEX0, 1);
    texgen(&mut stream);
    stream.bp(0x80, 1); // repeat S, clamp T, nearest min/mag
    stream.bp(0x00, 0x11).bp(0x28, 0x40);
    stream.bp(0xC0, 0x8_f8af).bp(0xC1, 0x8_f2f0);
    stream.bp(0x41, 0xf4a9).bp(0x40, 0x1f);
    stream.quad(48.0, 8.0, 128.0, 40.0, 0.25, rgba);
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let [texture] = reference.new_textures.as_slice() else {
        panic!("expected one FIFO texture upload");
    };
    let fifo_texture_id = texture.id;
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();

    let dark = [17, 21, 29, 255];
    let bright = [57, 72, 100, 255];
    for (x, color, depth) in [
        (47, [0, 0, 0, 255], 0xff_ffff),
        (63, dark, 0x40_0000),
        (64, bright, 0x40_0000),
        (95, bright, 0x40_0000),
        (96, dark, 0x40_0000),
        (128, [0, 0, 0, 255], 0xff_ffff),
    ] {
        assert!(near(px(&expected, x, 20), color), "FIFO color at x={x}");
        assert_eq!(expected.depth[20 * 640 + x], depth, "FIFO depth at x={x}");
    }

    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 1, 0, 0, 0, 64]);
    // Mirror S and linear filtering in the TPL. RLYT supplies its own sampler.
    tpl[35] = 2;
    tpl[43] = 1;
    tpl[47] = 1;
    tpl.extend(row.repeat(8));
    let mut render_layout = |wrap_s: u8| {
        let (snapshot, native_id) = render_tpl_picture(&mut fifo.gpu, &tpl, wrap_s, rgba);
        assert!(native_id > fifo_texture_id);
        snapshot
    };
    let repeat = render_layout(1);
    assert!(
        repeat.color == expected.color,
        "RLYT and FIFO colors differ"
    );
    assert!(
        repeat.depth == expected.depth,
        "RLYT and FIFO depths differ"
    );
    let clamp = render_layout(0);
    assert!(near(px(&clamp, 64, 20), dark));
    assert_ne!(px(&clamp, 64, 20), px(&repeat, 64, 20));
    assert!(clamp.depth == expected.depth);
}

#[test]
fn authored_rlyt_tpl_mips_match_fifo_level_selection() {
    use gx::texture::{C4, RGB565};
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive;
    use gx::{sh, Cmd, Raster, Rect};

    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let placements = [(64.0f32, 64.0f32), (144.0, 16.0), (176.0, 8.0)];
    let layout = |min_bits: u8| {
        let [canvas, textures, mut material] = modulate_picture_sections(2);
        material[74] = min_bits | 2; // mirrored S, authored minification
        let picture = |(x, span): (f32, f32)| {
            let mut pane = vec![0; 28];
            pane[..3].copy_from_slice(&[1, 0, 255]);
            for value in [x, -64.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, span, span] {
                pane.extend(value.to_be_bytes());
            }
            pane.extend([255; 16]);
            pane.extend([0, 0, 1, 0]);
            for value in [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0] {
                pane.extend(value.to_be_bytes());
            }
            pane
        };
        let [large, medium, small] = placements.map(picture);
        let mut root = vec![0; 68];
        root[..3].copy_from_slice(&[1, 0, 255]);
        root[52..56].copy_from_slice(&1.0f32.to_be_bytes());
        root[56..60].copy_from_slice(&1.0f32.to_be_bytes());
        rlyt_sections([
            (b"lyt1", canvas),
            (b"txl1", textures),
            (b"mat1", material),
            (b"pan1", root),
            (b"pas1", Vec::new()),
            (b"pic1", large),
            (b"pic1", medium),
            (b"pic1", small),
            (b"pae1", Vec::new()),
        ])
    };
    const RAM_IMAGE: u32 = 0x4000;
    let palette = [0xf8, 0, 0x07, 0xe0, 0, 0x1f];
    for format in [RGB565, C4] {
        let Some(mut fifo) = rig() else { return };
        let indexed = format == C4;
        let encoded = if indexed {
            [vec![0; 2048], vec![0x11; 512], vec![0x22; 128]].concat()
        } else {
            [
                [0xf8, 0].repeat(64 * 64),
                [0x07, 0xe0].repeat(32 * 32),
                [0, 0x1f].repeat(16 * 16),
            ]
            .concat()
        };
        fifo.mem
            .ram_mut(0x8000_0000 + RAM_IMAGE, encoded.len())
            .unwrap()
            .copy_from_slice(&encoded);
        let mut stream = setup();
        stream
            .cp(0x60, 1)
            .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22))
            .xf(0x103f, &[1])
            .xf(0x1040, &[5 << 7])
            .bp(0x80, 0x122) // mirrored S, nearest texel and nearest mip
            .bp(0x84, 0x2000)
            .bp(0x88, 63 | (63 << 10) | (format << 20))
            .bp(0x94, RAM_IMAGE >> 5)
            .bp(0x30, 63)
            .bp(0x31, 63)
            .bp(0x00, 0x11)
            .bp(0x28, 0x40)
            .bp(0xc0, 0x8_f8af)
            .bp(0xc1, 0x8_f2f0)
            .bp(0x41, 0xf4a9)
            .bp(0x40, 0x1f);
        if indexed {
            fifo.mem
                .ram_mut(0x8000_0000 + TEX1, palette.len())
                .unwrap()
                .copy_from_slice(&palette);
            stream.bp(0x64, TEX1 >> 5).bp(0x65, 0x100 | (1 << 10));
            stream.bp(0x98, 0x100 | (1 << 10));
        }
        for (x, span) in placements {
            stream.0.extend([0x80, 0, 4]);
            for ([x, y], uv) in [
                ([x, 64.0], [0.0f32, 0.0]),
                ([x + span, 64.0], [1.0, 0.0]),
                ([x + span, 64.0 + span], [1.0, 1.0]),
                ([x, 64.0 + span], [0.0, 1.0]),
            ] {
                for value in [x, y, 0.25] {
                    stream.0.extend(value.to_be_bytes());
                }
                stream.0.extend([255; 4]);
                for value in uv {
                    stream.0.extend(value.to_be_bytes());
                }
            }
        }
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        let reference = fifo.gpu.take_output();
        fifo.r
            .render(&reference, &reference.vertices, true, 0, 0, 0)
            .unwrap();
        let expected = fifo.r.efb_snapshot().unwrap();
        let colors = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]];
        for ((x, _), color) in placements.into_iter().zip(colors) {
            assert_eq!(px(&expected, x as usize + 2, 66), color);
            assert_eq!(expected.depth[66 * 640 + x as usize + 2], 0x40_0000);
        }

        let offset = if indexed { 96 } else { 64 };
        let mut tpl = vec![0; offset];
        tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
        tpl[20..32].copy_from_slice(&[0, 64, 0, 64, 0, 0, 0, format as u8, 0, 0, 0, offset as u8]);
        tpl[43] = 1; // TPL says linear only, while the material chooses mip sampling
        tpl[47] = 1;
        tpl[54] = 2;
        if indexed {
            tpl[19] = 56;
            tpl[57] = 3;
            tpl[63] = 1;
            tpl[64..68].copy_from_slice(&((offset + encoded.len()) as u32).to_be_bytes());
        }
        tpl.extend(&encoded);
        if indexed {
            tpl.extend(palette);
        }

        let mut host = rig().expect("reference renderer was available");
        let mut gpu = GpuPort::default();
        gpu.start_thread(host.mem.view(), || {});
        for (min_bits, expected_key) in [(4, 0x20_0122), (0x1c, 2)] {
            let packed = picture_archive(&layout(min_bits), &tpl);
            let archive = Archive::parse(&packed).unwrap();
            let loaded = gpu
                .load_rlyt_layout(
                    &archive,
                    b"pack/blyt/plate.brlyt",
                    b"pack",
                    Raster {
                        blend: 8,
                        zmode: 0x1f,
                        cull: 0,
                        efb_alpha: true,
                    },
                )
                .unwrap();
            assert!(gpu.submit_rlyt_layout(&loaded, efb, efb, 0.25).unwrap());
            gpu.release_rlyt_layout(loaded);
            let native = gpu.take_output();
            let [texture] = native.new_textures.as_slice() else {
                panic!("expected one TPL mip chain");
            };
            assert_eq!(texture.levels, reference.new_textures[0].levels);
            assert_eq!(native.draw_ops, 3);
            assert!(native.evicted.is_empty());
            for cmd in &native.cmds {
                let Cmd::Draw(draw) = cmd else {
                    panic!("expected a picture draw")
                };
                assert_eq!(
                    native.shadings[draw.shading as usize].0[sh::SAMPLER],
                    expected_key
                );
            }
            host.r
                .render(&native, &native.vertices, true, 0, 0, 0)
                .unwrap();
            let observed = host.r.efb_snapshot().unwrap();
            if min_bits == 4 {
                assert!(observed.color == expected.color, "format {format}");
            } else {
                assert_eq!(px(&observed, 178, 66), colors[0]);
                assert_ne!(px(&observed, 178, 66), px(&expected, 178, 66));
            }
            assert!(observed.depth == expected.depth, "format {format}");
            let id = texture.id;
            gpu.recycle(native);
            let retired = gpu.take_output();
            assert_eq!(retired.evicted, [id]);
            host.r.evict(&retired.evicted);
        }
    }
}

#[test]
fn single_frame_rlyt_window_matches_ordered_fifo_and_xfb() {
    assert_single_frame_window(WindowMaterial::Standard);
}

#[test]
fn rlyt_authored_texture_srt_matches_xf_on_clipped_window() {
    assert_single_frame_window(WindowMaterial::TextureTransform);
}

#[test]
fn rlyt_authored_material_colors_match_fifo_on_nested_window() {
    assert_single_frame_window(WindowMaterial::RegisterColor);
}

#[test]
fn rlyt_authored_mixed_channels_match_fifo_on_nested_window() {
    for transparent in [false, true] {
        assert_single_frame_window(WindowMaterial::MixedChannels { transparent });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WindowMaterial {
    Standard,
    TextureTransform,
    RegisterColor,
    MixedChannels { transparent: bool },
}

fn assert_single_frame_window(material: WindowMaterial) {
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{host_rlyt, texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x5000;
    let Some(mut fifo) = rig() else { return };
    let transform_uv = material == WindowMaterial::TextureTransform;
    let mixed = matches!(material, WindowMaterial::MixedChannels { .. });
    let transparent = material == WindowMaterial::MixedChannels { transparent: true };
    let register_color = material == WindowMaterial::RegisterColor || mixed;
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let clip = Rect {
        x: 63,
        y: 63,
        w: 28,
        h: 26,
    };
    let texels = [
        [0xf8, 0].repeat(16),
        [0x07, 0xe0].repeat(16),
        [0, 0x1f].repeat(16),
        [0xff, 0xff].repeat(16),
    ]
    .concat();
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let mut before = setup();
    before
        .cp(0x60, 0)
        .bp(0x40, 0x1f)
        .quad(0.0, 0.0, 640.0, 528.0, 1.0, [0, 0, 0, 255]);
    before
        .bp(0x20, (342 + 63) | ((342 + 63) << 12))
        .bp(0x21, (342 + 88) | ((342 + 90) << 12));
    let mut tex_mtx = Stream(Vec::new());
    if transform_uv {
        // +90 degrees after scale (0.5, 2), about (0.5, 0.5),
        // followed by translation (0.125, 0.1875). Load GX's raw rows.
        tex_mtx.xf(
            120,
            &[0.0f32, -2.0, 0.0, 1.625, 0.5, 0.0, 0.0, 0.4375].map(f32::to_bits),
        );
    }
    let mut window_fifo = Stream(Vec::new());
    window_fifo
        .cp(0x60, 1)
        .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22))
        .xf(0x1018, &[if transform_uv { 30 << 6 } else { 0 }])
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7]);
    if mixed {
        window_fifo
            .xf(0x100e, &[0]) // Content starts with RGB from the material register.
            .xf(0x1010, &[1]); // Alpha from the vertex.
    } else if register_color {
        window_fifo
            .cp(0x50, 1 << 9) // Positions and UV only.
            .xf(0x100e, &[0]) // Unlit RGB from material register.
            .xf(0x1010, &[0]); // Unlit alpha from material register.
    }
    texture(&mut window_fifo, 0, TEX0, RGB565);
    window_fifo
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9)
        .bp(0x40, 0x1f);
    let (window_color, frame_color) = if mixed {
        // The unused register alpha is deliberately different from the
        // selected vertex alpha. The frame's unused register RGB is tinted.
        (
            [40, 100, 220, 109],
            [224, 192, 64, if transparent { 0 } else { 59 }],
        )
    } else if register_color {
        // Global pane alpha = floor(192 * 160 / 255) = 120. XF gets
        // floor(175 * 120 / 255) = 82 and floor(127 * 120 / 255) = 59.
        ([40, 100, 220, 82], [224, 192, 64, 59])
    } else {
        ([255, 0, 255, 128], [255, 255, 255, 128])
    };
    let quads = [
        ([68.0f32, 68.0, 88.0, 84.0], [0.875f32; 4], window_color),
        ([64.0, 64.0, 84.0, 72.0], [0.0, 0.0, 2.5, 1.0], frame_color),
        ([84.0, 64.0, 92.0, 80.0], [1.0, 0.0, 0.0, 2.0], frame_color),
        ([72.0, 80.0, 92.0, 88.0], [2.5, 1.0, 0.0, 0.0], frame_color),
        ([64.0, 72.0, 72.0, 88.0], [0.0, 2.0, 1.0, 0.0], frame_color),
    ];
    for (index, ([x0, y0, x1, y1], [u0, v0, u1, v1], rgba)) in quads.into_iter().enumerate() {
        if index == 1 {
            window_fifo.bp(0x80, 5); // The border repeats on both axes.
            if mixed {
                window_fifo
                    .xf(0x100e, &[1]) // Vertex RGB in the frame.
                    .xf(0x1010, &[0]); // Frame alpha from the register.
                if transparent {
                    window_fifo.bp(0xf3, (7 << 16) | (7 << 19));
                }
            }
        }
        if transparent && index == 0 {
            window_fifo.bp(0xf3, (4 << 16) | (7 << 19)); // Content rejects zero alpha.
        }
        if register_color && index < 2 {
            window_fifo.xf(0x100c, &[u32::from_be_bytes(rgba)]);
        }
        window_fifo.0.extend([0x80, 0, 4]);
        for ([x, y], uv) in [
            ([x0, y0], [u0, v0]),
            ([x1, y0], [u1, v0]),
            ([x1, y1], [u1, v1]),
            ([x0, y1], [u0, v1]),
        ] {
            for value in [x, y, 0.25] {
                window_fifo.0.extend(value.to_be_bytes());
            }
            if mixed {
                window_fifo.0.extend(if index == 0 {
                    [255, 0, 255, if transparent { 0 } else { 82 }]
                } else {
                    [255, 255, 255, 120]
                });
            } else if !register_color {
                window_fifo.0.extend(rgba);
            }
            for value in uv {
                window_fifo.0.extend(value.to_be_bytes());
            }
        }
    }
    let mut after = Stream(Vec::new());
    after
        .bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 47 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    for stream in [&before, &tex_mtx, &window_fifo, &after] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let snapshot = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let reference = fifo.gpu.take_output();
    let (expected, expected_xfb) = snapshot(&mut fifo, &reference);
    let pins: &[_] = if transparent {
        &[
            (65, 65, [0, 0, 0, 255], 0x40_0000), // Transparent frame still writes depth.
            (76, 76, [0, 0, 0, 255], 0xff_ffff), // Alpha test rejects the content.
            (69, 69, [0, 0, 0, 255], 0x40_0000),
            (91, 65, [0, 0, 0, 255], 0xff_ffff),
        ]
    } else if mixed {
        &[
            (65, 65, [59, 0, 0, 255], 0x40_0000),
            (76, 76, [13, 32, 71, 255], 0x40_0000),
            (69, 69, [69, 84, 114, 255], 0x40_0000),
            (91, 65, [0, 0, 0, 255], 0xff_ffff),
        ]
    } else if register_color {
        &[
            (65, 65, [52, 0, 0, 255], 0x40_0000),
            (76, 76, [13, 32, 71, 255], 0x40_0000),
            (69, 69, [62, 69, 70, 255], 0x40_0000),
            (91, 65, [0, 0, 0, 255], 0xff_ffff),
        ]
    } else if transform_uv {
        &[
            (66, 65, [0, 0, 128, 255], 0x40_0000),
            (66, 67, [128, 128, 128, 255], 0x40_0000),
            (76, 76, [0, 0, 128, 255], 0x40_0000),
            (90, 65, [0, 0, 128, 255], 0x40_0000),
            (91, 65, [0, 0, 0, 255], 0xff_ffff),
        ]
    } else {
        &[
            (65, 65, [128, 0, 0, 255], 0x40_0000),
            (90, 65, [128, 0, 0, 255], 0x40_0000),
            (90, 86, [128, 0, 0, 255], 0x40_0000),
            (65, 86, [128, 0, 0, 255], 0x40_0000),
            (81, 65, [128, 0, 0, 255], 0x40_0000),
            (76, 76, [128, 0, 128, 255], 0x40_0000),
            (69, 69, [192, 128, 192, 255], 0x40_0000),
            (91, 65, [0, 0, 0, 255], 0xff_ffff),
        ]
    };
    for &(x, y, color, depth) in pins {
        assert!(
            near(px(&expected, x, y), color),
            "({x}, {y}) {:?}",
            px(&expected, x, y)
        );
        assert_eq!(expected.depth[y * 640 + x], depth);
    }

    if transform_uv {
        let mut reversed = Stream(Vec::new());
        reversed.xf(
            120,
            &[0.0f32, 2.0, 0.0, -0.375, -0.5, 0.0, 0.0, 0.9375].map(f32::to_bits),
        );
        for stream in [&before, &reversed, &window_fifo, &after] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let output = fifo.gpu.take_output();
        let (wrong, wrong_xfb) = snapshot(&mut fifo, &output);
        assert_eq!(wrong.depth, expected.depth);
        assert_ne!(px(&wrong, 76, 76), px(&expected, 76, 76));
        assert!(wrong_xfb.rgba != expected_xfb.rgba);
    }

    let [canvas, textures, single_material] = modulate_picture_sections(1);
    let mut content = single_material[8..].to_vec();
    content[66] = 0x1c; // Clamp S and T for the content.
    let mut frame = single_material[8..].to_vec();
    frame[67] = 5; // Repeat S and T for the border.
    if transform_uv {
        for record in [&mut content, &mut frame] {
            record[63] |= 0x10; // One texture SRT in material flags bits 4..7.
            record[70] = 30; // Map TEX0 through GX_TEXMTX0.
            let srt = [0.125f32, 0.1875, 90.0, 0.5, 2.0];
            record.splice(68..68, srt.into_iter().flat_map(f32::to_be_bytes));
        }
    }
    if register_color {
        for (record, rgba, channels) in [
            (
                &mut content,
                [40, 100, 220, if mixed { 233 } else { 175 }],
                [0, u8::from(mixed), 0, 0],
            ),
            (
                &mut frame,
                [224, 192, 64, if transparent { 0 } else { 127 }],
                [u8::from(mixed), 0, 0, 0],
            ),
        ] {
            record[60] |= 8; // Material flag bit 27.
            record[72..76].copy_from_slice(&channels);
            record.splice(76..76, rgba);
        }
    }
    if transparent {
        let alpha_compare = content.len() - 8;
        content[alpha_compare] = 0x74; // A > 0 and always.
    }
    let mut materials = vec![0, 2, 0, 0];
    materials.extend(20u32.to_be_bytes());
    materials.extend((20 + content.len() as u32).to_be_bytes());
    materials.extend(content);
    materials.extend(frame);
    let mut wnd = vec![0; 28];
    wnd[..3].copy_from_slice(&[1, 0, if register_color { 192 } else { 128 }]);
    for value in [64.0f32, -64.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 28.0, 24.0] {
        wnd.extend(value.to_be_bytes());
    }
    for value in [4.0f32; 4] {
        wnd.extend(value.to_be_bytes());
    }
    wnd.extend([1, 0, 0, 0]); // One frame record.
    wnd.extend(0x68u32.to_be_bytes()); // Section-relative content record.
    wnd.extend(0x9cu32.to_be_bytes()); // Frame offset table.
    let vertex_alpha = if transparent {
        0
    } else if mixed {
        175
    } else {
        255
    };
    wnd.extend([255, 0, 255, vertex_alpha].repeat(4));
    wnd.extend([0, 0, 1, 0]); // Material 0 and one authored ST0.
    for value in [0.875f32; 8] {
        wnd.extend(value.to_be_bytes());
    }
    wnd.extend(0xa0u32.to_be_bytes()); // Section-relative frame record.
    wnd.extend([0, 1, 0, 0]); // Frame material 1 and default orientation.
    let layout = |window: Vec<u8>| {
        let canvas = (b"lyt1", canvas.clone());
        let textures = (b"txl1", textures.clone());
        let materials = (b"mat1", materials.clone());
        let window = (b"wnd1", window);
        if register_color {
            let mut root = vec![0; 68];
            root[..3].copy_from_slice(&[3, 0, 160]);
            root[52..56].copy_from_slice(&1.0f32.to_be_bytes());
            root[56..60].copy_from_slice(&1.0f32.to_be_bytes());
            rlyt_sections([
                canvas,
                textures,
                materials,
                (b"pan1", root),
                (b"pas1", Vec::new()),
                window,
                (b"pae1", Vec::new()),
            ])
        } else {
            rlyt_sections([canvas, textures, materials, window])
        }
    };
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(&texels);
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let path = b"pack/blyt/plate.brlyt";
    let mut host = rig().expect("reference renderer was available");
    let mut gpu = GpuPort::default();
    gpu.start_thread(host.mem.view(), || {});
    gpu.feed(&before.0, &host.mem, &mut Vec::new());
    let packed = picture_archive(&layout(wnd.clone()), &tpl);
    let archive = Archive::parse(&packed).unwrap();
    let loaded = gpu
        .load_rlyt_layout(&archive, path, b"pack", raster)
        .unwrap();
    assert!(gpu.submit_rlyt_layout(&loaded, efb, clip, 0.25).unwrap());
    gpu.feed(&after.0, &host.mem, &mut Vec::new());
    gpu.release_rlyt_layout(loaded);
    let output = gpu.take_output();
    assert!(matches!(
        output.cmds.as_slice(),
        [
            Cmd::Draw(_),
            Cmd::Draw(_),
            Cmd::Draw(_),
            Cmd::Draw(_),
            Cmd::Draw(_),
            Cmd::Draw(_),
            Cmd::CopyXfb { addr: XFB, .. }
        ]
    ));
    assert_eq!(output.new_textures.len(), 1);
    assert!(output.evicted.is_empty());
    let (actual, actual_xfb) = snapshot(&mut host, &output);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert_eq!(
        (actual_xfb.width, actual_xfb.height),
        (expected_xfb.width, expected_xfb.height)
    );
    assert!(actual_xfb.rgba == expected_xfb.rgba);
    let id = output.new_textures[0].id;
    gpu.recycle(output);
    let retired = gpu.take_output();
    assert_eq!(retired.evicted, [id]);
    host.r.evict(&retired.evicted);

    // The same decoder can fall back to ordinary FIFO when a frame is unsupported.
    wnd[0x54] = 3;
    let bad = picture_archive(&layout(wnd), &tpl);
    let archive = Archive::parse(&bad).unwrap();
    assert!(matches!(
        gpu.load_rlyt_layout(&archive, path, b"pack", raster),
        Err(HostPortError::Layout(
            host_rlyt::Error::UnsupportedFeature { .. }
        ))
    ));
    let declined = gpu.take_output();
    assert!(declined.new_textures.is_empty() && declined.cmds.is_empty());
    host.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    for stream in [&before, &tex_mtx, &window_fifo, &after] {
        gpu.feed(&stream.0, &host.mem, &mut Vec::new());
    }
    let fallback = gpu.take_output();
    let (actual, actual_xfb) = snapshot(&mut host, &fallback);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert!(actual_xfb.rgba == expected_xfb.rgba);
}

#[test]
fn four_frame_rlyt_window_matches_fifo_materials_joins_and_xfb() {
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x6000;
    let Some(mut fifo) = rig() else { return };
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let clip = Rect {
        x: 63,
        y: 63,
        w: 40,
        h: 34,
    };
    // Content, LT, RT, LB, RB. The top-left and bottom-right images set
    // the asymmetric frame thickness. Other textures have their own UV scale.
    let sizes = [[4u32, 4u32], [8, 12], [8, 4], [4, 8], [12, 8]];
    let tiles: [&[u16]; 5] = [
        &[0xf81f],
        &[0xffff, 0x001f, 0x07ff, 0xffff, 0xf800, 0xffe0],
        &[0x07e0, 0xffe0],
        &[0x07ff, 0xffff],
        &[0xf800, 0xffff, 0x001f, 0xffe0, 0xf81f, 0x07ff],
    ];
    let texels = tiles.map(|colors| {
        colors
            .iter()
            .flat_map(|color| color.to_be_bytes().repeat(16))
            .collect::<Vec<_>>()
    });
    for (index, texels) in texels.iter().enumerate() {
        fifo.mem
            .ram_mut(0x8000_0000 + 0x8000 + index as u32 * 0x1000, texels.len())
            .unwrap()
            .copy_from_slice(texels);
    }
    let mut reference_fifo = setup();
    reference_fifo
        .bp(0x20, (342 + 63) | ((342 + 63) << 12))
        .bp(0x21, (342 + 96) | ((342 + 102) << 12))
        .cp(0x60, 1)
        .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9)
        .bp(0x40, 0x1f);
    let lt_far = 1.0f32 - 28.0 / 12.0;
    let rb_far = 1.0f32 - 32.0 / 12.0;
    for (image, [x0, y0, x1, y1], uv) in [
        (0usize, [70.0f32, 75.0, 95.0, 90.0], [[0.5f32; 2]; 4]),
        (
            1,
            [64.0, 64.0, 92.0, 76.0],
            [[0.0, 1.0], [0.0, lt_far], [1.5, lt_far], [1.5, 1.0]],
        ),
        (
            2,
            [92.0, 64.0, 104.0, 88.0],
            [[1.5, 0.0], [0.0, 0.0], [0.0, 6.0], [1.5, 6.0]],
        ),
        (
            4,
            [72.0, 88.0, 104.0, 96.0],
            [[rb_far, 1.0], [1.0, 1.0], [1.0, 0.0], [rb_far, 0.0]],
        ),
        (
            3,
            [64.0, 76.0, 72.0, 96.0],
            [[5.0, 0.0], [5.0, 1.0], [0.0, 1.0], [0.0, 0.0]],
        ),
    ] {
        let [width, height] = sizes[image];
        reference_fifo
            .bp(0x80, if image == 0 { 0 } else { 5 })
            .bp(0x88, (width - 1) | ((height - 1) << 10) | (RGB565 << 20))
            .bp(0x94, (0x8000 + image as u32 * 0x1000) >> 5)
            .bp(0x30, width - 1)
            .bp(0x31, height - 1);
        reference_fifo.0.extend([0x80, 0, 4]);
        for ([x, y], uv) in [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].into_iter().zip(uv) {
            for value in [x, y, 0.25] {
                reference_fifo.0.extend(value.to_be_bytes());
            }
            reference_fifo.0.extend([255; 4]);
            for value in uv {
                reference_fifo.0.extend(value.to_be_bytes());
            }
        }
    }
    let mut copy_fifo = Stream(Vec::new());
    copy_fifo
        .bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 55 | (47 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    for stream in [&reference_fifo, &copy_fifo] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let snapshot = |rig: &mut Rig, out: &gx::Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let (expected, expected_xfb) = snapshot(&mut fifo, &reference);
    for (x, y, color) in [
        (65, 65, [255, 0, 0, 255]),
        (65, 70, [255, 255, 0, 255]),
        (91, 65, [255, 0, 0, 255]),
        (92, 65, [0, 255, 0, 255]),
        (97, 65, [255, 255, 0, 255]),
        (80, 80, [255, 0, 255, 255]),
        (102, 94, [0, 0, 255, 255]),
        (65, 94, [0, 255, 255, 255]),
        (69, 94, [255, 255, 255, 255]),
        (103, 94, [0, 0, 0, 255]),
    ] {
        assert_eq!(px(&expected, x, y), color, "FIFO at ({x}, {y})");
        assert_eq!(
            expected.depth[y * 640 + x],
            if x == 103 { 0xff_ffff } else { 0x40_0000 }
        );
    }

    let names = [
        "center.tpl",
        "north.tpl",
        "east.tpl",
        "west.tpl",
        "south.tpl",
    ];
    let [canvas, _, original] = modulate_picture_sections(1);
    let record_bytes = original.len() - 8;
    let mut resources = vec![0; 44];
    resources[1] = 5;
    let mut materials = vec![0, 5, 0, 0];
    for (i, name) in names.iter().enumerate() {
        let at = resources.len() as u32 - 4;
        resources[4 + i * 8..8 + i * 8].copy_from_slice(&at.to_be_bytes());
        resources.extend(name.bytes().chain([0]));
        materials.extend((32 + i as u32 * record_bytes as u32).to_be_bytes());
    }
    for i in 0..5 {
        let mut record = original[8..].to_vec();
        record[65] = i;
        record[66] = if i == 0 { 0x1c } else { 0x1d };
        record[67] = if i == 0 { 4 } else { 5 };
        materials.extend(record);
    }
    let mut window = vec![0; 28];
    window[..3].copy_from_slice(&[1, 0, 255]);
    for value in [
        64.0f32, -64.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 40.0, 32.0, 2.0, 3.0, 1.0, 2.0,
    ] {
        window.extend(value.to_be_bytes());
    }
    window.extend([4, 0, 0, 0]);
    window.extend(0x68u32.to_be_bytes());
    window.extend(0x9cu32.to_be_bytes());
    window.extend([255; 16]);
    window.extend([0, 0, 1, 0]);
    for value in [0.5f32; 8] {
        window.extend(value.to_be_bytes());
    }
    // Table is LT, RT, LB, RB. Records are deliberately stored in another order.
    for pointer in [0xb0u32, 0xb8, 0xac, 0xb4] {
        window.extend(pointer.to_be_bytes());
    }
    window.extend([0, 3, 5, 0, 0, 1, 3, 0, 0, 4, 2, 0, 0, 2, 1, 0]);
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", resources),
        (b"mat1", materials),
        (b"wnd1", window),
    ]);
    let mut files = vec![("frame.brlyt", layout)];
    for ((name, [w, h]), data) in names.into_iter().zip(sizes).zip(texels) {
        let mut tpl = vec![0; 64];
        tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
        tpl[20..32].copy_from_slice(&[0, h as u8, 0, w as u8, 0, 0, 0, 4, 0, 0, 0, 64]);
        tpl.extend(data);
        files.push((name, tpl));
    }
    let packed = window_fixture_archive(&files);
    let archive = Archive::parse(&packed).unwrap();
    let mut host = rig().expect("reference renderer was available");
    let mut gpu = GpuPort::default();
    gpu.start_thread(host.mem.view(), || {});
    let layout = gpu
        .load_rlyt_layout(
            &archive,
            b"frame.brlyt",
            b"",
            Raster {
                blend: 8,
                zmode: 0x1f,
                cull: 0,
                efb_alpha: true,
            },
        )
        .unwrap();
    assert!(gpu.submit_rlyt_layout(&layout, efb, clip, 0.25).unwrap());
    gpu.feed(&copy_fifo.0, &host.mem, &mut Vec::new());
    let out = gpu.take_output();
    assert_eq!(out.draw_ops, 5);
    assert_eq!(out.new_textures.len(), 5);
    assert!(matches!(
        out.cmds.last(),
        Some(Cmd::CopyXfb { addr: XFB, .. })
    ));
    let (actual, actual_xfb) = snapshot(&mut host, &out);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert_eq!(
        (actual_xfb.width, actual_xfb.height),
        (expected_xfb.width, expected_xfb.height)
    );
    assert!(actual_xfb.rgba == expected_xfb.rgba);
}

const SIZE_WINDOW_NAME: &[u8; 16] = b"WidthWindow00001";

#[test]
fn authored_brlan_four_strip_window_size_matches_fifo() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x6000;
    const DEPTH: f32 = 0.25;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const BG: [u8; 4] = [24, 48, 72, 255];
    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const YELLOW: [u8; 4] = [255, 255, 0, 255];
    const CYAN: [u8; 4] = [0, 255, 255, 255];
    const MAGENTA: [u8; 4] = [255, 0, 255, 255];
    const SIBLING: [f32; 4] = [116.0, 70.0, 126.0, 78.0];
    const CHILD: [f32; 4] = [112.0, 100.0, 124.0, 108.0];

    let Some(mut fifo) = rig() else { return };
    // Content, LT, RT, RB, LB. The asymmetrical texels expose UV origins and
    // flips. All frame textures are 8x8 so both encodings share strip bounds.
    let texels = [
        [0xf81fu16; 4],
        [0xf800, 0x001f, 0xffe0, 0xffff],
        [0x07e0, 0xffe0, 0x001f, 0x07ff],
        [0x001f, 0xffff, 0xf800, 0xffe0],
        [0x07ff, 0xf800, 0xffff, 0x07e0],
    ]
    .map(|tiles| {
        tiles
            .into_iter()
            .flat_map(|color| color.to_be_bytes().repeat(16))
            .collect::<Vec<_>>()
    });
    for (i, bytes) in texels.iter().enumerate() {
        fifo.mem
            .ram_mut(0x8000_0000 + 0x8000 + i as u32 * 0x1000, bytes.len())
            .unwrap()
            .copy_from_slice(bytes);
    }
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 48.0, 136.0, 116.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    material
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (48 << 10))
        .bp(0x4a, 95 | (67 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let quad = |stream: &mut Stream, image: usize, [l, t, r, b]: [f32; 4], uv: [[f32; 2]; 4]| {
        texture(stream, 0, 0x8000 + image as u32 * 0x1000, RGB565);
        stream.bp(0x80, if image == 0 { 0 } else { 5 });
        stream.0.extend([0x80, 0, 4]);
        for ([x, y], st) in [[l, t], [r, t], [r, b], [l, b]].into_iter().zip(uv) {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend([255; 4]);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };

    // These are independently expanded screen rectangles for the content,
    // LT, RT, RB, LB, around the fixed bottom-right anchor (104,96).
    let cases = [
        (
            -1.0,
            false,
            Some([
                [70.0, 71.0, 99.0, 90.0],
                [64.0, 64.0, 96.0, 72.0],
                [96.0, 64.0, 104.0, 88.0],
                [72.0, 88.0, 104.0, 96.0],
                [64.0, 72.0, 72.0, 96.0],
            ]),
        ),
        (
            2.0,
            false,
            Some([
                [62.0, 67.0, 99.0, 90.0],
                [56.0, 60.0, 96.0, 68.0],
                [96.0, 60.0, 104.0, 88.0],
                [64.0, 88.0, 104.0, 96.0],
                [56.0, 68.0, 64.0, 96.0],
            ]),
        ),
        (2.9995, false, None), // Inside the SDK's visibility-key tolerance.
        (
            8.0,
            false,
            Some([
                [54.0, 63.0, 99.0, 90.0],
                [48.0, 56.0, 96.0, 64.0],
                [96.0, 56.0, 104.0, 88.0],
                [56.0, 88.0, 104.0, 96.0],
                [48.0, 64.0, 56.0, 96.0],
            ]),
        ),
        (
            2.0,
            true,
            Some([
                [62.0, 71.0, 99.0, 90.0],
                [56.0, 64.0, 96.0, 72.0],
                [96.0, 64.0, 104.0, 88.0],
                [64.0, 88.0, 104.0, 96.0],
                [56.0, 72.0, 64.0, 96.0],
            ]),
        ),
    ];
    let expected = |fifo: &mut Rig, single_frame| -> Vec<_> {
        cases
            .iter()
            .map(|&(_, _, window)| {
                let mut draws = Stream(Vec::new());
                quad(&mut draws, 0, SIBLING, [[0.5; 2]; 4]);
                if let Some(bounds) = window {
                    let north = (bounds[1][2] - bounds[1][0]) / 8.0;
                    let east = (bounds[2][3] - bounds[2][1]) / 8.0;
                    let south = (bounds[3][2] - bounds[3][0]) / 8.0;
                    let west = (bounds[4][3] - bounds[4][1]) / 8.0;
                    // Literal clockwise vertex order with UV origin at the
                    // frame's corner. Unflipped, H, 180 degrees, V.
                    let uv = [
                        [[0.5; 2]; 4],
                        [[0.0, 0.0], [north, 0.0], [north, 1.0], [0.0, 1.0]],
                        [[1.0, 0.0], [0.0, 0.0], [0.0, east], [1.0, east]],
                        [[south, 1.0], [0.0, 1.0], [0.0, 0.0], [south, 0.0]],
                        [[0.0, west], [1.0, west], [1.0, 0.0], [0.0, 0.0]],
                    ];
                    for (index, (rect, uv)) in bounds.into_iter().zip(uv).enumerate() {
                        quad(
                            &mut draws,
                            if single_frame { index.min(1) } else { index },
                            rect,
                            uv,
                        );
                    }
                    quad(&mut draws, 0, CHILD, [[0.5; 2]; 4]);
                }
                for stream in [&prefix, &material, &draws, &copy] {
                    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
                }
                let output = fifo.gpu.take_output();
                let (efb, xfb) = capture(fifo, &output);
                assert_eq!((xfb.width, xfb.height), (192, 136));
                let pin = |x: usize, y: usize, rgba| {
                    assert_eq!(px(&efb, x, y), rgba, "FIFO EFB at ({x}, {y})");
                    let i = ((2 * (y - 48)) * 192 + 2 * (x - 40)) * 4;
                    assert_eq!(&xfb.rgba[i..i + 4], rgba, "FIFO XFB at ({x}, {y})");
                    assert_eq!(
                        efb.depth[y * 640 + x],
                        if rgba == BG { 0xe0_0000 } else { 0x40_0000 }
                    );
                };
                pin(120, 74, MAGENTA);
                if let Some(bounds) = window {
                    let [x, y, ..] = bounds[1].map(|value| value as usize);
                    pin(x + 1, y + 1, RED);
                    pin(97, y + 1, if single_frame { BLUE } else { YELLOW });
                    pin(102, 94, if single_frame { RED } else { BLUE });
                    pin(x + 1, 94, if single_frame { RED } else { CYAN });
                    pin(80, 80, MAGENTA);
                    pin(116, 104, MAGENTA);
                    pin(x - 1, y + 1, BG);
                } else {
                    pin(80, 80, BG);
                    pin(102, 94, BG);
                    pin(116, 104, BG);
                }
                (efb, xfb)
            })
            .collect()
    };
    let four_frame = expected(&mut fifo, false);
    let one_frame = expected(&mut fifo, true);
    let animation = PictureAnimation::parse(&brlan_window_size_clip(
        &[(8, 40.0, 56.0), (9, 32.0, 40.0)],
        true,
    ))
    .unwrap();
    let sparse =
        PictureAnimation::parse(&brlan_window_size_clip(&[(8, 40.0, 56.0)], false)).unwrap();
    let undersized =
        PictureAnimation::parse(&brlan_window_size_clip(&[(8, 40.0, 15.0)], false)).unwrap();
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };

    for (frame_count, threaded, expected) in [(4, true, four_frame), (1, false, one_frame)] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let bytes = brlan_window_archive(&texels, frame_count, None);
        let archive = Archive::parse(&bytes).unwrap();
        let layout = gpu
            .load_rlyt_layout(&archive, b"window.brlyt", b"", raster)
            .unwrap();
        for ((frame, width_only, window), (efb, xfb)) in cases.into_iter().zip(expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    &layout,
                    AnimationFrame {
                        animation: if width_only { &sparse } else { &animation },
                        frame
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Ok(true)
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let output = gpu.take_output();
            assert_eq!(output.new_textures.len(), 5 * usize::from(frame == -1.0));
            assert_eq!(output.cmds.len(), if window.is_some() { 9 } else { 3 });
            if let Some(rectangles) = window {
                for (vertices, [l, t, r, b]) in output.vertices[8..28]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(rectangles)
                {
                    for (vertex, [x, y]) in vertices.iter().zip([[l, t], [r, t], [r, b], [l, b]]) {
                        assert!((vertex.pos[0] - (x / 320.0 - 1.0)).abs() < 1.0e-7);
                        assert!((vertex.pos[1] - (y / 264.0 - 1.0)).abs() < 1.0e-7);
                    }
                }
            }
            let (actual, actual_xfb) = capture(&mut host, &output);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frames={frame_count}, frame={frame}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frames={frame_count}, frame={frame}"
            );
            gpu.recycle(output);
        }

        let eight_bytes = brlan_window_archive(&texels, 8, None);
        let eight_archive = Archive::parse(&eight_bytes).unwrap();
        let eight = gpu
            .load_rlyt_layout(&eight_archive, b"window.brlyt", b"", raster)
            .unwrap();
        let uploads = gpu.take_output();
        assert!(uploads.cmds.is_empty());
        gpu.recycle(uploads);
        gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        assert!(matches!(
            gpu.submit_animated_rlyt_layout(
                &layout,
                AnimationFrame {
                    animation: &undersized,
                    frame: 8.0
                },
                EFB,
                EFB,
                DEPTH,
            ),
            Err(HostPortError::Layout(Error::UnsupportedFeature {
                feature: "window dimensions",
                ..
            }))
        ));
        assert_eq!(
            gpu.submit_animated_rlyt_layout(
                &eight,
                AnimationFrame {
                    animation: &animation,
                    frame: 8.0
                },
                EFB,
                EFB,
                DEPTH,
            ),
            Err(HostPortError::Layout(Error::UnsupportedAnimationPane(
                *SIZE_WINDOW_NAME
            )))
        );
        gpu.feed(&copy.0, &host.mem, &mut Vec::new());
        let output = gpu.take_output();
        assert!(output.new_textures.is_empty() && output.evicted.is_empty());
        assert!(matches!(
            output.cmds.as_slice(),
            [Cmd::Draw(_), Cmd::CopyXfb { addr: XFB, .. }]
        ));
        let (actual, _) = capture(&mut host, &output);
        assert_eq!(px(&actual, 80, 80), BG);
        assert_eq!(px(&actual, 120, 74), BG);
        assert_eq!(px(&actual, 116, 104), BG);
        assert_eq!(actual.depth[74 * 640 + 120], 0xe0_0000);
        gpu.recycle(output);
    }
}

fn brlan_window_size_clip(tracks: &[(u8, f32, f32)], visibility: bool) -> Vec<u8> {
    let mut pai = vec![0, 8, 0, 0, 0, 0, 0, 1];
    pai.extend(20u32.to_be_bytes());
    pai.extend(24u32.to_be_bytes());
    pai.extend(SIZE_WINDOW_NAME);
    pai.extend(b"tail");
    pai.extend([1 + u8::from(visibility), 0, 0, 0]);
    let first = if visibility { 32u32 } else { 28 };
    pai.extend(first.to_be_bytes());
    if visibility {
        pai.extend((first + 8 + tracks.len() as u32 * 40).to_be_bytes());
    }
    pai.extend(b"RLPA");
    pai.extend([tracks.len() as u8, 0, 0, 0]);
    for index in 0..tracks.len() as u32 {
        pai.extend((8 + tracks.len() as u32 * 4 + index * 36).to_be_bytes());
    }
    for &(element, from, to) in tracks {
        pai.extend([0, element, 2, 0, 0, 2, 0, 0]);
        pai.extend(12u32.to_be_bytes());
        pai.extend(
            [0.0, from, 0.0, 4.0, to, 0.0]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
    }
    if visibility {
        pai.extend(b"RLVI\x01\0\0\0");
        pai.extend(12u32.to_be_bytes());
        pai.extend([0, 0, 1, 0, 0, 3, 0, 0]);
        pai.extend(12u32.to_be_bytes());
        for (frame, value) in [(0.0f32, 1u16), (3.0, 0), (4.0, 1)] {
            pai.extend(frame.to_be_bytes());
            pai.extend(value.to_be_bytes());
            pai.extend([0; 2]);
        }
    }
    let mut clip = rlyt_sections([(b"pai1", pai)]);
    clip[..4].copy_from_slice(b"RLAN");
    clip
}

fn brlan_window_archive(
    texels: &[Vec<u8>; 5],
    count: u8,
    content_colors: Option<[[u8; 4]; 4]>,
) -> Vec<u8> {
    let names = [
        "center.tpl",
        "north.tpl",
        "east.tpl",
        "south.tpl",
        "west.tpl",
    ];
    let [canvas, _, original] = modulate_picture_sections(1);
    let mut resources = vec![0; 44];
    resources[1] = 5;
    let mut materials = vec![0, 5, 0, 0];
    for (i, name) in names.iter().enumerate() {
        let at = resources.len() as u32 - 4;
        resources[4 + i * 8..8 + i * 8].copy_from_slice(&at.to_be_bytes());
        resources.extend(name.bytes().chain([0]));
        materials.extend((32 + i as u32 * (original.len() as u32 - 8)).to_be_bytes());
    }
    for i in 0..5 {
        let mut record = original[8..].to_vec();
        record[65] = i;
        record[66] = if i == 0 { 0x1c } else { 0x1d };
        record[67] = if i == 0 { 4 } else { 5 };
        if content_colors.is_some() {
            let state = record.len() - 8;
            record[state..].copy_from_slice(&[0x76, 0, 48, 0, 0, 4, 5, 15]); // Alpha >=48, no blend.
        }
        materials.extend(record);
    }
    let pane = |name: &[u8], origin, x, y, w, h| {
        let mut bytes = vec![0; 28];
        bytes[..3].copy_from_slice(&[1, origin, 255]);
        bytes[4..4 + name.len()].copy_from_slice(name);
        bytes.extend(
            [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, w, h]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        bytes
    };
    let surface = || {
        let mut bytes = vec![255; 16];
        bytes.extend([0, 0, 1, 0]);
        bytes.extend([0.5f32; 8].into_iter().flat_map(f32::to_be_bytes));
        bytes
    };
    let picture = |name, x, y, w, h| {
        let mut bytes = pane(name, 0, x, y, w, h);
        bytes.extend(surface());
        bytes
    };
    let mut window = pane(SIZE_WINDOW_NAME, 8, 104.0, -96.0, 40.0, 32.0);
    window.extend(
        [2.0f32, 3.0, 1.0, 2.0]
            .into_iter()
            .flat_map(f32::to_be_bytes),
    );
    window.extend([count, 0, 0, 0]);
    window.extend(0x68u32.to_be_bytes());
    window.extend(0x9cu32.to_be_bytes());
    let mut content = surface();
    if let Some(colors) = content_colors {
        // Use the explicit inheritance flag on both ancestors of the marker.
        window[0] |= 2;
        content[..16].copy_from_slice(colors.as_flattened());
    }
    window.extend(content);
    let frames = [
        [0, 1, 0, 0],
        [0, 2, 1, 0],
        [0, 4, 2, 0],
        [0, 3, 4, 0],
        [0, 1, 0, 0],
        [0, 2, 1, 0],
        [0, 4, 2, 0],
        [0, 3, 4, 0],
    ];
    for i in 0..u32::from(count) {
        window.extend((0x9c + u32::from(count) * 4 + i * 4).to_be_bytes());
    }
    for frame in &frames[..usize::from(count)] {
        window.extend(frame);
    }
    let mut root = pane(b"Root", 0, 0.0, 0.0, 0.0, 0.0);
    if content_colors.is_some() {
        root[..3].copy_from_slice(&[3, 0, 128]);
    }
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", resources),
        (b"mat1", materials),
        (b"pan1", root),
        (b"pas1", Vec::new()),
        (b"pic1", picture(b"Sibling", 116.0, -70.0, 10.0, 8.0)),
        (b"wnd1", window),
        (b"pas1", Vec::new()),
        (b"pic1", picture(b"Child", 8.0, -4.0, 12.0, 8.0)),
        (b"pae1", Vec::new()),
        (b"pae1", Vec::new()),
    ]);
    let mut files = vec![("window.brlyt", layout)];
    for (name, bytes) in names.into_iter().zip(texels) {
        let mut tpl = vec![0; 64];
        tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
        tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
        tpl.extend(bytes);
        files.push((name, tpl));
    }
    window_fixture_archive(&files)
}

#[test]
fn authored_brlan_window_content_color_matches_fifo() {
    use gx::host_rlyt::{AnimationFrame, Error, PictureAnimation};
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x6000;
    const DEPTH: f32 = 0.25;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const BG: [u8; 4] = [24, 48, 72, 255];
    const WHITE: [u8; 4] = [255, 255, 255, 128];
    const NORTH: [u8; 4] = [255, 0, 0, 128];
    // Resource order LT, RT, LB, RB.
    const AUTHORED: [[u8; 4]; 4] = [
        [20, 144, 220, 200],
        [228, 32, 80, 254],
        [176, 245, 30, 180],
        [90, 114, 66, 156],
    ];

    let Some(mut fifo) = rig() else { return };
    let texels = [
        [0xffffu16; 4],
        [0xf800, 0x001f, 0xffe0, 0xffff],
        [0x07e0, 0xffe0, 0x001f, 0x07ff],
        [0x001f, 0xffff, 0xf800, 0xffe0],
        [0x07ff, 0xf800, 0xffff, 0x07e0],
    ]
    .map(|tiles| {
        tiles
            .into_iter()
            .flat_map(|color| color.to_be_bytes().repeat(16))
            .collect::<Vec<_>>()
    });
    for (i, bytes) in texels.iter().enumerate() {
        fifo.mem
            .ram_mut(0x8000_0000 + 0x8000 + i as u32 * 0x1000, bytes.len())
            .unwrap()
            .copy_from_slice(bytes);
    }
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 48.0, 136.0, 116.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    material
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0xf3, 0x3e_0030)
        .bp(0x41, 0xf4b8);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (48 << 10))
        .bp(0x4a, 95 | (67 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let quad = |stream: &mut Stream,
                image: usize,
                [l, t, r, b]: [f32; 4],
                uv: [[f32; 2]; 4],
                colors: [[u8; 4]; 4]| {
        texture(stream, 0, 0x8000 + image as u32 * 0x1000, RGB565);
        stream.bp(0x80, if image == 0 { 0 } else { 5 });
        stream.0.extend([0x80, 0, 4]);
        for (([x, y], st), rgba) in [[l, t], [r, t], [r, b], [l, b]]
            .into_iter()
            .zip(uv)
            .zip(colors)
        {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend(rgba);
            stream.0.extend(st.into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };

    // Literal expected RGBA in emitted order LT, RT, RB, LB. The B track
    // samples to 7, 119, 231. Authored alpha is independently multiplied by
    // the inherited byte 128, after rounding/clamping the animated LB alpha.
    let cases = [
        (
            -1.0,
            [
                [20, 144, 220, 100],
                [228, 32, 7, 127],
                [90, 114, 66, 78],
                [176, 245, 30, 0],
            ],
        ),
        (
            2.0,
            [
                [20, 144, 220, 100],
                [228, 32, 119, 127],
                [90, 114, 66, 78],
                [176, 245, 30, 39],
            ],
        ),
        (
            8.0,
            [
                [20, 144, 220, 100],
                [228, 32, 231, 127],
                [90, 114, 66, 78],
                [176, 245, 30, 128],
            ],
        ),
    ];
    let expected = |fifo: &mut Rig, single_frame| -> Vec<_> {
        cases
            .iter()
            .map(|&(frame, colors)| {
                let mut draws = Stream(Vec::new());
                quad(
                    &mut draws,
                    0,
                    [116.0, 70.0, 126.0, 78.0],
                    [[0.5; 2]; 4],
                    [WHITE; 4],
                );
                quad(
                    &mut draws,
                    0,
                    [70.0, 71.0, 99.0, 90.0],
                    [[0.5; 2]; 4],
                    colors,
                );
                for (index, rect, uv) in [
                    (
                        1,
                        [64.0, 64.0, 96.0, 72.0],
                        [[0.0, 0.0], [4.0, 0.0], [4.0, 1.0], [0.0, 1.0]],
                    ),
                    (
                        2,
                        [96.0, 64.0, 104.0, 88.0],
                        [[1.0, 0.0], [0.0, 0.0], [0.0, 3.0], [1.0, 3.0]],
                    ),
                    (
                        3,
                        [72.0, 88.0, 104.0, 96.0],
                        [[4.0, 1.0], [0.0, 1.0], [0.0, 0.0], [4.0, 0.0]],
                    ),
                    (
                        4,
                        [64.0, 72.0, 72.0, 96.0],
                        [[0.0, 3.0], [1.0, 3.0], [1.0, 0.0], [0.0, 0.0]],
                    ),
                ] {
                    quad(
                        &mut draws,
                        if single_frame { 1 } else { index },
                        rect,
                        uv,
                        [WHITE; 4],
                    );
                }
                quad(
                    &mut draws,
                    0,
                    [112.0, 100.0, 124.0, 108.0],
                    [[0.5; 2]; 4],
                    [WHITE; 4],
                );
                for stream in [&prefix, &material, &draws, &copy] {
                    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
                }
                let output = fifo.gpu.take_output();
                let (efb, xfb) = capture(fifo, &output);
                assert_eq!((xfb.width, xfb.height), (192, 136));
                for (x, y, color) in [(66, 65, NORTH), (120, 74, WHITE), (116, 104, WHITE)] {
                    assert_eq!(px(&efb, x, y), color);
                    assert_eq!(efb.depth[y * 640 + x], 0x40_0000);
                }
                if frame == -1.0 {
                    assert_eq!(px(&efb, 73, 86), BG);
                    assert_eq!(efb.depth[86 * 640 + 73], 0xe0_0000);
                } else {
                    assert_ne!(px(&efb, 73, 86), BG);
                    assert_eq!(efb.depth[86 * 640 + 73], 0x40_0000);
                }
                let blue = px(&efb, 94, 74)[2];
                assert!(match frame {
                    -1.0 => blue < 85,
                    2.0 => (85..165).contains(&blue),
                    _ => blue >= 165,
                });
                (efb, xfb)
            })
            .collect()
    };
    let four_frame = expected(&mut fifo, false);
    let one_frame = expected(&mut fifo, true);
    let blue = [[0.0, 6.5, 0.0], [4.0, 230.5, 0.0]];
    let alpha = [[0.0, -100.0, 0.0], [4.0, 255.75, 0.0]];
    let colors = [(6, &blue[..]), (11, &alpha[..])];
    let animation =
        PictureAnimation::parse(&brlan_rlvc_fixture(&[(SIZE_WINDOW_NAME, &colors)])).unwrap();
    let malformed = [[0.0, 40.0, 0.0], [4.0, f32::NAN, 0.0]];
    assert!(matches!(
        PictureAnimation::parse(&brlan_rlvc_fixture(&[(
            SIZE_WINDOW_NAME,
            &[(6, &blue), (11, &malformed)]
        ),])),
        Err(Error::MalformedAnimation { .. })
    ));
    let raster = Raster {
        blend: 0x18,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };

    for (frame_count, threaded, expected) in [(4, true, four_frame), (1, false, one_frame)] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        let bytes = brlan_window_archive(&texels, frame_count, Some(AUTHORED));
        let archive = Archive::parse(&bytes).unwrap();
        let layout = gpu
            .load_rlyt_layout(&archive, b"window.brlyt", b"", raster)
            .unwrap();
        for ((frame, colors), (efb, xfb)) in cases.into_iter().zip(expected) {
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(
                gpu.submit_animated_rlyt_layout(
                    &layout,
                    AnimationFrame {
                        animation: &animation,
                        frame
                    },
                    EFB,
                    EFB,
                    DEPTH,
                ),
                Ok(true)
            );
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let output = gpu.take_output();
            assert_eq!(output.new_textures.len(), 5 * usize::from(frame == -1.0));
            assert_eq!(output.cmds.len(), 9);
            assert_eq!(output.vertices.len(), 32);
            for (index, (vertex, rgba)) in output.vertices[4..]
                .iter()
                .zip([WHITE; 4].into_iter().chain(colors).chain([WHITE; 20]))
                .enumerate()
            {
                assert_eq!(
                    vertex.color[0],
                    rgba.map(|channel| f32::from(channel) / 255.0),
                    "vertex {} at frame {frame}",
                    index + 4
                );
            }
            let (actual, actual_xfb) = capture(&mut host, &output);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "frames={frame_count}, frame={frame}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "frames={frame_count}, frame={frame}"
            );
            gpu.recycle(output);
        }

        let eight_bytes = brlan_window_archive(&texels, 8, Some(AUTHORED));
        let eight_archive = Archive::parse(&eight_bytes).unwrap();
        let eight = gpu
            .load_rlyt_layout(&eight_archive, b"window.brlyt", b"", raster)
            .unwrap();
        let uploads = gpu.take_output();
        assert!(uploads.cmds.is_empty());
        gpu.recycle(uploads);
        gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
        assert_eq!(
            gpu.submit_animated_rlyt_layout(
                &eight,
                AnimationFrame {
                    animation: &animation,
                    frame: 8.0
                },
                EFB,
                EFB,
                DEPTH,
            ),
            Err(HostPortError::Layout(Error::UnsupportedAnimationPane(
                *SIZE_WINDOW_NAME
            )))
        );
        gpu.feed(&copy.0, &host.mem, &mut Vec::new());
        let output = gpu.take_output();
        assert!(matches!(
            output.cmds.as_slice(),
            [Cmd::Draw(_), Cmd::CopyXfb { addr: XFB, .. }]
        ));
        assert!(output.new_textures.is_empty() && output.evicted.is_empty());
        let (actual, _) = capture(&mut host, &output);
        assert_eq!(px(&actual, 120, 74), BG);
        assert_eq!(actual.depth[74 * 640 + 120], 0xe0_0000);
        gpu.recycle(output);
    }
}

#[test]
fn rlyt_uniform_child_inherits_alpha_through_noninfluencing_window() {
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x6000;
    const DEPTH: f32 = 0.25;
    const EFB: Rect = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    const BG: [u8; 4] = [24, 48, 72, 255];
    const WINDOW: [u8; 4] = [176, 55, 90, 48];
    const CHILD: [u8; 4] = [222, 88, 50, 78];
    const SIBLING: [u8; 4] = [50, 194, 116, 128];

    let Some(mut fifo) = rig() else { return };
    let white = [0xff; 128];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, white.len())
        .unwrap()
        .copy_from_slice(&white);
    let mut prefix = setup();
    prefix
        .cp(0x60, 0)
        .xf(0x103f, &[0])
        .bp(0x40, 0x1f)
        .quad(40.0, 40.0, 128.0, 104.0, 0.875, BG);
    let mut material = Stream(Vec::new());
    texture(&mut material, 0, TEX0, RGB565);
    material
        .cp(0x60, 1)
        .cp(0x70, 9 | (11 << 13) | (9 << 21))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4b8);
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 40 | (40 << 10))
        .bp(0x4a, 87 | (63 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let draw = |stream: &mut Stream, [l, t, r, b]: [f32; 4], rgba: [u8; 4], cutoff: u32| {
        stream.bp(0xf3, 0x3e_0000 | cutoff);
        stream.0.extend([0x80, 0, 4]);
        for [x, y] in [[l, t], [r, t], [r, b], [l, b]] {
            stream
                .0
                .extend([x, y, DEPTH].into_iter().flat_map(f32::to_be_bytes));
            stream.0.extend(rgba);
            stream
                .0
                .extend([0.5f32, 0.5].into_iter().flat_map(f32::to_be_bytes));
        }
    };
    let capture = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    // The window's own alpha is floor(96*128/255)=48. Its children still
    // get root opacity: floor(201*128/255)=100, then floor(201*100/255)=78.
    let expected = [true, false].map(|visible| {
        let mut draws = Stream(Vec::new());
        if visible {
            draw(&mut draws, [52.0, 48.0, 82.0, 64.0], WINDOW, 0);
            draw(&mut draws, [52.0, 72.0, 72.0, 88.0], CHILD, 78);
            draw(&mut draws, [80.0, 72.0, 100.0, 88.0], CHILD, 79);
        }
        draw(&mut draws, [106.0, 72.0, 122.0, 88.0], SIBLING, 79);
        for stream in [&prefix, &material, &draws, &copy] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let output = fifo.gpu.take_output();
        let (efb, xfb) = capture(&mut fifo, &output);
        assert_eq!((xfb.width, xfb.height), (176, 128));
        for (x, y, rgba) in [
            (58, 54, if visible { WINDOW } else { BG }),
            (60, 78, if visible { CHILD } else { BG }),
            (88, 78, BG),
            (112, 78, SIBLING),
        ] {
            assert_eq!(px(&efb, x, y), rgba);
            let index = ((2 * (y - 40)) * 176 + 2 * (x - 40)) * 4;
            assert_eq!(xfb.rgba[index..index + 3], rgba[..3]);
            assert_eq!(
                efb.depth[y * 640 + x],
                if rgba == BG { 0xe0_0000 } else { 0x40_0000 }
            );
        }
        (efb, xfb)
    });

    let raster = Raster {
        blend: 0x18,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    for threaded in [false, true] {
        let mut host = rig().expect("reference device is available");
        let mut gpu = GpuPort::default();
        if threaded {
            gpu.start_thread(host.mem.view(), || {});
        }
        for (visible, (efb, xfb)) in [true, false].into_iter().zip(&expected) {
            let bytes = rlyt_opacity_window_archive(&white, visible);
            let archive = Archive::parse(&bytes).unwrap();
            let layout = gpu
                .load_rlyt_layout(&archive, b"opacity.brlyt", b"", raster)
                .unwrap();
            gpu.feed(&prefix.0, &host.mem, &mut Vec::new());
            assert_eq!(gpu.submit_rlyt_layout(&layout, EFB, EFB, DEPTH), Ok(true));
            gpu.feed(&copy.0, &host.mem, &mut Vec::new());
            let output = gpu.take_output();
            assert_eq!(output.cmds.len(), if visible { 6 } else { 3 });
            assert!(matches!(
                output.cmds.last(),
                Some(Cmd::CopyXfb { addr: XFB, .. })
            ));
            let rgba = if visible {
                &[WINDOW, CHILD, CHILD, SIBLING][..]
            } else {
                &[SIBLING][..]
            };
            assert_eq!(output.vertices.len(), (1 + rgba.len()) * 4);
            for (quad, color) in output.vertices[4..].as_chunks::<4>().0.iter().zip(rgba) {
                let expected = color.map(|channel| f32::from(channel) / 255.0);
                assert!(
                    quad.iter().all(|vertex| vertex.color[0] == expected),
                    "expected {expected:?}, got {:?}",
                    quad[0].color[0]
                );
            }
            let (actual, actual_xfb) = capture(&mut host, &output);
            assert!(
                actual.color == efb.color && actual.depth == efb.depth,
                "visible={visible}, threaded={threaded}"
            );
            assert_eq!(
                (actual_xfb.width, actual_xfb.height),
                (xfb.width, xfb.height)
            );
            assert!(
                actual_xfb.rgba == xfb.rgba,
                "visible={visible}, threaded={threaded}"
            );
            gpu.recycle(output);
        }
    }
}

fn rlyt_opacity_window_archive(texels: &[u8], visible: bool) -> Vec<u8> {
    let [canvas, mut names, original] = modulate_picture_sections(0);
    names.truncate(12);
    names.extend(b"ink.tpl\0");
    let mut materials = vec![0, 3, 0, 0];
    for index in 0..3 {
        materials.extend((24 + index * (original.len() as u32 - 8)).to_be_bytes());
    }
    for cutoff in [0, 78, 79] {
        let mut record = original[8..].to_vec();
        let state = record.len() - 8;
        record[state..].copy_from_slice(&[0x76, 0, cutoff, 0, 0, 4, 5, 15]);
        materials.extend(record);
    }
    let pane = |flags, alpha, [x, y, w, h]: [f32; 4]| {
        let mut bytes = vec![0; 28];
        bytes[..3].copy_from_slice(&[flags, 0, alpha]);
        bytes.extend(
            [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, w, h]
                .into_iter()
                .flat_map(f32::to_be_bytes),
        );
        bytes
    };
    let surface = |rgba: [u8; 4], material| {
        let mut bytes = rgba.repeat(4);
        bytes.extend([0, material, 1, 0]);
        bytes.extend([0.5f32; 8].into_iter().flat_map(f32::to_be_bytes));
        bytes
    };
    let picture = |alpha, bounds, rgba, material| {
        let mut bytes = pane(1, alpha, bounds);
        bytes.extend(surface(rgba, material));
        bytes
    };
    let mut window = pane(u8::from(visible), 96, [52.0, -48.0, 30.0, 16.0]);
    window.extend([0; 20]); // No inflation or border frames.
    window.extend(0x68u32.to_be_bytes());
    window.extend(0u32.to_be_bytes());
    window.extend(surface([176, 55, 90, 255], 0));
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", names),
        (b"mat1", materials),
        (b"pan1", pane(3, 128, [0.0; 4])),
        (b"pas1", Vec::new()),
        (b"wnd1", window),
        (b"pas1", Vec::new()),
        (
            b"pic1",
            picture(201, [0.0, -24.0, 20.0, 16.0], [222, 88, 50, 201], 1),
        ),
        (
            b"pic1",
            picture(201, [28.0, -24.0, 20.0, 16.0], [222, 88, 50, 201], 2),
        ),
        (b"pae1", Vec::new()),
        (
            b"pic1",
            picture(255, [106.0, -72.0, 16.0, 16.0], [50, 194, 116, 255], 2),
        ),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(texels);
    window_fixture_archive(&[("opacity.brlyt", layout), ("ink.tpl", tpl)])
}

#[test]
fn eight_frame_rlyt_window_matches_fifo_corners_edges_and_xfb() {
    use gx::thread::{GpuPort, HostPortError};
    use gx::u8_archive::Archive;
    use gx::{host_rlyt, sh, texture::RGB565, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x6000;
    let Some(mut fifo) = rig() else { return };
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let clip = Rect {
        x: 65,
        y: 65,
        w: 46,
        h: 38,
    };
    // Content followed by the resource's LT, RT, LB, RB, L, R, T, B selectors.
    let images: [(&str, [u8; 2], &[u16]); 9] = [
        ("content.tpl", [4, 4], &[0xf81f]),
        ("lt.tpl", [8, 12], &[0xf800; 6]),
        ("rt.tpl", [4, 8], &[0x07e0; 2]),
        ("lb.tpl", [8, 4], &[0x07ff; 2]),
        ("rb.tpl", [12, 8], &[0x001f; 6]),
        ("l.tpl", [4, 12], &[0x0010, 0xffe0, 0x8410]),
        ("r.tpl", [8, 4], &[0x8010, 0x07f0]),
        (
            "t.tpl",
            [12, 8],
            &[0x001f, 0xffff, 0xf800, 0xffe0, 0x07e0, 0x07ff],
        ),
        ("b.tpl", [8, 8], &[0x001f, 0xffff, 0x07e0, 0xf800]),
    ];
    let texels = images.map(|(_, _, tiles)| {
        tiles
            .iter()
            .flat_map(|color| color.to_be_bytes().repeat(16))
            .collect::<Vec<_>>()
    });
    let image_addr = |index: usize| 0x8000 + index as u32 * 0x1000;
    for (i, data) in texels.iter().enumerate() {
        fifo.mem
            .ram_mut(0x8000_0000 + image_addr(i), data.len())
            .unwrap()
            .copy_from_slice(data);
    }

    let mut reference = setup();
    reference
        .bp(0x20, (342 + 65) | ((342 + 65) << 12))
        .bp(0x21, (342 + 102) | ((342 + 110) << 12))
        .cp(0x60, 1)
        .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7])
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9)
        .bp(0x40, 0x1f);
    let left_top_t = 1.0 - 20.0 / 12.0;
    // Explicit clockwise seam coordinates and UVs, independent of the loader.
    let draws = [
        (0, [70.0f32, 75.0, 103.0, 98.0], [[0.5f32; 2]; 4]),
        (
            1,
            [64.0, 64.0, 72.0, 76.0],
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        ),
        (
            7,
            [72.0, 64.0, 100.0, 76.0],
            [[0.0, 1.0], [0.0, -2.5], [1.0, -2.5], [1.0, 1.0]],
        ),
        (
            2,
            [100.0, 64.0, 112.0, 76.0],
            [[-2.0, 1.0], [1.0, 1.0], [1.0, -0.5], [-2.0, -0.5]],
        ),
        (
            6,
            [100.0, 76.0, 112.0, 96.0],
            [[0.0, 3.0], [0.0, 0.0], [2.5, 0.0], [2.5, 3.0]],
        ),
        (
            4,
            [100.0, 96.0, 112.0, 104.0],
            [[1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]],
        ),
        (
            8,
            [72.0, 96.0, 100.0, 104.0],
            [[-2.5, 0.0], [1.0, 0.0], [1.0, 1.0], [-2.5, 1.0]],
        ),
        (
            3,
            [64.0, 96.0, 72.0, 104.0],
            [[1.0, 0.0], [1.0, 2.0], [0.0, 2.0], [0.0, 0.0]],
        ),
        (
            5,
            [64.0, 76.0, 72.0, 96.0],
            [
                [1.0, left_top_t],
                [-1.0, left_top_t],
                [-1.0, 1.0],
                [1.0, 1.0],
            ],
        ),
    ];
    for (image, [x0, y0, x1, y1], uv) in draws {
        let [w, h] = images[image].1.map(u32::from);
        reference
            .bp(0x80, if image == 0 { 0 } else { 5 })
            .bp(0x88, (w - 1) | ((h - 1) << 10) | (RGB565 << 20))
            .bp(0x94, image_addr(image) >> 5)
            .bp(0x30, w - 1)
            .bp(0x31, h - 1);
        reference.0.extend([0x80, 0, 4]);
        for ([x, y], uv) in [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].into_iter().zip(uv) {
            for value in [x, y, 0.25] {
                reference.0.extend(value.to_be_bytes());
            }
            reference.0.extend([255; 4]);
            for value in uv {
                reference.0.extend(value.to_be_bytes());
            }
        }
    }
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 63 | (55 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    for stream in [&reference, &copy] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let snapshot = |rig: &mut Rig, out: &gx::Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let reference_output = fifo.gpu.take_output();
    let (expected, expected_xfb) = snapshot(&mut fifo, &reference_output);
    for (x, y, color) in [
        (65, 65, [255, 0, 0, 255]),
        (73, 65, [255, 255, 0, 255]),
        (77, 65, [0, 0, 255, 255]),
        (73, 73, [0, 255, 255, 255]),
        (100, 65, [0, 255, 0, 255]),
        (100, 77, [132, 0, 132, 255]),
        (100, 80, [0, 255, 132, 255]),
        (100, 96, [0, 0, 255, 255]),
        (73, 96, [255, 255, 255, 255]),
        (77, 101, [0, 255, 0, 255]),
        (65, 96, [0, 255, 255, 255]),
        (65, 77, [255, 255, 0, 255]),
        (65, 92, [132, 130, 132, 255]),
        (80, 80, [255, 0, 255, 255]),
        (110, 65, [0, 255, 0, 255]),
        (111, 80, [0, 0, 0, 255]),
    ] {
        assert_eq!(px(&expected, x, y), color, "FIFO at ({x}, {y})");
        assert_eq!(
            expected.depth[y * 640 + x],
            if x == 111 { 0xff_ffff } else { 0x40_0000 }
        );
    }

    let [canvas, _, original] = modulate_picture_sections(1);
    let mut txl = vec![0; 4 + images.len() * 8];
    txl[1] = images.len() as u8;
    let mut mat = vec![0, images.len() as u8, 0, 0];
    for (i, (name, _, _)) in images.iter().enumerate() {
        let name_offset = txl.len() as u32 - 4;
        txl[4 + i * 8..8 + i * 8].copy_from_slice(&name_offset.to_be_bytes());
        txl.extend(name.bytes().chain([0]));
        mat.extend(
            (12 + images.len() as u32 * 4 + i as u32 * (original.len() as u32 - 8)).to_be_bytes(),
        );
    }
    for i in 0..images.len() {
        let mut record = original[8..].to_vec();
        record[65] = i as u8;
        record[66] = if i == 0 { 0x1c } else { 0x1d };
        record[67] = if i == 0 { 4 } else { 5 };
        mat.extend(record);
    }
    let mut window = vec![0; 28];
    window[..3].copy_from_slice(&[1, 0, 255]);
    for value in [
        64.0f32, -64.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 48.0, 40.0, 2.0, 3.0, 1.0, 2.0,
    ] {
        window.extend(value.to_be_bytes());
    }
    window.extend([8, 0, 0, 0]);
    window.extend(0x68u32.to_be_bytes());
    window.extend(0x9cu32.to_be_bytes());
    window.extend([255; 16]);
    window.extend([0, 0, 1, 0]);
    for value in [0.5f32; 8] {
        window.extend(value.to_be_bytes());
    }
    for i in 0..8 {
        window.extend((0xbcu32 + 4 * i).to_be_bytes());
    }
    for (i, flip) in [0, 2, 5, 4, 1, 3, 3, 0].into_iter().enumerate() {
        window.extend([0, i as u8 + 1, flip, 0]);
    }
    let layout = |window| {
        rlyt_sections([
            (b"lyt1", canvas.clone()),
            (b"txl1", txl.clone()),
            (b"mat1", mat.clone()),
            (b"wnd1", window),
        ])
    };
    let mut files = vec![("frame.brlyt", layout(window.clone()))];
    for ((name, [w, h], _), data) in images.into_iter().zip(&texels) {
        let mut tpl = vec![0; 64];
        tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
        tpl[20..32].copy_from_slice(&[0, h, 0, w, 0, 0, 0, 4, 0, 0, 0, 64]);
        tpl.extend(data);
        files.push((name, tpl));
    }
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let mut host = rig().expect("reference renderer was available");
    let mut gpu = GpuPort::default();
    gpu.start_thread(host.mem.view(), || {});
    let packed = window_fixture_archive(&files);
    let archive = Archive::parse(&packed).unwrap();
    let loaded = gpu
        .load_rlyt_layout(&archive, b"frame.brlyt", b"", raster)
        .unwrap();
    assert!(gpu.submit_rlyt_layout(&loaded, efb, clip, 0.25).unwrap());
    gpu.feed(&copy.0, &host.mem, &mut Vec::new());
    let out = gpu.take_output();
    assert_eq!(out.draw_ops, 9);
    assert_eq!(out.new_textures.len(), 9);
    for (cmd, (image, ..)) in out.cmds.iter().zip(draws) {
        let Cmd::Draw(draw) = cmd else {
            panic!("expected a frame draw: {cmd:?}")
        };
        assert_eq!(
            out.shadings[draw.shading as usize].0[sh::TEX],
            out.new_textures[image].id
        );
    }
    assert!(matches!(
        out.cmds.last(),
        Some(Cmd::CopyXfb { addr: XFB, .. })
    ));
    let (actual, actual_xfb) = snapshot(&mut host, &out);
    if let Some(i) = actual
        .color
        .as_chunks::<4>()
        .0
        .iter()
        .zip(expected.color.as_chunks::<4>().0)
        .position(|(actual, expected)| actual != expected)
    {
        let (x, y) = (i % 640, i / 640);
        assert_eq!(px(&actual, x, y), px(&expected, x, y), "EFB at ({x}, {y})");
    }
    assert!(actual.depth == expected.depth);
    assert_eq!(
        (actual_xfb.width, actual_xfb.height),
        (expected_xfb.width, expected_xfb.height)
    );
    assert!(actual_xfb.rgba == expected_xfb.rgba);

    // A later table entry aliases the first frame record.
    window[0xb0..0xb4].copy_from_slice(&0xbcu32.to_be_bytes());
    files[0].1 = layout(window);
    let bad = window_fixture_archive(&files);
    assert!(matches!(
        gpu.load_rlyt_layout(&Archive::parse(&bad).unwrap(), b"frame.brlyt", b"", raster),
        Err(HostPortError::Layout(
            host_rlyt::Error::MalformedSection { .. }
        ))
    ));
    let declined = gpu.take_output();
    assert!(declined.cmds.is_empty() && declined.new_textures.is_empty());
    for (i, data) in texels.iter().enumerate() {
        host.mem
            .ram_mut(0x8000_0000 + image_addr(i), data.len())
            .unwrap()
            .copy_from_slice(data);
    }
    for stream in [&reference, &copy] {
        gpu.feed(&stream.0, &host.mem, &mut Vec::new());
    }
    let fallback = gpu.take_output();
    let (actual, actual_xfb) = snapshot(&mut host, &fallback);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert!(actual_xfb.rgba == expected_xfb.rgba);
}

fn window_fixture_archive(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let nodes = 2 + files.len();
    let mut strings = b"\0timg\0".to_vec();
    let names: Vec<_> = files
        .iter()
        .map(|(name, _)| {
            let offset = strings.len() as u32;
            strings.extend(name.bytes().chain([0]));
            offset
        })
        .collect();
    let header = nodes * 12 + strings.len();
    let data = (32 + header).next_multiple_of(32);
    let mut archive = vec![0; data];
    set_archive_words(
        &mut archive,
        0,
        &[0x55aa_382d, 32, header as u32, data as u32],
    );
    set_archive_words(&mut archive, 32, &[0x0100_0000, 0, nodes as u32]);
    set_archive_words(&mut archive, 56, &[0x0100_0001, 0, nodes as u32]);
    archive[32 + nodes * 12..32 + header].copy_from_slice(&strings);
    for (i, ((_, bytes), name)) in files.iter().zip(names).enumerate() {
        let at = archive.len().next_multiple_of(32);
        archive.resize(at, 0);
        let node = if i == 0 { 1 } else { i + 2 };
        set_archive_words(
            &mut archive,
            32 + node * 12,
            &[name, at as u32, bytes.len() as u32],
        );
        archive.extend(bytes);
    }
    archive
}

#[test]
fn bounding_pane_child_matches_fifo_beyond_its_bounds() {
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive;
    use gx::{texture::RGB565, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x6000;
    let Some(mut fifo) = rig() else { return };
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let clip = Rect {
        x: 79,
        y: 63,
        w: 32,
        h: 18,
    };
    let texels = [[0xf8, 0].repeat(16), [0, 0x1f].repeat(16)]
        .concat()
        .repeat(2);
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, texels.len())
        .unwrap()
        .copy_from_slice(&texels);
    let mut before = setup();
    before
        .cp(0x60, 0)
        .bp(0x40, 0x1f)
        .quad(0.0, 0.0, 640.0, 528.0, 1.0, [0, 0, 0, 255]);
    before
        .bp(0x20, (342 + 63) | ((342 + 79) << 12))
        .bp(0x21, (342 + 80) | ((342 + 110) << 12));
    let mut picture_state = Stream(Vec::new());
    picture_state
        .cp(0x60, 1)
        .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7]);
    texture(&mut picture_state, 0, TEX0, RGB565);
    picture_state
        .bp(0x00, 0x11)
        .bp(0x28, 0x40)
        .bp(0xc0, 0x8_f8af)
        .bp(0xc1, 0x8_f2f0)
        .bp(0x41, 0xf4a9)
        .bp(0x40, 0x1f);
    let quad = |[x0, y0, x1, y1]: [f32; 4], a: u8| {
        let mut stream = Stream(vec![0x80, 0, 4]);
        for ([x, y], uv) in [
            ([x0, y0], [0.0f32, 0.0]),
            ([x1, y0], [1.0, 0.0]),
            ([x1, y1], [1.0, 1.0]),
            ([x0, y1], [0.0, 1.0]),
        ] {
            for value in [x, y, 0.25] {
                stream.0.extend(value.to_be_bytes());
            }
            stream.0.extend([255, 255, 255, a]);
            for value in uv {
                stream.0.extend(value.to_be_bytes());
            }
        }
        stream
    };
    let child = quad([90.0, 66.0, 78.0, 74.0], 128);
    let sibling = quad([96.0, 64.0, 104.0, 72.0], 255);
    let mut copy_fifo = Stream(Vec::new());
    copy_fifo
        .bp(0x49, 72 | (56 << 10))
        .bp(0x4a, 39 | (31 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let snapshot = |rig: &mut Rig, out: &gx::Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };

    let [canvas, textures, material] = modulate_picture_sections(0);
    let pane = |flags: u8, alpha: u8, [x, y, scale_x, w, h]: [f32; 5]| {
        let mut data = vec![0; 28];
        data[..3].copy_from_slice(&[flags, 0, alpha]);
        for value in [x, y, 0.0, 0.0, 0.0, 0.0, scale_x, 1.0, w, h] {
            data.extend(value.to_be_bytes());
        }
        data
    };
    let picture = |[x, y, w, h]: [f32; 4]| {
        let mut data = pane(1, 255, [x, y, 1.0, w, h]);
        data.extend([255; 16]);
        data.extend([0, 0, 1, 0]);
        for value in [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0] {
            data.extend(value.to_be_bytes());
        }
        data
    };
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 4, 0, 0, 0, 64]);
    tpl.extend(texels);

    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    for visible in [true, false] {
        for stream in [&before, &picture_state] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        if visible {
            fifo.gpu.feed(&child.0, &fifo.mem, &mut Vec::new());
        }
        for stream in [&sibling, &copy_fifo] {
            fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
        }
        let reference = fifo.gpu.take_output();
        let (expected, expected_xfb) = snapshot(&mut fifo, &reference);
        let black = [0, 0, 0, 255];
        assert_eq!(px(&expected, 78, 69), black);
        assert_eq!(
            px(&expected, 81, 69),
            if visible { [0, 0, 128, 255] } else { black }
        );
        assert_eq!(
            px(&expected, 87, 69),
            if visible { [128, 0, 0, 255] } else { black }
        );
        assert_eq!(px(&expected, 102, 69), [0, 0, 255, 255]);
        assert_eq!(
            expected.depth[69 * 640 + 81],
            if visible { 0x40_0000 } else { 0xff_ffff }
        );
        assert_eq!(expected.depth[69 * 640 + 102], 0x40_0000);

        let layout = rlyt_sections([
            (b"lyt1", canvas.clone()),
            (b"txl1", textures.clone()),
            (b"mat1", material.clone()),
            (b"pan1", pane(1, 255, [0.0, 0.0, 1.0, 0.0, 0.0])),
            (b"pas1", Vec::new()),
            (
                b"bnd1",
                pane(2 | u8::from(visible), 128, [100.0, -60.0, -1.0, 2.0, 3.0]),
            ),
            (b"pas1", Vec::new()),
            (b"pic1", picture([10.0, -6.0, 12.0, 8.0])),
            (b"pae1", Vec::new()),
            (b"pic1", picture([96.0, -64.0, 8.0, 8.0])),
            (b"pae1", Vec::new()),
        ]);
        let packed = picture_archive(&layout, &tpl);
        let archive = Archive::parse(&packed).unwrap();
        let loaded = port
            .load_rlyt_layout(
                &archive,
                b"pack/blyt/plate.brlyt",
                b"pack",
                Raster {
                    blend: 8,
                    zmode: 0x1f,
                    cull: 0,
                    efb_alpha: true,
                },
            )
            .unwrap();
        port.feed(&before.0, &host.mem, &mut Vec::new());
        assert!(port.submit_rlyt_layout(&loaded, efb, clip, 0.25).unwrap());
        port.feed(&copy_fifo.0, &host.mem, &mut Vec::new());
        port.release_rlyt_layout(loaded);
        let output = port.take_output();
        assert_eq!(output.draw_ops, 2 + u32::from(visible));
        let (actual, actual_xfb) = snapshot(&mut host, &output);
        assert!(actual.color == expected.color && actual.depth == expected.depth);
        assert_eq!(
            (actual_xfb.width, actual_xfb.height),
            (expected_xfb.width, expected_xfb.height)
        );
        assert!(actual_xfb.rgba == expected_xfb.rgba);
        port.recycle(output);
        host.r.evict(&port.take_output().evicted);
    }
}

#[test]
fn rlyt_authored_alpha_compare_matches_fifo_after_tev() {
    assert_rlyt_tev_and_alpha_compare(RlytTev::Modulate);
}

#[test]
fn textured_rlyt_signed_tev_offset_matches_fifo_through_xfb() {
    assert_rlyt_tev_and_alpha_compare(RlytTev::SignedOffset);
}

#[test]
fn rlyt_authored_tev_swaps_match_fifo_after_channel_selection() {
    assert_rlyt_tev_and_alpha_compare(RlytTev::Swap);
}

#[test]
fn rlyt_authored_konst_modulation_matches_fifo_and_xfb() {
    assert_rlyt_tev_and_alpha_compare(RlytTev::Konst);
}

#[test]
fn rlyt_omitted_material_records_match_fifo_sdk_defaults() {
    assert_rlyt_tev_and_alpha_compare(RlytTev::Defaults);
}

#[test]
fn rlyt_authored_two_stage_tev_preserves_intermediate_clamp() {
    assert_rlyt_tev_and_alpha_compare(RlytTev::TwoStage);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RlytTev {
    Modulate,
    SignedOffset,
    Swap,
    Konst,
    Defaults,
    TwoStage,
}

fn assert_rlyt_tev_and_alpha_compare(tev: RlytTev) {
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive;
    use gx::{sh, texture::RGBA8, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0x6000;
    let Some(mut fifo) = rig() else { return };
    let signed_offset = tev == RlytTev::SignedOffset;
    let swapped = tev == RlytTev::Swap;
    let use_konst = tev == RlytTev::Konst;
    let use_defaults = tev == RlytTev::Defaults;
    let two_stage = tev == RlytTev::TwoStage;
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let clip = if signed_offset || two_stage {
        Rect {
            x: 64,
            y: 66,
            w: 32,
            h: 54,
        }
    } else {
        efb
    };
    let (tex_rgb, vertex_rgb) = match tev {
        RlytTev::Modulate => ([0, 255, 0], [255, 255, 255]),
        RlytTev::SignedOffset => ([128, 192, 64], [128, 192, 255]),
        RlytTev::Swap => ([0, 192, 128], [128, 192, 255]),
        RlytTev::Konst => ([80, 210, 144], [255, 255, 255]),
        RlytTev::Defaults => ([0, 255, 0], [255, 128, 0]),
        RlytTev::TwoStage => ([192, 64, 32], [128, 192, 64]),
    };
    let vertex_color = |alpha| {
        let [r, g, b] = vertex_rgb;
        if swapped {
            [r, g, alpha, b]
        } else {
            [r, g, b, alpha]
        }
    };
    let alphas = [32, 64, 80, 96, 128, 160, 192, 224u8];
    // Packed RGBA8 tiles with eight bands in A or, for the swap, R.
    let tile = |a: &[u8]| {
        let mut bytes = a
            .iter()
            .flat_map(|&band| {
                if swapped {
                    [64, band]
                } else {
                    [band, tex_rgb[0]]
                }
            })
            .collect::<Vec<_>>()
            .repeat(4);
        bytes.extend([tex_rgb[1], tex_rgb[2]].repeat(16));
        bytes
    };
    let pixels = [tile(&alphas[..4]), tile(&alphas[4..])].concat().repeat(2);
    let set_texture = |rig: &mut Rig| {
        rig.mem
            .ram_mut(0x8000_0000 + TEX0, pixels.len())
            .unwrap()
            .copy_from_slice(&pixels);
    };
    set_texture(&mut fifo);

    // File compare bytes, independently authored BP word, and expected survivors.
    let mut rows = [
        ([0x36, 0, 64, 160], 0x1e_a040, 255u8, 0b0011_1110), // >=64 AND <=160
        ([0x41, 1, 64, 160], 0x61_a040, 255, 0b1100_0001),   // <64 OR >160
        ([0x16, 2, 60, 90], 0x8e_5a3c, 128, 0b1100_1111),    // >=60 XOR <90, modulated
        ([0x41, 3, 64, 160], 0xe1_a040, 255, 0b0011_1110),   // <64 XNOR >160
    ];
    // Selected stage bytes (factor/offset and clamp/selector for each
    // lane), independent BP words (RGB, alpha, KSEL), and blended source RGB.
    let konst_stages = [
        (
            [0xfe, 0x71, 0x75, 1],
            [0x8_f8ef, 0x8_f2f0, 0x00e4],
            [40, 158, 36],
        ),
        (
            [0xfe, 0x21, 0x76, 0xb9],
            [0x8_f8ef, 0x8_f370, 0x2e44],
            [40, 106, 73],
        ),
        (
            [0xfa, 1, 0x76, 0x21],
            [0x8_f8af, 0x8_f370, 0x0804],
            [80, 210, 144],
        ),
        (
            [0xfe, 0xc9, 0x76, 0xe1],
            [0x8_f8ef, 0x8_f370, 0x3994],
            [23, 59, 41],
        ),
    ];
    if use_konst {
        rows[1].3 = 0b0000_1111; // K3 green halves alpha.
        rows[2].2 = 208; // Fixed fractional alpha ignores this vertex alpha.
        rows[3].3 = 0b0111_1000; // K0 alpha scales by about three quarters.
    }
    if use_defaults {
        for (i, row) in rows.iter_mut().enumerate() {
            // Only the XOR row has an authored alpha comparison.
            if i != 2 {
                row.1 = 0x3f_0000; // ALWAYS AND ALWAYS
                row.3 = 0xff;
            }
        }
    }
    let mut stream = setup();
    stream
        .cp(0x60, 1)
        .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22))
        .xf(0x103f, &[1])
        .xf(0x1040, &[5 << 7]);
    texture(&mut stream, 0, TEX0, RGBA8);
    if signed_offset || two_stage {
        stream
            .bp(0x20, (342 + 66) | ((342 + 64) << 12))
            .bp(0x21, (342 + 119) | ((342 + 95) << 12));
    }
    if signed_offset {
        stream.bp(0xe4, 0x07_e0).bp(0xe5, 0x7d_0100); // C1 [-32, -48, 256, 0].
    }
    if two_stage {
        stream.bp(0xe4, 0x0080).bp(0xe5, 0x7a_0080); // C1 [128, -96, 128, 0].
    }
    if use_konst {
        stream
            .bp(0xe0, 0x8c_0007)
            .bp(0xe1, 0x80_b011)
            .bp(0xe2, 0x84_f01f)
            .bp(0xe3, 0x82_b048)
            .bp(0xe4, 0x87_f080)
            .bp(0xe5, 0x8c_0040)
            .bp(0xe6, 0x8f_90d3)
            .bp(0xe7, 0x88_00e9);
    }
    let combiner = |tev: RlytTev| {
        let mut fifo = Stream(Vec::new());
        if tev == RlytTev::TwoStage {
            fifo.bp(0x00, 0x411) // 1 texgen, 1 raster channel, 2 stages.
                .bp(0xc0, 0x8_f8c4)
                .bp(0xc1, 0x8_ffc0) // Texture + C1, texture alpha.
                .bp(0xc2, 0x8_f0af)
                .bp(0xc3, 0x8_e2f0); // PREV times raster.
            return fifo;
        }
        fifo.bp(0x00, 0x11);
        if tev == RlytTev::Swap {
            // Raster 1 = GARB, texture 3 = BAGR. Texture red supplies alpha.
            fifo.bp(0xf8, 13).bp(0xf9, 8).bp(0xfc, 14).bp(0xfd, 1);
        }
        if tev == RlytTev::Defaults {
            fifo.bp(0xfa, 5).bp(0xfb, 13); // SDK swap table 2 = GGGA.
        }
        fifo.bp(
            0xc0,
            if tev == RlytTev::SignedOffset {
                0x8_f8a4
            } else {
                0x8_f8af
            },
        )
        .bp(
            0xc1,
            match tev {
                RlytTev::Swap => 0x8_f2fd,
                RlytTev::Defaults => 0x8_f2f2,
                _ => 0x8_f2f0,
            },
        );
        fifo
    };
    let mut draws = Stream(Vec::new());
    draws
        .bp(0x28, 0x40) // Only stage 0 has a texture enabled.
        .bp(0x41, 0xf4a9)
        .bp(0x40, 0x1f);
    for (index, (_, bp, alpha, _)) in rows.into_iter().enumerate() {
        if use_konst {
            let [rgb, alpha, sel] = konst_stages[index].1;
            draws.bp(0xc0, rgb).bp(0xc1, alpha).bp(0xf6, sel);
        }
        draws.bp(0xf3, bp);
        let y = 64.0 + 16.0 * index as f32;
        draws.0.extend([0x80, 0, 4]);
        for ([x, y], uv) in [
            ([64.0f32, y], [0.0f32, 0.0]),
            ([96.0, y], [1.0, 0.0]),
            ([96.0, y + 8.0], [1.0, 1.0]),
            ([64.0, y + 8.0], [0.0, 1.0]),
        ] {
            for value in [x, y, 0.25] {
                draws.0.extend(value.to_be_bytes());
            }
            draws.0.extend(vertex_color(alpha));
            for value in uv {
                draws.0.extend(value.to_be_bytes());
            }
        }
    }
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 47 | (71 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    for source in [&stream, &combiner(tev), &draws, &copy] {
        fifo.gpu.feed(&source.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    let snapshot = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let (expected, expected_xfb) = snapshot(&mut fifo, &reference);
    for (row, (_, _, vertex_alpha, survivors)) in rows.into_iter().enumerate() {
        for (band, tex_alpha) in alphas.into_iter().enumerate() {
            let x = 66 + band * 4;
            let y = 68 + row * 16;
            let passes = survivors & (1 << band) != 0;
            let alpha = if !passes {
                0
            } else if use_konst {
                match row {
                    0 => tex_alpha, // Raster alpha stays selected.
                    1 | 2 => tex_alpha / 2,
                    _ => (u16::from(tex_alpha) * 3 / 4) as u8,
                }
            } else if vertex_alpha == 128 {
                tex_alpha / 2
            } else {
                tex_alpha
            };
            let blend = |channel| ((channel * u16::from(alpha) + 127) / 255) as u8;
            let rgba = match tev {
                RlytTev::Modulate => [0, alpha, 0, 255],
                RlytTev::Defaults => [0, blend(128), 0, 255],
                // Clamped [255, 0, 160] modulated by raster [128, 192, 64].
                RlytTev::TwoStage => [blend(128), 0, blend(40), 255],
                // Texture times vertex plus signed C1, saturated before blend.
                RlytTev::SignedOffset => [blend(32), blend(97), blend(255), 255],
                // [128,64,192] times [192,255,128] after the channel swaps.
                RlytTev::Swap => [blend(96), blend(64), blend(96), 255],
                RlytTev::Konst => {
                    let [r, g, b] = konst_stages[row].2.map(blend);
                    [r, g, b, 255]
                }
            };
            assert!(
                near(px(&expected, x, y), rgba),
                "FIFO row {row}, band {band}: {:?}",
                px(&expected, x, y)
            );
            assert_eq!(
                expected.depth[y * 640 + x],
                if passes { 0x40_0000 } else { 0xff_ffff }
            );
        }
    }

    if signed_offset || two_stage {
        assert_eq!(px(&expected, 70, 64), [0, 0, 0, 255]); // Top of passing band is clipped.
        assert_eq!(expected.depth[64 * 640 + 70], 0xff_ffff);
    }
    if signed_offset || swapped || two_stage {
        let mut wrong = rig().expect("reference renderer was available");
        set_texture(&mut wrong);
        // With two stages, the control modulates before adding the same C1.
        let control = if two_stage {
            RlytTev::SignedOffset
        } else {
            RlytTev::Modulate
        };
        for source in [&stream, &combiner(control), &draws, &copy] {
            wrong.gpu.feed(&source.0, &wrong.mem, &mut Vec::new());
        }
        let output = wrong.gpu.take_output();
        let (wrong, wrong_xfb) = snapshot(&mut wrong, &output);
        assert_ne!(px(&wrong, 70, 68), px(&expected, 70, 68));
        if swapped {
            assert_eq!(wrong.depth[68 * 640 + 66], 0x40_0000);
            assert_ne!(wrong.depth[68 * 640 + 66], expected.depth[68 * 640 + 66]);
        } else {
            assert!(wrong.depth == expected.depth);
        }
        assert!(wrong_xfb.rgba != expected_xfb.rgba);
    }

    let [canvas, textures, original] = modulate_picture_sections(0);
    let mut materials = vec![0, 4, 0, 0];
    let mut offset = 28u32;
    let mut records = Vec::with_capacity(4);
    for (i, (authored, _, _, _)) in rows.into_iter().enumerate() {
        materials.extend(offset.to_be_bytes());
        let mut record = original[8..].to_vec();
        record[96..100].copy_from_slice(&authored);
        if signed_offset {
            record[85] = 0x4a; // RGB D = C1.
            for (field, value) in record[28..36]
                .as_chunks_mut::<2>()
                .0
                .iter_mut()
                .zip([-32i16, -48, 256, 0])
            {
                *field = value.to_be_bytes();
            }
        }
        if swapped {
            record[76..80].copy_from_slice(&[0xe4, 0x8d, 0xe4, 0x1e]);
            record[83] = 0x1a; // raster 1, texture 3
        }
        if use_konst {
            record[44..60].copy_from_slice(&[
                7, 11, 17, 192, 31, 43, 72, 79, 128, 192, 64, 127, 211, 128, 233, 249,
            ]);
            let [rgb, rgb_op, alpha, alpha_op] = konst_stages[i].0;
            record[85] = rgb;
            record[87] = rgb_op;
            record[89] = alpha;
            record[91] = alpha_op;
        }
        if use_defaults {
            let explicit_alpha = i == 2;
            let flags = 0x0004_0101u32 | (u32::from(explicit_alpha) << 23);
            record[60..64].copy_from_slice(&flags.to_be_bytes());
            record[83] = 4; // Raster selector 2.
            record.truncate(if explicit_alpha { 100 } else { 96 });
            record.drain(72..80); // Omit channel control and swap table.
        }
        if two_stage {
            record[60..64].copy_from_slice(&0x0388_1101u32.to_be_bytes());
            record[28..36].copy_from_slice(&[0, 128, 0xff, 0xa0, 0, 128, 0, 0]);
            record[80..96]
                .copy_from_slice(&[0, 4, 0, 0, 0x8f, 0x4c, 0, 1, 0x77, 0x47, 0, 1, 0, 0, 0, 0]);
            record.splice(
                96..96,
                [
                    0xff, 4, 0xff, 0, 0x0f, 0xfa, 0, 1, 0x07, 0x75, 0, 1, 0, 0, 0, 0,
                ],
            );
        }
        offset += record.len() as u32;
        records.push(record);
    }
    materials.extend(records.into_iter().flatten());
    let pane = |[x, y, w, h]: [f32; 4]| {
        let mut data = vec![0; 28];
        data[..3].copy_from_slice(&[1, 0, 255]);
        for value in [x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, w, h] {
            data.extend(value.to_be_bytes());
        }
        data
    };
    let [and, or, xor, xnor] = std::array::from_fn(|i| {
        let mut data = pane([64.0, -64.0 - i as f32 * 16.0, 32.0, 8.0]);
        data.extend(vertex_color(rows[i].2).repeat(4));
        data.extend([0, i as u8, 1, 0]);
        for value in [0.0f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0] {
            data.extend(value.to_be_bytes());
        }
        data
    });
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", textures),
        (b"mat1", materials),
        (b"pan1", pane([0.0; 4])),
        (b"pas1", Vec::new()),
        (b"pic1", and),
        (b"pic1", or),
        (b"pic1", xor),
        (b"pic1", xnor),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 6, 0, 0, 0, 64]);
    tpl.extend_from_slice(&pixels);
    let packed = picture_archive(&layout, &tpl);
    let archive = Archive::parse(&packed).unwrap();
    let mut host = rig().expect("reference renderer was available");
    let mut gpu = GpuPort::default();
    gpu.start_thread(host.mem.view(), || {});
    let loaded = gpu
        .load_rlyt_layout(
            &archive,
            b"pack/blyt/plate.brlyt",
            b"pack",
            Raster {
                blend: 8,
                zmode: 0x1f,
                cull: 0,
                efb_alpha: true,
            },
        )
        .unwrap();
    assert!(gpu.submit_rlyt_layout(&loaded, efb, clip, 0.25).unwrap());
    gpu.feed(&copy.0, &host.mem, &mut Vec::new());
    let out = gpu.take_output();
    assert_eq!(out.draw_ops, 4);
    assert_eq!(out.new_textures.len(), 1);
    assert!(matches!(
        out.cmds.last(),
        Some(Cmd::CopyXfb { addr: XFB, .. })
    ));
    for (i, (command, (_, bp, _, _))) in out.cmds[..4].iter().zip(rows).enumerate() {
        let Cmd::Draw(draw) = command else {
            panic!("expected a picture draw")
        };
        let words = out.shadings[draw.shading as usize].0;
        assert_eq!(words[sh::ALPHA_TEST], bp);
        if use_konst {
            let [rgb, alpha, sel] = konst_stages[i].1;
            assert_eq!(words[sh::ENV..sh::ENV + 2], [rgb, alpha]);
            assert_eq!(words[sh::KSEL], sel);
        }
        if use_defaults {
            assert_eq!(words[sh::KSEL..sh::KSEL + 8], [4, 14, 0, 12, 5, 13, 10, 14]);
            assert_eq!(words[sh::BLEND], 0xf4a9);
        }
        if two_stage {
            assert_eq!(words[sh::GENMODE], 0x411);
            assert_eq!(words[sh::TREF], 0x40);
            assert_eq!(
                words[sh::ENV..sh::ENV + 4],
                [0x8_f8c4, 0x8_ffc0, 0x8_f0af, 0x8_e2f0]
            );
        }
    }
    let (actual, actual_xfb) = snapshot(&mut host, &out);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert_eq!(
        (actual_xfb.width, actual_xfb.height),
        (expected_xfb.width, expected_xfb.height)
    );
    assert!(actual_xfb.rgba == expected_xfb.rgba);
}

#[test]
fn untextured_rlyt_tev_matches_fifo_through_xfb() {
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive;
    use gx::{sh, Cmd, Raster, Rect, NO_TEXTURE};
    use render::XfbSelection;

    const XFB: u32 = 0x6800;
    let Some(mut fifo) = rig() else { return };
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let clip = Rect {
        x: 66,
        y: 65,
        w: 28,
        h: 22,
    };
    let mut before = setup();
    before
        .bp(0x40, 0x1f)
        .quad(0.0, 0.0, 640.0, 528.0, 1.0, [0, 0, 0, 255]);
    let fifo_draws = |ra| {
        let mut draws = Stream(Vec::new());
        draws
            .bp(0x20, (342 + 65) | ((342 + 66) << 12))
            .bp(0x21, (342 + 86) | ((342 + 93) << 12))
            .xf(0x103f, &[0])
            .bp(0x00, 0x10) // one color channel, one TEV stage, no texgens
            .bp(0x28, 0) // texture disabled, COLOR0A0
            .bp(0xe4, ra)
            .bp(0xe5, 0x08_0180) // C1 green 128, blue 384
            .bp(0xc0, 0x8_fac4) // vertex RGB + signed C1
            .bp(0xc1, 0x8_eaf0) // A1 * vertex alpha
            .bp(0xf3, 0x3e_0030) // alpha >= 48 AND always
            .bp(0x41, 0xf4a9)
            .quad(64.0, 64.0, 96.0, 80.0, 0.25, [192, 128, 64, 96])
            .quad(64.0, 80.0, 96.0, 88.0, 0.25, [192, 128, 64, 32]);
        draws
    };
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 47 | (39 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    let snapshot = |rig: &mut Rig, output: &gx::Output| {
        rig.r
            .render(output, &output.vertices, true, XFB, 0, 0)
            .unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    for stream in [&before, &fifo_draws(0x08_07c0), &copy] {
        // A1 = 128; R1 = -64
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let reference = fifo.gpu.take_output();
    assert!(reference.new_textures.is_empty());
    let (expected, expected_xfb) = snapshot(&mut fifo, &reference);
    for (x, y, rgba, depth) in [
        (66, 65, [24, 48, 48, 255], 0x40_0000),
        (93, 79, [24, 48, 48, 255], 0x40_0000),
        (65, 65, [0, 0, 0, 255], 0xff_ffff),
        (94, 79, [0, 0, 0, 255], 0xff_ffff),
        (80, 84, [0, 0, 0, 255], 0xff_ffff),
    ] {
        assert!(
            near(px(&expected, x, y), rgba),
            "({x}, {y}): {:?}",
            px(&expected, x, y)
        );
        assert_eq!(expected.depth[y * 640 + x], depth);
    }
    for stream in [&before, &fifo_draws(0x08_0080), &copy] {
        // incorrect positive red
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let wrong = fifo.gpu.take_output();
    let (wrong, wrong_xfb) = snapshot(&mut fifo, &wrong);
    assert_ne!(px(&wrong, 66, 65), px(&expected, 66, 65));
    assert!(wrong.depth == expected.depth && wrong_xfb.rgba != expected_xfb.rgba);

    let [canvas, _, _] = modulate_picture_sections(0);
    let mut mat = vec![0; 72];
    mat[..8].copy_from_slice(&[0, 1, 0, 0, 0, 0, 0, 16]);
    mat[68..72].copy_from_slice(&0x0384_1000u32.to_be_bytes());
    for (field, channel) in mat[36..44]
        .as_chunks_mut::<2>()
        .0
        .iter_mut()
        .zip([-64i16, 128, 384, 128])
    {
        *field = channel.to_be_bytes(); // RLYT's second TEV register color, RGBA as s16
    }
    mat.extend([1, 1, 0, 0, 0xe4, 0, 0, 0]); // vertex color/alpha, identity swap
    mat.extend([
        0xff, 4, 0xff, 0, 0xaf, 0x4c, 0, 1, 0x27, 0x75, 0, 1, 0, 0, 0, 0,
    ]);
    mat.extend([0x76, 0, 48, 0, 1, 4, 5, 15]); // alpha comparison and blend
    let pane = |flags, alpha, [x, y, w, h]: [f32; 4]| {
        let mut data = vec![0; 28];
        data[..3].copy_from_slice(&[flags, 0, alpha]);
        for value in [x, y, 0.0f32, 0.0, 0.0, 0.0, 1.0, 1.0, w, h] {
            data.extend(value.to_be_bytes());
        }
        data
    };
    let picture = |alpha, y, h| {
        let mut data = pane(1, alpha, [64.0f32, y, 32.0, h]);
        data.extend([192, 128, 64, 255].repeat(4));
        data.extend([0; 4]); // material 0, no authored UVs
        data
    };
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"mat1", mat),
        (b"pan1", pane(3, 128, [0.0; 4])),
        (b"pas1", Vec::new()),
        (b"pic1", picture(192, -64.0, 16.0)),
        (b"pic1", picture(64, -80.0, 8.0)),
        (b"pae1", Vec::new()),
    ]);
    let packed = picture_archive(&layout, &[]); // no usable texture data
    let archive = Archive::parse(&packed).unwrap();
    let mut host = rig().expect("reference renderer was available");
    let mut gpu = GpuPort::default();
    gpu.start_thread(host.mem.view(), || {});
    gpu.feed(&before.0, &host.mem, &mut Vec::new());
    let material = gpu
        .load_rlyt_layout(
            &archive,
            b"pack/blyt/plate.brlyt",
            b"pack",
            Raster {
                blend: 8,
                zmode: 0x1f,
                cull: 0,
                efb_alpha: true,
            },
        )
        .unwrap();
    assert!(gpu.submit_rlyt_layout(&material, efb, clip, 0.25).unwrap());
    gpu.feed(&copy.0, &host.mem, &mut Vec::new());
    gpu.release_rlyt_layout(material);
    let out = gpu.take_output();
    assert!(out.new_textures.is_empty() && out.evicted.is_empty());
    let [Cmd::Draw(_), Cmd::Draw(first), Cmd::Draw(second), Cmd::CopyXfb { addr: XFB, .. }] =
        out.cmds.as_slice()
    else {
        panic!("expected the FIFO clear, two RLYT quads and the XFB copy");
    };
    for draw in [first, second] {
        let words = &out.shadings[draw.shading as usize].0;
        assert_eq!(draw.scissor, clip);
        assert_eq!(&words[sh::TEX..sh::TEX + 8], &[NO_TEXTURE; 8]);
    }
    let (actual, actual_xfb) = snapshot(&mut host, &out);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert_eq!(
        (actual_xfb.width, actual_xfb.height),
        (expected_xfb.width, expected_xfb.height)
    );
    assert!(actual_xfb.rgba == expected_xfb.rgba);
    gpu.recycle(out);
    assert!(gpu.take_output().evicted.is_empty());
}

#[test]
fn rlyt_authored_blend_modes_match_fifo_over_existing_efb() {
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive;
    use gx::{sh, Cmd, Raster, Rect};
    use render::XfbSelection;

    const XFB: u32 = 0xa000;
    const INCOMING: [u8; 4] = [64, 192, 240, 96];
    const BACKGROUND: [u8; 4] = [96, 80, 160, 192];
    let Some(mut fifo) = rig() else { return };
    // Authored mode/factors, independent FIFO words, and EFB colors over
    // the destination. The unequal factors depend on both alpha channels.
    let cases = [
        ([0, 7, 6, 4], 0x47d8, INCOMING),
        ([1, 6, 4, 15], 0xf699, [84, 175, 241, 145]),
        ([3, 0, 0, 5], 0x5819, [32, 0, 0, 96]),
    ];
    let mut before = setup();
    before
        .bp(0x40, 0x1f)
        .quad(56.0, 56.0, 168.0, 88.0, 0.75, BACKGROUND);
    let mut draws = Stream(Vec::new());
    for (i, (_, bp, _)) in cases.into_iter().enumerate() {
        let x = 64.0 + i as f32 * 32.0;
        draws
            .bp(0x41, bp)
            .quad(x, 64.0, x + 24.0, 80.0, 0.25, INCOMING);
    }
    let mut copy = Stream(Vec::new());
    copy.bp(0x49, 56 | (56 << 10))
        .bp(0x4a, 111 | (31 << 10))
        .bp(0x4b, XFB >> 5)
        .bp(0x52, 1 << 14);
    for stream in [&before, &draws, &copy] {
        fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    }
    let snapshot = |rig: &mut Rig, out: &gx::Output| {
        rig.r.render(out, &out.vertices, true, XFB, 0, 0).unwrap();
        (
            rig.r.efb_snapshot().unwrap(),
            rig.r
                .xfb_snapshot(XfbSelection::Exact(XFB))
                .unwrap()
                .unwrap(),
        )
    };
    let reference = fifo.gpu.take_output();
    let (expected, expected_xfb) = snapshot(&mut fifo, &reference);
    for (i, (_, _, rgba)) in cases.into_iter().enumerate() {
        let x = 72 + i * 32;
        let pixel = px(&expected, x, 72);
        assert!(near(pixel, rgba), "blend mode {i}: {pixel:?}");
        assert_eq!(expected.depth[72 * 640 + x], 0x40_0000);
    }
    assert_eq!(px(&expected, 90, 72), BACKGROUND);
    assert_eq!(expected.depth[72 * 640 + 90], 0xc0_0000);

    let [canvas, _, _] = modulate_picture_sections(0);
    let mut mat = vec![0, 3, 0, 0];
    // Three 96-byte, textureless materials. Their TEV stages pass through
    // vertex color and alpha via C1 = [0, 0, 0, 255].
    for offset in [24u32, 120, 216] {
        mat.extend(offset.to_be_bytes());
    }
    for (blend, _, _) in cases {
        let mut record = [0; 64];
        record[34..36].copy_from_slice(&255i16.to_be_bytes());
        record[60..64].copy_from_slice(&0x0384_1000u32.to_be_bytes());
        mat.extend(record);
        mat.extend([1, 1, 0, 0, 0xe4, 0, 0, 0]);
        mat.extend([
            0xff, 4, 0xff, 0, 0xaf, 0x4c, 0, 1, 0x27, 0x75, 0, 1, 0, 0, 0, 0,
        ]);
        mat.extend([0x77, 0, 0, 0]);
        mat.extend(blend);
    }
    let pane = |x, y, w, h| {
        let mut data = vec![0; 28];
        data[..3].copy_from_slice(&[1, 0, 255]);
        for word in [x, y, 0.0f32, 0.0, 0.0, 0.0, 1.0, 1.0, w, h] {
            data.extend(word.to_be_bytes());
        }
        data
    };
    let picture = |i: u8| {
        let mut data = pane(64.0 + f32::from(i) * 32.0, -64.0, 24.0, 16.0);
        data.extend(INCOMING.repeat(4));
        data.extend([0, i, 0, 0]); // material slot and no authored UVs
        data
    };
    let layout = rlyt_sections([
        (b"lyt1", canvas),
        (b"mat1", mat),
        (b"pan1", pane(0.0, 0.0, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pic1", picture(0)),
        (b"pic1", picture(1)),
        (b"pic1", picture(2)),
        (b"pae1", Vec::new()),
    ]);
    let packed = picture_archive(&layout, &[]);
    let archive = Archive::parse(&packed).unwrap();
    let mut host = rig().expect("reference renderer was available");
    let mut port = GpuPort::default();
    port.start_thread(host.mem.view(), || {});
    let mut events = Vec::new();
    port.feed(&before.0, &host.mem, &mut events);
    let loaded = port
        .load_rlyt_layout(
            &archive,
            b"pack/blyt/plate.brlyt",
            b"pack",
            Raster {
                blend: 0x18,
                zmode: 0x1f,
                cull: 0,
                efb_alpha: true,
            },
        )
        .unwrap();
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    assert!(port.submit_rlyt_layout(&loaded, efb, efb, 0.25).unwrap());
    port.feed(&copy.0, &host.mem, &mut events);
    let out = port.take_output();
    assert!(out.new_textures.is_empty());
    let [Cmd::Draw(_), Cmd::Draw(a), Cmd::Draw(b), Cmd::Draw(c), Cmd::CopyXfb { addr: XFB, .. }] =
        out.cmds.as_slice()
    else {
        panic!("expected a FIFO background, three native blends and the XFB copy");
    };
    for (draw, (_, bp, _)) in [a, b, c].into_iter().zip(cases) {
        assert_eq!(draw.raster.blend, bp);
        assert_eq!(out.shadings[draw.shading as usize].0[sh::BLEND], bp);
    }
    let (actual, actual_xfb) = snapshot(&mut host, &out);
    assert!(actual.color == expected.color && actual.depth == expected.depth);
    assert_eq!(
        (actual_xfb.width, actual_xfb.height),
        (expected_xfb.width, expected_xfb.height)
    );
    assert!(actual_xfb.rgba == expected_xfb.rgba);
    port.release_rlyt_layout(loaded);
}

#[test]
fn rlyt_picture_corners_match_fifo_color_uv_and_depth() {
    use gx::host_rlyt::PictureLayout;
    use gx::u8_archive::Archive;
    use gx::{sh, Cmd, Raster, Rect};

    let Some(mut fifo) = rig() else { return };
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let clip = Rect {
        x: 54,
        y: 20,
        w: 56,
        h: 47,
    };
    let texels: Vec<_> = (0..64).map(|i| 48 + 17 * (i % 8) + 8 * (i / 8)).collect();
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&texels);
    let mut stream = setup();
    texture(&mut stream, 0, TEX0, 1);
    stream
        .cp(0x60, 1)
        .cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22));
    stream.xf(0x103f, &[1]).xf(0x1040, &[5 << 7]);
    stream.bp(0x00, 0x11).bp(0x28, 0x40);
    stream.bp(0xc0, 0x8_f8af).bp(0xc1, 0x8_f2f0);
    stream.bp(0x41, 0xf4a9).bp(0x40, 0x1f);
    stream.bp(0x20, (20 + 342) | ((54 + 342) << 12));
    stream.bp(0x21, (66 + 342) | ((109 + 342) << 12));
    stream.0.extend([0x80, 0, 4]);
    // GX_QUADS winding: top-left, top-right, bottom-right, bottom-left.
    // The root contributes 153/255. Intermediate opacity is not inherited.
    for ([x, y], color, st) in [
        ([48.0f32, 16.0], [255, 96, 32, 101], [0.03125f32, 0.09375]),
        ([104.0, 16.0], [32, 224, 96, 78], [0.96875, 0.21875]),
        ([104.0, 64.0], [224, 224, 48, 45], [0.84375, 0.71875]),
        ([48.0, 64.0], [64, 32, 255, 68], [0.40625, 0.96875]),
    ] {
        for coord in [x, y, 0.25] {
            stream.0.extend(coord.to_be_bytes());
        }
        stream.0.extend(color);
        for coord in st {
            stream.0.extend(coord.to_be_bytes());
        }
    }
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(draw)] = reference.cmds.as_slice() else {
        panic!("expected one FIFO picture");
    };
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();
    assert_eq!(px(&expected, 53, 32), [0, 0, 0, 255]);
    assert_eq!(expected.depth[32 * 640 + 53], 0xff_ffff);
    for (x, y) in [(54, 32), (75, 28), (75, 51), (100, 59)] {
        assert_ne!(px(&expected, x, y), [0, 0, 0, 255]);
        assert_eq!(expected.depth[y * 640 + x], 0x40_0000);
    }

    let [canvas, textures, material] = modulate_picture_sections(0);
    let pane = |flags, alpha, tx, ty, w, h| {
        let mut body = vec![0; 28];
        body[..3].copy_from_slice(&[flags, 0, alpha]);
        for value in [tx, ty, 0.0f32, 0.0, 0.0, 0.0, 1.0, 1.0, w, h] {
            body.extend(value.to_be_bytes());
        }
        body
    };
    let mut picture = pane(1, 170, 10.0, -6.0, 56.0, 48.0);
    // Resource order: top-left, top-right, bottom-left, bottom-right.
    picture.extend([
        255, 96, 32, 254, 32, 224, 96, 197, 64, 32, 255, 171, 224, 224, 48, 113,
    ]);
    picture.extend([0, 0, 1, 0]);
    for uv in [
        0.03125f32, 0.09375, 0.96875, 0.21875, 0.40625, 0.96875, 0.84375, 0.71875,
    ] {
        picture.extend(uv.to_be_bytes());
    }
    let layout_bytes = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", textures),
        (b"mat1", material),
        (b"pan1", pane(3, 153, 32.0, -8.0, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pan1", pane(1, 192, 6.0, -2.0, 0.0, 0.0)),
        (b"pas1", Vec::new()),
        (b"pic1", picture),
        (b"pae1", Vec::new()),
        (b"pae1", Vec::new()),
    ]);
    let mut tpl = vec![0; 64];
    tpl[..16].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 1, 0, 0, 0, 64]);
    tpl.extend(texels);
    let archive_bytes = picture_archive(&layout_bytes, &tpl);
    let archive = Archive::parse(&archive_bytes).unwrap();
    let mut host = rig().expect("reference renderer was available");
    let (layout, materials) = PictureLayout::load_from_u8(
        &archive,
        b"pack/blyt/plate.brlyt",
        b"pack",
        &mut host.gpu,
        Raster {
            blend: 8,
            zmode: 0x1f,
            cull: 0,
            efb_alpha: true,
        },
    )
    .unwrap();
    let mut native = host.gpu.take_output();
    layout
        .append_to(&mut native, efb, clip, materials.materials(), 0.25)
        .unwrap();
    let [Cmd::Draw(actual_draw)] = native.cmds.as_slice() else {
        panic!("expected one parsed picture");
    };
    assert_eq!(actual_draw.scissor, draw.scissor);
    assert_eq!(actual_draw.raster, draw.raster);
    assert_eq!(native.indices, [0, 1, 2, 0, 2, 3]);
    assert_eq!(
        native.new_textures[0].levels,
        reference.new_textures[0].levels
    );
    for field in [
        sh::GENMODE,
        sh::TREF,
        sh::ENV,
        sh::ENV + 1,
        sh::TEX,
        sh::SAMPLER,
        sh::TEX_SIZE,
        sh::SU_SIZE,
        sh::ALPHA_TEST,
        sh::BLEND,
    ] {
        assert_eq!(
            native.shadings[actual_draw.shading as usize].0[field],
            reference.shadings[draw.shading as usize].0[field],
            "shading word {field}"
        );
    }
    for (actual, expected) in native.vertices.iter().zip(&reference.vertices) {
        assert_eq!(actual.tex[0], expected.tex[0]);
        assert_eq!(actual.color[0], expected.color[0]);
    }
    host.r
        .render(&native, &native.vertices, true, 0, 0, 0)
        .unwrap();
    let observed = host.r.efb_snapshot().unwrap();
    assert!(
        observed.color == expected.color,
        "picture corner colors or UVs differ"
    );
    assert!(observed.depth == expected.depth, "picture depth differs");
    materials.release(&mut host.gpu);
    assert_eq!(host.gpu.take_output().evicted, [1]);
}

fn render_tpl_picture(
    gpu: &mut Gpu,
    tpl: &[u8],
    wrap_s: u8,
    rgba: [u8; 4],
) -> (render::EfbSnapshot, u32) {
    use gx::host_rlyt::{Error, PictureLayout};
    use gx::u8_archive::Archive;
    use gx::{Raster, Rect};

    let [canvas, textures, material] = modulate_picture_sections(wrap_s);
    let mut picture = vec![0; 28];
    picture[..3].copy_from_slice(&[1, 0, 255]);
    for v in [48.0f32, -8.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 80.0, 32.0] {
        picture.extend(v.to_be_bytes());
    }
    picture.extend(rgba.repeat(4));
    picture.extend([0, 0, 1, 0]);
    for v in [0.75f32, 0.125, 2.0, 0.125, 0.75, 0.625, 2.0, 0.625] {
        picture.extend(v.to_be_bytes());
    }
    let layout_bytes = rlyt_sections([
        (b"lyt1", canvas),
        (b"txl1", textures),
        (b"mat1", material),
        (b"pic1", picture),
    ]);
    let archive_bytes = picture_archive(&layout_bytes, tpl);
    let archive = Archive::parse(&archive_bytes).unwrap();
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let path = b"pack/blyt/plate.brlyt";
    assert_eq!(
        PictureLayout::load_from_u8(&archive, b"plate.brlyt", b"pack", gpu, raster).err(),
        Some(Error::MissingArchiveLayout)
    );
    assert_eq!(
        PictureLayout::load_from_u8(&archive, path, b"spare", gpu, raster).err(),
        Some(Error::MalformedTpl(0))
    );
    assert_eq!(
        PictureLayout::load_from_u8(&archive, path, b"", gpu, raster).err(),
        Some(Error::MissingTexture(0))
    );
    assert!(gpu.take_output().new_textures.is_empty());
    let (layout, materials) =
        PictureLayout::load_from_u8(&archive, path, b"pack", gpu, raster).unwrap();
    let efb = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let mut native = gpu.take_output();
    let [texture] = native.new_textures.as_slice() else {
        panic!("expected one native TPL upload");
    };
    let native_id = texture.id;
    layout
        .append_to(&mut native, efb, efb, materials.materials(), 0.25)
        .unwrap();
    assert_eq!(native.draw_ops, 1);
    let mut host = rig().expect("reference renderer was available");
    host.r
        .render(&native, &native.vertices, true, 0, 0, 0)
        .unwrap();
    let snapshot = host.r.efb_snapshot().unwrap();
    materials.release(gpu);
    let evicted = gpu.take_output().evicted;
    assert_eq!(evicted, [native_id]);
    host.r.evict(&evicted);
    (snapshot, native_id)
}

#[test]
fn rlyt_and_indexed_tpl_match_fifo_tlut_pixels() {
    let Some(mut fifo) = rig() else { return };
    let tiles = [0x00, 0x00, 0x11, 0x11].repeat(8);
    let colors = [0xfc, 0, 0x80, 0x1f]; // opaque red and blue in RGB5A3
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 32)
        .unwrap()
        .copy_from_slice(&tiles);
    let palette = fifo.mem.ram_mut(0x8000_0000 + TEX1, 32).unwrap();
    palette[..4].copy_from_slice(&colors);
    let mut stream = setup();
    // Load one 32-byte TLUT block into slot 0x100, then bind it as RGB5A3.
    stream.bp(0x64, TEX1 >> 5).bp(0x65, 0x100 | (1 << 10));
    stream.bp(0x98, 0x100 | (2 << 10));
    texture(&mut stream, 0, TEX0, 8);
    texgen(&mut stream);
    stream.bp(0x80, 1).bp(0x00, 0x11).bp(0x28, 0x40);
    stream.bp(0xC0, 0x8_f8af).bp(0xC1, 0x8_f2f0);
    stream.bp(0x41, 0xf4a9).bp(0x40, 0x1f);
    stream.quad(48.0, 8.0, 128.0, 40.0, 0.25, [255; 4]);
    let expected = fifo.run(&stream);

    let red = [255, 0, 0, 255];
    let blue = [0, 0, 255, 255];
    for (x, color, depth) in [
        (47, [0, 0, 0, 255], 0xff_ffff),
        (63, blue, 0x40_0000),
        (64, red, 0x40_0000),
        (95, red, 0x40_0000),
        (96, blue, 0x40_0000),
    ] {
        assert_eq!(px(&expected, x, 20), color);
        assert_eq!(expected.depth[20 * 640 + x], depth);
    }

    let mut tpl = vec![0; 132];
    tpl[..20].copy_from_slice(b"\0\x20\xaf\x30\0\0\0\x01\0\0\0\x0c\0\0\0\x14\0\0\0\x38");
    tpl[20..32].copy_from_slice(&[0, 8, 0, 8, 0, 0, 0, 8, 0, 0, 0, 96]);
    tpl[56..68].copy_from_slice(&[0, 2, 0, 0, 0, 0, 0, 2, 0, 0, 0, 128]);
    tpl[96..128].copy_from_slice(&tiles);
    tpl[128..132].copy_from_slice(&colors);
    let (native, _) = render_tpl_picture(&mut fifo.gpu, &tpl, 1, [255; 4]);
    assert!(
        native.color == expected.color,
        "indexed TPL and GX TLUT colors differ"
    );
    assert!(
        native.depth == expected.depth,
        "indexed TPL and GX TLUT depths differ"
    );

    tpl[128..132].copy_from_slice(&[0x80, 0x1f, 0xfc, 0]);
    let (swapped, _) = render_tpl_picture(&mut fifo.gpu, &tpl, 1, [255; 4]);
    assert_eq!(px(&swapped, 63, 20), red);
    assert_eq!(px(&swapped, 64, 20), blue);
    assert!(swapped.depth == expected.depth);
}

#[test]
fn affine_pane_opacity_matches_blended_fifo_pixels() {
    use gx::host_layout::{AffinePane, PaneQuad, Quad, Viewport};
    use gx::{Cmd, Output, Rect};

    let Some(mut fifo) = rig() else { return };
    let row = [224, 224, 224, 224, 144, 144, 144, 144];
    fifo.mem
        .ram_mut(0x8000_0000 + TEX0, 64)
        .unwrap()
        .copy_from_slice(&row.repeat(8));
    let mut stream = setup();
    stream.bp(0x40, 1 | (7 << 1) | 0x10);
    stream.quad(8.0, 8.0, 128.0, 80.0, 0.75, [32, 64, 96, 255]);
    texture(&mut stream, 0, TEX0, 1);
    texgen(&mut stream);
    stream.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    stream.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19));
    // Blend color with source alpha and its inverse. Keep destination alpha.
    stream.bp(0x41, 0x08 | 1 | (4 << 8) | (5 << 5));
    stream.quad(16.0, 24.0, 56.0, 56.0, 0.25, [255, 255, 255, 64]);
    let f = f32::to_bits;
    stream.xf(120, &[f(1.0 / 64.0), 0, 0, f(-1.0), 0, f(1.0 / 64.0), 0, 0]);
    stream.quad(80.0, 24.0, 120.0, 56.0, 0.25, [255, 255, 255, 128]);
    fifo.gpu.feed(&stream.0, &fifo.mem, &mut Vec::new());
    let reference = fifo.gpu.take_output();
    let [Cmd::Draw(background), Cmd::Draw(foreground)] = reference.cmds.as_slice() else {
        panic!("expected a background and a merged foreground draw");
    };
    assert_eq!(
        (background.count, foreground.count, reference.draw_ops),
        (6, 12, 3)
    );
    fifo.r
        .render(&reference, &reference.vertices, true, 0, 0, 0)
        .unwrap();
    let expected = fifo.r.efb_snapshot().unwrap();
    for (x, y, rgba, depth) in [
        (7, 40, [0, 0, 0, 255], 0xff_ffff),
        (12, 40, [32, 64, 96, 255], 0xc0_0000),
        (20, 40, [80, 104, 128, 255], 0x40_0000),
        (44, 40, [60, 84, 108, 255], 0x40_0000),
        (84, 40, [128, 144, 160, 255], 0x40_0000),
        (108, 40, [88, 104, 120, 255], 0x40_0000),
    ] {
        assert_eq!(px(&expected, x, y), rgba, "color at ({x}, {y})");
        assert_eq!(expected.depth[y * 640 + x], depth, "depth at ({x}, {y})");
    }

    let viewport = Viewport {
        logical_size: [gx::EFB_WIDTH, gx::EFB_HEIGHT],
        pixels: Rect {
            x: 0,
            y: 0,
            w: render::EFB_W,
            h: render::EFB_H,
        },
    };
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let root = AffinePane {
        parent: None,
        local_to_parent: [[1.0, 0.0, 16.0], [0.0, 1.0, 24.0]],
        scissor: None,
        visible: true,
        opacity: 0.5,
        children_inherit_opacity: true,
        content: None,
    };
    let left_group = AffinePane {
        parent: Some(0),
        local_to_parent: identity,
        opacity: 1.0,
        ..root
    };
    let left_child = AffinePane {
        parent: Some(1),
        opacity: 128.0 / 255.0,
        content: Some(PaneQuad {
            quad: Quad {
                bounds: [[0.0; 2], [40.0, 32.0]],
                uv: [[0.25, 0.375], [0.875, 0.875]],
                color: [1.0; 4],
                depth: 0.25,
            },
            shading: &reference.shadings[foreground.shading as usize],
            raster: foreground.raster,
        }),
        ..left_group
    };
    let right_child = AffinePane {
        parent: Some(3),
        ..left_child
    };
    let render_panes = |children_inherit_opacity| {
        let right_group = AffinePane {
            local_to_parent: [[1.0, 0.0, 64.0], [0.0, 1.0, 0.0]],
            children_inherit_opacity,
            ..left_group
        };
        let mut native = Output {
            new_textures: reference.new_textures.clone(),
            ..Output::default()
        };
        let bg = [32u8, 64, 96, 255].map(|v| f32::from(v) / 255.0);
        native
            .append_layout_quad(
                viewport,
                Quad {
                    bounds: [[8.0, 8.0], [128.0, 80.0]],
                    uv: [[0.0; 2], [1.0; 2]],
                    color: bg,
                    depth: 0.75,
                },
                reference.shadings[background.shading as usize],
                background.raster,
                background.scissor,
            )
            .unwrap();
        native
            .append_affine_layout_panes(
                viewport,
                &[root, left_group, left_child, right_group, right_child],
                foreground.scissor,
            )
            .unwrap();
        assert_eq!(native.draw_ops, 3);
        let mut host = rig().expect("reference renderer was available");
        host.r
            .render(&native, &native.vertices, true, 0, 0, 0)
            .unwrap();
        host.r.efb_snapshot().unwrap()
    };
    let actual = render_panes(false);
    assert!(
        actual.color == expected.color,
        "pane opacity and FIFO colors differ"
    );
    assert!(
        actual.depth == expected.depth,
        "pane opacity and FIFO depths differ"
    );

    let wrong = render_panes(true);
    assert_eq!(px(&wrong, 20, 40), [80, 104, 128, 255]);
    assert_eq!(px(&wrong, 84, 40), [80, 104, 128, 255]);
    assert!(
        wrong.depth == expected.depth,
        "opacity changed depth coverage"
    );
}

#[test]
fn gx_features_on_the_gpu() {
    let Some(mut g) = rig() else { return };

    // Baseline: a red quad.
    let mut s = setup();
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 0, 0, 255]);
    let snap = g.run(&s);
    assert_eq!(px(&snap, 10, 10), [255, 0, 0, 255], "baseline");
    assert_eq!(px(&snap, 100, 100), [0, 0, 0, 255], "outside the quad");

    // Fog: linear, orthographic, A = 1, C = 0, so the fog factor is the
    // depth (0.5): red half way to green.
    let mut s = setup();
    s.bp(0xEE, 127 << 11)
        .bp(0xF1, (1 << 20) | (2 << 21))
        .bp(0xF2, 0x00FF00);
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 0, 0, 255]);
    let snap = g.run(&s);
    assert!(
        near(px(&snap, 10, 10), [127, 128, 0, 255]),
        "fog: {:?}",
        px(&snap, 10, 10)
    );

    // Logic op XOR: white, then red XORed over it.
    let mut s = setup();
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 255, 255, 255]);
    s.bp(0x41, 0x18 | 2 | (6 << 12));
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 0, 0, 255]);
    let snap = g.run(&s);
    assert_eq!(px(&snap, 10, 10), [0, 255, 255, 0], "logic op");

    // Destination alpha: the EFB gets 0x40 while blending (source alpha,
    // inverse source alpha) still uses the TEV's 255.
    let mut s = setup();
    s.bp(0x42, 0x100 | 0x40)
        .bp(0x41, 0x18 | 1 | (4 << 8) | (5 << 5));
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 0, 0, 255]);
    let snap = g.run(&s);
    assert_eq!(px(&snap, 10, 10), [255, 0, 0, 0x40], "destination alpha");

    // Masked clear: white, then a copy's clear that updates alpha only.
    let mut s = setup();
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 255, 255, 255]);
    s.bp(0x49, 0)
        .bp(0x4A, 63 | (63 << 10))
        .bp(0x4F, 0x0000)
        .bp(0x50, 0x00FF);
    s.bp(0x41, 0x10);
    s.bp(0x52, (1 << 11) | (1 << 14));
    let snap = g.run(&s);
    assert_eq!(px(&snap, 10, 10), [255, 255, 255, 0], "alpha-only clear");

    // CPU poke of one pixel.
    g.gpu.poke(5, 6, 0xFF00_FF00, false);
    let snap = g.run(&Stream(Vec::new()));
    assert_eq!(px(&snap, 5, 6), [0, 255, 0, 255], "poke");

    // Z-freeze: the plane of a quad at z = 0.25, then a quad at z = 0.9
    // drawn frozen writes 0.25.
    let mut s = setup();
    s.bp(0x40, 1 | (7 << 1) | 0x10);
    s.quad(0.0, 0.0, 64.0, 64.0, 0.25, [255, 0, 0, 255]);
    s.bp(0x00, (1 << 4) | (1 << 19));
    s.quad(0.0, 0.0, 64.0, 64.0, 0.9, [0, 0, 255, 255]);
    let snap = g.run(&s);
    let z = snap.depth[10 * 640 + 10];
    assert!(z.abs_diff(1 << 22) < 64, "z-freeze depth {z:#x}");
    assert_eq!(px(&snap, 10, 10), [0, 0, 255, 255]);

    // Z texture, replace with u8: an I8 texture of 0x80 sets depth 0x80.
    for i in 0..64 {
        g.mem.write_u8(0x8000_0000 + TEX0 + i, 0x80).unwrap();
    }
    let mut s = setup();
    texture(&mut s, 0, TEX0, 1);
    texgen(&mut s);
    s.bp(0x00, (1 << 4) | 1).bp(0x28, 1 << 6);
    s.bp(0xF4, 0).bp(0xF5, 2 << 2);
    s.bp(0x40, 1 | (7 << 1) | 0x10);
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 0, 0, 255]);
    let snap = g.run(&s);
    assert_eq!(snap.depth[10 * 640 + 10], 0x80, "Z texture");

    // Indirect texturing: map 0 is dark on the left half, bright on the
    // right; map 1 offsets every lookup by four texels to the right.
    for y in 0..8u32 {
        for x in 0..8u32 {
            // I8 tiles are 8x4: (x, y) sits in block y / 4.
            let at = (y / 4) * 32 + (y % 4) * 8 + x;
            g.mem
                .write_u8(0x8000_0000 + TEX0 + at, if x < 4 { 0 } else { 255 })
                .unwrap();
        }
    }
    for i in 0..64 {
        // IA8, 4x4 tiles of (A, I): alpha 64 everywhere.
        g.mem.write_u16(0x8000_0000 + TEX1 + 2 * i, 0x4000).unwrap();
    }
    let indirect = |on: bool| {
        let mut s = setup();
        texture(&mut s, 0, TEX0, 1);
        texture(&mut s, 1, TEX1, 3);
        texgen(&mut s);
        s.bp(0x00, (1 << 4) | 1 | if on { 1 << 16 } else { 0 });
        s.bp(0x28, 1 << 6);
        s.bp(0xC0, (15 << 12) | (15 << 8) | (15 << 4) | 8 | (1 << 19)); // colour = texture
        if on {
            s.bp(0x27, 1).bp(0x25, 0);
            s.bp(0x06, 64 | (1 << 22)).bp(0x07, 0).bp(0x08, 1 << 22);
            s.bp(0x10, 1 << 9);
        }
        s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 0, 0, 255]);
        s
    };
    let snap = g.run(&indirect(false));
    assert_eq!(
        px(&snap, 12, 12),
        [0, 0, 0, 255],
        "texel 1 without indirect"
    );
    let snap = g.run(&indirect(true));
    assert_eq!(
        px(&snap, 12, 12),
        [255, 255, 255, 255],
        "texel 1 + 4 with indirect"
    );

    // EFB copy to RGB565 in RAM: the writeback carries red, quantised.
    let mut s = setup();
    s.quad(0.0, 0.0, 64.0, 64.0, 0.5, [255, 0, 0, 255]);
    s.bp(0x49, 0).bp(0x4A, 7 | (7 << 10)).bp(0x4B, 0x3000 >> 5);
    s.bp(0x52, 4 << 4); // format 4 (RGB565): t = 0b1000
    g.run(&s);
    g.r.finish().unwrap();
    let wb = g.r.take_writebacks();
    assert_eq!(wb.len(), 1);
    assert_eq!(
        (wb[0].addr, wb[0].tex_format, wb[0].width),
        (0x3000, gx::texture::RGB565, 8)
    );
    let bytes = gx::texture::encode(wb[0].tex_format, 8, 8, &wb[0].rgba);
    assert_eq!(&bytes[..2], &[0xF8, 0x00], "RGB565 red");
}
