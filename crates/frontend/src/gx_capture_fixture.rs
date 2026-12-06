//! Synthetic staged GX replacements from MMIO through the saved-log gate.

use std::cell::RefCell;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use guest_mem::Mem;
use gx::brres::{self, ModelDrawMaterial, ModelDrawPose};
use gx::{sh, Cmd, Raster, Rect, Shading, NO_TEXTURE, SHADING_WORDS};
use hw::{Hw, HwPort, StagedFifoDraws};

use super::{EfbHash, FrameHashes, RendererChoice};

#[path = "../../hw/tests/support/host_model.rs"]
mod host_model;
#[path = "../../hw/tests/support/host_picture.rs"]
mod host_picture;

const RING: u32 = 0x1000;
const TEX: u32 = 0x8000;
const COPY: Rect = Rect {
    x: 32,
    y: 32,
    w: 128,
    h: 96,
};
const VIEW: Rect = Rect {
    x: 0,
    y: 0,
    w: render::EFB_W,
    h: render::EFB_H,
};
const XFB: [u32; 2] = [0x10000, 0x20000];
const RASTER: Raster = Raster {
    blend: 0x18,
    zmode: 0x1f,
    cull: 0,
    efb_alpha: true,
};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("gx-capture-{}-{stamp}", std::process::id()));
        let disc = root.join("disc");
        let sys = disc.join("sys");
        fs::create_dir_all(&sys).unwrap();
        let mut boot = [0; 0x440];
        host_model::words(&mut boot, 0x420, &[0xc00, 0xd00]);
        fs::write(sys.join("boot.bin"), boot).unwrap();
        let mut fst = [0; 12];
        host_model::words(&mut fst, 0, &[0x0100_0000, 0, 1]);
        fs::write(sys.join("fst.bin"), fst).unwrap();
        for name in ["bi2.bin", "apploader.img", "main.dol"] {
            fs::write(sys.join(name), []).unwrap();
        }
        fs::write(disc.join("tmd.bin"), []).unwrap();
        Self(root)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Default)]
struct Fifo(Vec<u8>);

impl Fifo {
    fn word(&mut self, word: u32) {
        self.0.extend(word.to_be_bytes());
    }

    fn cp(&mut self, reg: u8, word: u32) {
        self.0.extend([8, reg]);
        self.word(word);
    }

    fn xf(&mut self, reg: u16, words: &[u32]) {
        self.0.push(0x10);
        self.word(((words.len() as u32 - 1) << 16) | u32::from(reg));
        for word in words {
            self.word(*word);
        }
    }

    fn bp(&mut self, reg: u8, word: u32) {
        self.0.push(0x61);
        self.word(u32::from(reg) << 24 | word);
    }

    fn push(mut self, mem: &mut Mem) -> usize {
        self.0.resize(self.0.len().next_multiple_of(32), 0);
        for &byte in &self.0 {
            mem.write_u8(0xcc00_8000, byte).unwrap();
        }
        self.0.len()
    }
}

fn setup(mem: &mut Mem, picture: bool) -> usize {
    let height = if picture { 8 } else { 4 };
    let format = if picture {
        gx::texture::RGB565
    } else {
        gx::texture::I8
    };
    let mut fifo = Fifo::default();
    fifo.cp(0x50, 0x2200);
    fifo.cp(0x60, 1);
    fifo.cp(0x70, 9 | (11 << 13) | (9 << 21));
    let identity = [
        1.0_f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
    ]
    .map(f32::to_bits);
    fifo.xf(0, &identity);
    fifo.xf(120, &identity);
    fifo.xf(0x1009, &[1]);
    fifo.xf(0x100e, &[1]);
    fifo.xf(0x1010, &[1]);
    fifo.xf(0x1018, &[30 << 6]);
    fifo.xf(
        0x101a,
        &[320.0_f32, 264.0, 16_777_216.0, 662.0, 606.0, 0.0].map(f32::to_bits),
    );
    fifo.xf(
        0x1020,
        &[
            1.0_f32 / 320.0,
            -1.0,
            1.0 / 264.0,
            -1.0,
            1.0,
            0.0,
            f32::from_bits(1),
        ]
        .map(f32::to_bits),
    );
    fifo.xf(0x103f, &[1]);
    fifo.xf(0x1040, &[5 << 7]);
    for (reg, word) in [
        (0x59, 171 | (171 << 10)),
        (0x20, 342 | (342 << 12)),
        (0x21, 869 | (981 << 12)),
        (0, 0x11),
        (0x28, 0x40),
        (0x30, 7),
        (0x31, height - 1),
        (0x40, RASTER.zmode),
        (0x41, RASTER.blend),
        (0x43, 1),
        (0x80, 0),
        (0x84, 0),
        (0x88, 7 | ((height - 1) << 10) | (format << 20)),
        (0x94, (TEX + if picture { 0x100 } else { 0 }) >> 5),
        (0xc0, 0x8_fff8),
        (0xc1, 0x8_ffe0),
        (0xf3, (7 << 16) | (7 << 19)),
        (0xf6, 4),
        (0xf7, 14),
    ] {
        fifo.bp(reg, word);
    }
    fifo.push(mem)
}

fn model_triangles() -> Vec<u8> {
    let mut fifo = Fifo(vec![0x90, 0, 3]);
    // Literal view-space positions for the independently encoded reference.
    for [x, y, z, u, v] in [
        [110.0_f32, 46.0, 0.25, 0.0, 0.0],
        [146.0, 46.0, 0.5, 1.0, 0.0],
        [128.0, 82.0, 0.75, 0.0, 1.0],
    ] {
        for coord in [x, y, z] {
            fifo.word(coord.to_bits());
        }
        fifo.0.extend([255; 4]);
        fifo.word(u.to_bits());
        fifo.word(v.to_bits());
    }
    fifo.0
}

fn model_shading() -> Shading {
    let mut words = [0; SHADING_WORDS];
    words[sh::TEX..sh::TEX + 8].fill(NO_TEXTURE);
    words[sh::GENMODE] = 0x11;
    words[sh::TREF] = 0x40;
    words[sh::ENV] = 0x8_fff8;
    words[sh::ENV + 1] = 0x8_ffe0;
    words[sh::KSEL] = 4;
    words[sh::KSEL + 1] = 14;
    words[sh::ALPHA_TEST] = (7 << 16) | (7 << 19);
    words[sh::PE_CONTROL] = 1;
    words[sh::BLEND] = RASTER.blend;
    Shading(words)
}

#[derive(Clone, Copy)]
enum Route {
    Fifo,
    Native,
    NativeWithPriorDisplay,
}

fn capture(root: &Path, label: &str, choice: RendererChoice, route: Route) -> [FrameHashes; 2] {
    let output = root.join(label);
    fs::create_dir(&output).unwrap();
    let mut log = File::create(output.join("synthetic.log")).unwrap();
    let ios = hle_ios::Ios::new(&root.join("disc"), output.join("nand"), 0).unwrap();
    let hw = Rc::new(RefCell::new(Hw::new(ios)));
    let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
    mem.write_u16(0xcc00_0002, 0x10).unwrap();
    mem.write_u32(0xcc00_300c, RING).unwrap();
    mem.write_u32(0xcc00_3010, RING + 0x1000).unwrap();
    mem.write_u32(0xcc00_3014, RING).unwrap();
    mem.ram_mut(TEX, 32).unwrap().fill(0x89);
    mem.ram_mut(TEX + 0x100, 128)
        .unwrap()
        .copy_from_slice(&[0x07, 0xe0].repeat(64));
    hw.borrow_mut().gpu.start_thread(mem.view(), || {});

    let model_bytes = host_model::model_archive();
    let archive = brres::Archive::parse(&model_bytes).unwrap();
    let plan = archive.opaque_draw_plan(b"board").unwrap().unwrap();
    let model_pose = ModelDrawPose {
        visible_bones: &[true],
        model_to_view: &[[
            [36.0, 0.0, 0.0, 128.0],
            [0.0, 36.0, 0.0, 64.0],
            [0.0, 0.0, 1.0, 0.0],
        ]],
        view_to_clip: [
            [1.0 / 320.0, 0.0, 0.0, -1.0],
            [0.0, 1.0 / 264.0, 0.0, -1.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let picture_bytes = host_picture::solid_picture_archive();
    let picture_archive = gx::u8_archive::Archive::parse(&picture_bytes).unwrap();
    let native = !matches!(route, Route::Fifo);
    let mut renderer = EfbHash::new(choice, std::num::NonZeroU64::MIN).unwrap();
    writeln!(
        log,
        "efb renderer: {} ({}) at 1x",
        renderer.renderer.api().name(),
        renderer.renderer.device_name()
    )
    .unwrap();
    let mut offset = 0;
    let mut totals = [0; 2];
    let frames = std::array::from_fn(|field| {
        let picture = field == 1;
        writeln!(log, "hash at field {field}: {:016x}", mem.hash()).unwrap();
        offset += setup(&mut mem, picture);
        hw.borrow_mut().advance(0, &mut mem);
        let mut draw = if picture {
            host_picture::solid_picture_triangles(true)
        } else {
            model_triangles()
        };
        draw.resize(draw.len().next_multiple_of(32), 0);
        let span = StagedFifoDraws {
            start: offset as u64,
            bytes: &draw,
        };
        let addr = RING + offset as u32;
        offset += Fifo(draw.clone()).push(&mut mem);
        if native {
            let mut stale = draw.clone();
            stale[4] ^= 1;
            let wrong = StagedFifoDraws {
                bytes: &stale,
                ..span
            };
            let mut hw = hw.borrow_mut();
            if picture {
                let layout = hw
                    .gpu
                    .load_rlyt_layout(&picture_archive, b"pack/blyt/plate.brlyt", b"pack", RASTER)
                    .unwrap();
                assert!(!hw
                    .replace_staged_rlyt_layout(&mut mem, wrong, &layout, VIEW, VIEW, 0.375)
                    .unwrap());
                assert!(hw
                    .replace_staged_rlyt_layout(&mut mem, span, &layout, VIEW, VIEW, 0.375)
                    .unwrap());
                hw.gpu.release_rlyt_layout(layout);
            } else {
                let sampler = hw
                    .gpu
                    .upload_mdl0_sampler(&archive, b"board", b"paint")
                    .unwrap()
                    .unwrap();
                let materials = [Some(ModelDrawMaterial {
                    sampler: &sampler,
                    shading: model_shading(),
                    raster: RASTER,
                })];
                assert!(!hw
                    .replace_staged_model_draws(
                        &mut mem,
                        wrong,
                        &plan,
                        &model_pose,
                        &materials,
                        VIEW
                    )
                    .unwrap());
                assert!(hw
                    .replace_staged_model_draws(
                        &mut mem,
                        span,
                        &plan,
                        &model_pose,
                        &materials,
                        VIEW
                    )
                    .unwrap());
                hw.gpu.release_mdl0_sampler(sampler);
            }
        }
        let mut copy = Fifo::default();
        copy.bp(0x49, COPY.x | (COPY.y << 10));
        copy.bp(0x4a, (COPY.w - 1) | ((COPY.h - 1) << 10));
        copy.bp(0x4b, XFB[field] >> 5);
        copy.bp(0x52, 1 << 14);
        offset += copy.push(&mut mem);
        let mut hw = hw.borrow_mut();
        hw.advance(0, &mut mem);
        assert_eq!(mem.ram(addr, draw.len()).unwrap(), draw);
        let out = hw.gpu.take_output();
        assert!(
            matches!(out.cmds.as_slice(), [Cmd::Draw(_), Cmd::CopyXfb { addr, .. }] if *addr == XFB[field])
        );
        let previous = totals;
        totals = [
            hw.native_gx_model_replacements,
            hw.native_gx_layout_replacements,
        ];
        assert_eq!(totals, [u64::from(native), u64::from(native && picture)]);
        let presented = if picture && matches!(route, Route::NativeWithPriorDisplay) {
            XFB[0]
        } else {
            XFB[field]
        };
        let hashes = renderer
            .draw_field(field as u64, presented, &out)
            .unwrap()
            .unwrap();
        hw.gpu.recycle(out);
        let (x, y, rgba) = if picture {
            (80, 80, [0, 255, 0, 255])
        } else {
            (128, 64, [137, 137, 137, 255])
        };
        let efb = renderer.renderer.efb_snapshot().unwrap();
        let i = y * gx::EFB_WIDTH as usize + x;
        assert_eq!(efb.color[i * 4..i * 4 + 4], rgba);
        if picture {
            assert!(efb.depth[i].abs_diff(0x60_0000) <= 1);
        } else {
            assert!((0x90_0000..0x98_0000).contains(&efb.depth[i]));
        }
        let xfb = renderer
            .renderer
            .xfb_snapshot(render::XfbSelection::Exact(XFB[field]))
            .unwrap()
            .unwrap();
        assert_eq!((xfb.width, xfb.height), (COPY.w, COPY.h));
        let i = (y - COPY.y as usize) * xfb.width as usize + x - COPY.x as usize;
        assert_eq!(xfb.rgba[i * 4..i * 4 + 4], rgba);
        hashes.report_sample(
            field as u64,
            [totals[0] - previous[0], totals[1] - previous[1]],
            |line| writeln!(log, "{line}").unwrap(),
        );
        hashes
    });
    renderer.finish().unwrap();
    writeln!(log, "native GX model: replacements={}", totals[0]).unwrap();
    writeln!(log, "native GX layout: replacements={}", totals[1]).unwrap();
    writeln!(log, "replay inputs v1: {}", "1".repeat(64)).unwrap();
    writeln!(
        log,
        "replay setup v1: {}",
        if native { "2" } else { "3" }.repeat(64)
    )
    .unwrap();
    // The comparison requires a finalized WAV receipt. This sample is only
    // fixture metadata. GX does not depend on it, and the test runs no DSP.
    writeln!(log, "replay pcm v1: frames=1 sha256=7b11c1133330cd161071bf23a0c9b6ce5320a8f3a0f83620035a72be46df4104").unwrap();
    fs::write(output.join("synthetic.wav"), b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\0\x7d\0\0\0\xf4\x01\0\x04\0\x10\0data\x04\0\0\0\x01\0\x02\0").unwrap();
    frames
}

fn compare(root: &Path, candidate: &str) -> (bool, String) {
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/compare-engine-sweep.ps1");
    let executable = if cfg!(windows) {
        "powershell.exe"
    } else {
        "pwsh"
    };
    let output = Command::new(executable)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(script)
        .arg("-Baseline")
        .arg(root.join("fifo"))
        .arg("-Candidate")
        .arg(root.join(candidate))
        .args([
            "-RequireSameInputs",
            "-CompareEfb",
            "-CompareXfb",
            "-RequireNativeGxModelCoverage",
            "-RequireNativeGxLayoutCoverage",
        ])
        .output()
        .expect("run saved-log PowerShell comparator");
    (
        output.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

#[test]
#[ignore = "requires a real headless GPU and the saved-log PowerShell comparator"]
fn authored_native_gx_replacements_pass_rendered_sweep_gate() {
    let fixture = Fixture::new();
    let choice = std::env::var("NSMBW_TEST_RENDERER")
        .ok()
        .and_then(|name| RendererChoice::parse(&name))
        .unwrap_or(RendererChoice::Vulkan);
    let reference = capture(&fixture.0, "fifo", choice, Route::Fifo);
    let native = capture(&fixture.0, "native", choice, Route::Native);
    assert_eq!(reference, native);
    let (passed, message) = compare(&fixture.0, "native");
    assert!(passed, "{message}");
    for signal in [
        "RAM hashes 2/2",
        "EFB hashes 2/2",
        "XFB hashes 2/2",
        "native GX model replacement exercised in compared rendered fields",
        "native GX layout replacement exercised in compared rendered fields",
    ] {
        assert!(message.contains(signal), "{message}");
    }
    print!("{message}");

    let stale = capture(
        &fixture.0,
        "stale-display",
        choice,
        Route::NativeWithPriorDisplay,
    );
    assert_eq!(reference[0], stale[0]);
    assert_eq!(reference[1].efb, stale[1].efb);
    assert_ne!(reference[1].xfb, stale[1].xfb);
    let (passed, message) = compare(&fixture.0, "stale-display");
    assert!(
        !passed
            && message.contains("PASS: EFB hashes 2/2")
            && message.contains("FAIL: XFB hashes 1/2"),
        "{message}"
    );
    println!("Previous-display control rejected by the XFB comparison.");
}
