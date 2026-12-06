use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use guest_mem::snap::{Snap, Snapshot};
use guest_mem::Mem;
use gx::brres::{Archive, OpaqueInjectError, OpaqueMaterial, OpaquePose, OpaqueSubmitError};
use gx::thread::HostPortError;
use gx::{sh, Cmd, Raster, Rect, Shading, SHADING_WORDS};
use hle_ios::Ios;
use hw::{Hw, HwPort};

#[path = "support/host_model.rs"]
mod host_model;
#[path = "support/host_picture.rs"]
mod host_picture;
use host_model::{model_archive, words};

struct Fixture(PathBuf);

impl Fixture {
    fn ios(&self) -> Ios {
        let disc = self.0.join("disc");
        let sys = disc.join("sys");
        fs::create_dir_all(&sys).unwrap();
        let mut boot = [0; 0x440];
        words(&mut boot, 0x420, &[0xc00, 0xd00]);
        fs::write(sys.join("boot.bin"), boot).unwrap();
        let mut fst = [0; 12];
        words(&mut fst, 0, &[0x0100_0000, 0, 1]);
        fs::write(sys.join("fst.bin"), fst).unwrap();
        for name in ["bi2.bin", "apploader.img", "main.dol"] {
            fs::write(sys.join(name), []).unwrap();
        }
        fs::write(disc.join("tmd.bin"), []).unwrap();
        Ios::new(&disc, self.0.join("nand"), 0).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bp(fifo: &mut Vec<u8>, address: u8, value: u32) {
    fifo.push(0x61);
    fifo.extend((u32::from(address) << 24 | value).to_be_bytes());
}

fn triangle(fifo: &mut Vec<u8>) {
    fifo.extend([0x90, 0, 3]);
    for point in [[0.0_f32, 0.0, 1.0], [1.0, 0.0, 0.5], [0.0, 1.0, 0.25]] {
        for coord in point {
            fifo.extend(coord.to_be_bytes());
        }
    }
}

fn copy(fifo: &mut Vec<u8>, destination: u32) {
    bp(fifo, 0x49, 0);
    bp(fifo, 0x4a, 7 | (7 << 10));
    bp(fifo, 0x4b, destination >> 5);
    bp(fifo, 0x52, 1 << 14);
}

fn write_fifo(mem: &mut Mem, bytes: &[u8]) {
    for &byte in bytes {
        mem.write_u8(0xcc00_8000, byte).unwrap();
    }
}

#[test]
fn released_picture_textures_survive_staged_and_outstanding_fields() {
    use gx::host_rlyt::Error;
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("hw-picture-life-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let fixture = Fixture(root);
    let bytes = host_picture::solid_picture_archive();
    let archive = U8::parse(&bytes).unwrap();
    let viewport = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let mut copy_fifo = Vec::new();
    copy(&mut copy_fifo, 0x4000);
    copy_fifo.resize(32, 0);

    for threaded in [false, true] {
        for two_fields in [true, false] {
            let hw = Rc::new(RefCell::new(Hw::new(fixture.ios())));
            let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
            mem.write_u16(0xcc00_0002, 0x10).unwrap();
            mem.write_u32(0xcc00_300c, 0x1000).unwrap();
            mem.write_u32(0xcc00_3010, 0x2000).unwrap();
            mem.write_u32(0xcc00_3014, 0x1000).unwrap();
            if threaded {
                hw.borrow_mut().gpu.start_thread(mem.view(), || {});
            }
            let layout = hw
                .borrow_mut()
                .gpu
                .load_rlyt_layout(&archive, b"pack/blyt/plate.brlyt", b"pack", raster)
                .unwrap();
            let mut older = None;
            for field in 0..=usize::from(two_fields) {
                assert!(hw
                    .borrow_mut()
                    .submit_rlyt_layout(&mut mem, &layout, viewport, viewport, 0.375)
                    .unwrap());
                write_fifo(&mut mem, &copy_fifo);
                hw.borrow_mut().advance(0, &mut mem);
                if two_fields && field == 0 {
                    older = Some(hw.borrow_mut().gpu.take_output());
                }
            }
            let mut hw = hw.borrow_mut();
            if two_fields {
                hw.gpu.request_output();
            }
            hw.gpu.release_rlyt_layout(layout);
            let current = if two_fields {
                hw.gpu.finish_output()
            } else {
                hw.gpu.take_output()
            };
            assert!(matches!(
                current.cmds.as_slice(),
                [Cmd::Draw(_), Cmd::CopyXfb { addr: 0x4000, .. }]
            ));
            assert_eq!(
                current.new_textures.len(),
                usize::from(!two_fields),
                "release discarded an upload referenced by a staged draw"
            );
            assert!(
                current.evicted.is_empty(),
                "release evicted an outstanding frame's texture"
            );
            assert!(hw.gpu.take_output().evicted.is_empty());
            hw.gpu.recycle(current);
            if let Some(older) = older {
                assert_eq!(older.new_textures[0].id, 1);
                assert!(hw.gpu.take_output().evicted.is_empty());
                drop(older); // An output can be consumed without recycling its buffers.
            }
            assert_eq!(hw.gpu.take_output().evicted, [1]);
            assert!(hw.gpu.take_output().evicted.is_empty());

            if two_fields {
                let layout = hw
                    .gpu
                    .load_rlyt_layout(&archive, b"pack/blyt/plate.brlyt", b"pack", raster)
                    .unwrap();
                let mut foreign = GpuPort::default();
                assert_eq!(
                    foreign.submit_rlyt_layout(&layout, viewport, viewport, 0.375),
                    Err(HostPortError::Layout(Error::WrongGpu))
                );
                assert!(foreign.take_output().cmds.is_empty());
                let upload = hw.gpu.take_output();
                assert!(upload.cmds.is_empty());
                assert_eq!(upload.new_textures[0].id, 2);
                drop(layout);
                assert!(hw.gpu.take_output().evicted.is_empty());
                hw.gpu.recycle(upload);
                assert_eq!(hw.gpu.take_output().evicted, [2]);

                let unused = hw
                    .gpu
                    .load_rlyt_layout(&archive, b"pack/blyt/plate.brlyt", b"pack", raster)
                    .unwrap();
                drop(unused);
                let retired = hw.gpu.take_output();
                assert!(retired.cmds.is_empty() && retired.new_textures.is_empty());
                assert_eq!(retired.evicted, [3]);
            }
        }
    }
}

#[test]
fn mmio_inserts_an_archive_picture_and_keeps_guest_fallback_live() {
    use gx::host_draw::HostInsertError;
    use gx::host_rlyt::Error;
    use gx::u8_archive::Archive as U8;

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("hw-picture-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let fixture = Fixture(root);
    let bytes = host_picture::solid_picture_archive();
    let archive = U8::parse(&bytes).unwrap();
    let viewport = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let path = b"pack/blyt/plate.brlyt";
    let mut bad_bytes = bytes.clone();
    let material_tag = bad_bytes.windows(4).position(|tag| tag == b"mat1").unwrap();
    words(&mut bad_bytes, material_tag + 8 + 68, &[0]);
    let bad_archive = U8::parse(&bad_bytes).unwrap();
    let mut prefix = vec![8, 0x50, 0, 0, 2, 0, 8, 0x70, 0, 0, 0, 9];
    triangle(&mut prefix);
    copy(&mut prefix, 0x3000);
    prefix.resize((prefix.len() + 1).next_multiple_of(32) - 1, 0);
    prefix.push(0x61);
    let mut recovery = vec![0x47, 0, 0x12, 0x34];
    recovery.resize(32, 0);
    let mut fallback = Vec::new();
    triangle(&mut fallback);
    fallback.resize(fallback.len().next_multiple_of(32), 0);
    let mut suffix = Vec::new();
    copy(&mut suffix, 0x4000);
    triangle(&mut suffix);
    bp(&mut suffix, 0x45, 2);
    suffix.resize(suffix.len().next_multiple_of(32), 0);

    let mut reference = None;
    for (threaded, inject, invalid_resource) in [
        (false, false, false),
        (false, true, false),
        (true, true, false),
        (false, false, true),
        (true, false, true),
    ] {
        let hw = Rc::new(RefCell::new(Hw::new(fixture.ios())));
        let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
        mem.write_u16(0xcc00_0002, 0x10).unwrap();
        mem.write_u32(0xcc00_300c, 0x1000).unwrap();
        mem.write_u32(0xcc00_3010, 0x2000).unwrap();
        mem.write_u32(0xcc00_3014, 0x1000).unwrap();
        if threaded {
            hw.borrow_mut().gpu.start_thread(mem.view(), || {});
        }
        let mut layout = None;
        if inject {
            layout = Some(
                hw.borrow_mut()
                    .gpu
                    .load_rlyt_layout(&archive, path, b"pack", raster)
                    .unwrap(),
            );
        }
        let mut fields = Vec::new();
        for field in 0..2 {
            write_fifo(&mut mem, &prefix[..1]);
            let incomplete = Err(HostPortError::LayoutInsert(HostInsertError::IncompleteFifo));
            if let Some(layout) = &layout {
                assert_eq!(
                    hw.borrow_mut()
                        .submit_rlyt_layout(&mut mem, layout, viewport, viewport, 0.375),
                    incomplete
                );
            }
            write_fifo(&mut mem, &prefix[1..]);
            if let Some(layout) = &layout {
                assert_eq!(
                    hw.borrow_mut()
                        .submit_rlyt_layout(&mut mem, layout, viewport, viewport, 0.375),
                    incomplete
                );
            }
            write_fifo(&mut mem, &recovery);
            if let Some(layout) = &layout {
                assert_eq!(
                    hw.borrow_mut().submit_rlyt_layout(
                        &mut mem,
                        layout,
                        viewport,
                        viewport,
                        f32::NAN
                    ),
                    Err(HostPortError::Layout(Error::InvalidDepth))
                );
                assert_eq!(mem.read_u16(0xcc00_100e).unwrap(), 0x1234);
                assert!(!hw
                    .borrow_mut()
                    .submit_rlyt_layout(&mut mem, layout, viewport, Rect::default(), 0.375)
                    .unwrap());
                assert!(hw
                    .borrow_mut()
                    .submit_rlyt_layout(&mut mem, layout, viewport, viewport, 0.375)
                    .unwrap());
            } else {
                if invalid_resource {
                    assert!(matches!(
                        hw.borrow_mut()
                            .gpu
                            .load_rlyt_layout(&bad_archive, path, b"pack", raster),
                        Err(HostPortError::Layout(Error::UnsupportedFeature {
                            feature: "material structure flags",
                            ..
                        }))
                    ));
                    assert_eq!(
                        hw.borrow_mut()
                            .gpu
                            .load_rlyt_layout(&archive, path, b"spare", raster)
                            .err(),
                        Some(HostPortError::Layout(Error::MalformedTpl(0)))
                    );
                }
                write_fifo(&mut mem, &fallback);
            }
            write_fifo(&mut mem, &suffix);
            let mut hw = hw.borrow_mut();
            hw.advance(0, &mut mem);
            assert_eq!(hw.pe_finishes, field + 1);
            hw.gpu.request_output();
            if threaded {
                if let Some(layout) = &layout {
                    assert_eq!(
                        hw.submit_rlyt_layout(&mut mem, layout, viewport, viewport, 0.375),
                        Err(HostPortError::OutputPending)
                    );
                }
            }
            let output = hw.gpu.finish_output();
            let [Cmd::Draw(_), Cmd::CopyXfb { addr: 0x3000, .. }, Cmd::Draw(picture), Cmd::CopyXfb { addr: 0x4000, .. }, Cmd::Draw(_)] =
                output.cmds.as_slice()
            else {
                panic!("unexpected FIFO and picture order");
            };
            assert_eq!(output.draw_ops, 3);
            assert!(output.evicted.is_empty());
            if inject {
                assert_eq!(picture.count, 6);
                assert_eq!(output.shadings[picture.shading as usize].0[sh::TEX], 1);
                assert_eq!(output.new_textures.len(), usize::from(field == 0));
                if field == 0 {
                    assert_eq!(output.new_textures[0].levels, [[0, 255, 0, 255].repeat(64)]);
                }
            } else {
                assert_eq!(picture.count, 3);
                assert!(output.new_textures.is_empty());
                fields.push(output.digest());
            }
            hw.gpu.recycle(output);
        }
        let mut hw = hw.borrow_mut();
        if let Some(layout) = layout {
            hw.gpu.release_rlyt_layout(layout);
            let retired = hw.gpu.take_output();
            assert_eq!(retired.evicted, [1]);
            assert!(retired.cmds.is_empty() && retired.new_textures.is_empty());
        } else if let Some(expected) = &reference {
            assert_eq!(&fields, expected);
        } else {
            reference = Some(fields);
        }
    }
}

#[test]
fn trace_reads_the_display_list_at_fifo_dispatch_without_changing_output() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("hw-list-gx-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let fixture = Fixture(root);
    let mut reference = None;
    for threaded in [false, true] {
        for traced in [false, true] {
            let hw = Rc::new(RefCell::new(Hw::new(fixture.ios())));
            let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
            mem.write_u16(0xcc00_0002, 0x10).unwrap();
            mem.write_u32(0xcc00_300c, 0x1000).unwrap();
            mem.write_u32(0xcc00_3010, 0x1800).unwrap();
            mem.write_u32(0xcc00_3014, 0x1000).unwrap();
            let trace_path = fixture.0.join(format!("gx-{threaded}.trace"));
            if traced {
                hw.borrow_mut()
                    .set_gx_trace(hw::GxTrace::create(&trace_path).unwrap());
                hw.borrow_mut().begin_gx_trace_field(0, 0);
            }
            if threaded {
                hw.borrow_mut().gpu.start_thread(mem.view(), || {});
            }

            let mut start = [0; 32];
            start[31] = 0x40; // Split CALL_DL before its operands.
            write_fifo(&mut mem, &start);
            hw.borrow_mut().advance(0, &mut mem);
            mem.write_u16(0xcc00_0002, 0).unwrap();
            write_fifo(&mut mem, &[0; 32]); // An unlinked burst has raw offsets only.
            hw.borrow_mut().advance(0, &mut mem);
            mem.write_u16(0xcc00_0002, 0x10).unwrap();

            // Ordinary RAM writes after the opcode establish the payload the
            // decoder will see when the rest of the command arrives.
            let mut list = vec![0x61, 0x47, 0, 0x12, 0x34, 0x40];
            list.extend(0x5000_u32.to_be_bytes());
            list.extend(5_u32.to_be_bytes());
            mem.ram_mut(0x4000, list.len())
                .unwrap()
                .copy_from_slice(&list);
            mem.ram_mut(0x5000, 5)
                .unwrap()
                .copy_from_slice(&[0x61, 0x47, 0, 0xff, 0xff]);
            let mut tail = Vec::new();
            tail.extend(0x4000_u32.to_be_bytes());
            tail.extend((list.len() as u32).to_be_bytes());
            tail.push(0x40);
            tail.extend(0x1fff_ffe0_u32.to_be_bytes());
            tail.extend(32_u32.to_be_bytes());
            tail.resize(32, 0);
            write_fifo(&mut mem, &tail);
            hw.borrow_mut().advance(0, &mut mem);

            let token = mem.read_u16(0xcc00_100e).unwrap();
            assert_eq!(
                token, 0x1234,
                "nested list must retain existing skip behavior"
            );
            let result = (mem.hash(), hw.borrow_mut().gpu.take_output().digest());
            assert_eq!(*reference.get_or_insert(result), result);
            if traced {
                hw.borrow_mut().finish_gx_trace_field(0, true).unwrap();
                let log = fs::read_to_string(trace_path).unwrap();
                let lists: Vec<_> = log
                    .lines()
                    .filter(|line| line.contains(" display-list "))
                    .collect();
                assert_eq!(lists, [
                    "0 display-list fifo_end=72 addr=00004000 size=14 state=read data=6147001234400000500000000005",
                    "0 display-list fifo_end=72 addr=00005000 size=5 state=nested-skipped list_offset=5",
                    "0 display-list fifo_end=81 addr=1fffffe0 size=32 state=unavailable",
                ]);
            }
        }
    }
}

#[test]
fn trace_records_indexed_xf_words_and_preserves_fifo_results() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("hw-xf-trace-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let fixture = Fixture(root);
    let mut reference = None;
    for threaded in [false, true] {
        for traced in [false, true] {
            let hw = Rc::new(RefCell::new(Hw::new(fixture.ios())));
            let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
            mem.write_u16(0xcc00_0002, 0x10).unwrap();
            mem.write_u32(0xcc00_300c, 0x1000).unwrap();
            mem.write_u32(0xcc00_3010, 0x1800).unwrap();
            mem.write_u32(0xcc00_3014, 0x1000).unwrap();
            let trace_path = fixture.0.join(format!("indexed-xf-{threaded}.trace"));
            if traced {
                hw.borrow_mut()
                    .set_gx_trace(hw::GxTrace::create(&trace_path).unwrap());
                hw.borrow_mut().begin_gx_trace_field(0, 0);
            }
            if threaded {
                hw.borrow_mut().gpu.start_thread(mem.view(), || {});
            }

            let start = [
                0x08, 0xac, 0x80, 0x00, 0x40, 0x00, // CP array A base
                0x08, 0xbc, 0x00, 0x00, 0x00, 0x08, // CP array A stride
                0x08, 0xad, 0x81, 0x7f, 0xff, 0xfc, // CP array B base
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x20, // Indexed XF A opcode
            ];
            write_fifo(&mut mem, &start);
            hw.borrow_mut().advance(0, &mut mem);
            mem.write_u16(0xcc00_0002, 0).unwrap();
            write_fifo(&mut mem, &[0; 32]);
            hw.borrow_mut().advance(0, &mut mem);
            mem.write_u16(0xcc00_0002, 0x10).unwrap();

            mem.write_u32(0x8000_4000, 0x89ab_cdef).unwrap();
            mem.write_u32(0x8000_4008, 0x1122_3344).unwrap();
            mem.write_u32(0x8000_400c, 0x5566_7788).unwrap();
            mem.write_u32(0x817f_fffc, 0x99aa_bbcc).unwrap();
            let list = [0x20, 0x00, 0x00, 0x00, 0x0a]; // One word from array A, index zero.
            mem.ram_mut(0x8000_5000, list.len())
                .unwrap()
                .copy_from_slice(&list);
            let tail = [
                0x00, 0x01, 0x10, 0x00, // Remaining A operand: index 1, 2 words, XF 0
                0x28, 0x00, 0x00, 0x10, 0x08, // B index 0, 2 words, XF 8
                0x40, 0x80, 0x00, 0x50, 0x00, 0x00, 0x00, 0x00, 0x05, 0x61, 0x47, 0x00, 0x12,
                0x34, // PE token interrupt
                0, 0, 0, 0, 0, 0, 0, 0, 0,
            ];
            write_fifo(&mut mem, &tail);
            hw.borrow_mut().advance(0, &mut mem);
            let token = mem.read_u16(0xcc00_100e).unwrap();
            assert_eq!(token, 0x1234);
            let mut hw = hw.borrow_mut();
            let digest = hw.gpu.take_output().digest();
            let mut state = Snap::saver();
            hw.gpu.snap(&mut state);
            let result = (mem.hash(), digest, state.into_bytes());
            if let Some(expected) = &reference {
                assert!(
                    expected == &result,
                    "tracing or decoder mode changed GX state"
                );
            } else {
                reference = Some(result);
            }
            if traced {
                hw.finish_gx_trace_field(0, true).unwrap();
                let log = fs::read_to_string(trace_path).unwrap();
                let reads: Vec<_> = log
                    .lines()
                    .filter(|line| line.contains(" indexed-xf "))
                    .collect();
                assert_eq!(reads, [
                    "0 indexed-xf fifo_end=68 op=20 addr=80004008 xf=000 data=11223344",
                    "0 indexed-xf fifo_end=68 op=20 addr=8000400c xf=001 data=55667788",
                    "0 indexed-xf fifo_end=73 op=28 addr=817ffffc xf=008 data=99aabbcc",
                    "0 indexed-xf fifo_end=73 op=28 addr=81800000 xf=009 state=unavailable",
                    "0 indexed-xf fifo_end=82 op=20 addr=80004000 xf=00a list_offset=0 data=89abcdef",
                ]);
            }
        }
    }
}

#[test]
fn staged_rlyt_picture_preserves_fifo_and_keeps_stateful_fallback() {
    use gx::host_rlyt::Error;
    use gx::thread::GpuPort;
    use gx::u8_archive::Archive as U8;
    use hw::{GxTrace, StagedFifoDraws};

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(
        std::env::temp_dir().join(format!("hw-staged-picture-{}-{stamp}", std::process::id())),
    );
    let bytes = host_picture::solid_picture_archive();
    let archive = U8::parse(&bytes).unwrap();
    let viewport = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let raster = Raster {
        blend: 8,
        zmode: 0x1f,
        cull: 0,
        efb_alpha: true,
    };
    let load = |gpu: &mut GpuPort| {
        gpu.load_rlyt_layout(&archive, b"pack/blyt/plate.brlyt", b"pack", raster)
            .unwrap()
    };
    for (threaded, replace) in [(false, false), (false, true), (true, false), (true, true)] {
        // The inline case uses only XYZ and RGBA8. The threaded case has one
        // additional direct ST0. Both are literal, with no array RAM reads.
        let vat = 9u32 | (11 << 13) | if threaded { 9 << 21 } else { 0 };
        let mut prefix = vec![
            8,
            0x50,
            0,
            0,
            0x22,
            0,
            8,
            0x60,
            0,
            0,
            0,
            u8::from(threaded),
            8,
            0x70,
        ];
        prefix.extend(vat.to_be_bytes());
        copy(&mut prefix, 0x3000);
        prefix.resize(prefix.len().next_multiple_of(32), 0);
        let mut picture = host_picture::solid_picture_triangles(threaded);
        let picture_bytes = picture.len().next_multiple_of(32);
        if !replace {
            bp(&mut picture, 0x47, 0xabcd);
        }
        picture.resize(picture_bytes, 0);
        let mut suffix = Vec::new();
        copy(&mut suffix, 0x4000);
        bp(&mut suffix, 0x45, 2);
        suffix.resize(suffix.len().next_multiple_of(32), 0);

        let ios = fixture.ios();
        let trace_path = fixture
            .0
            .join(format!("picture-{threaded}-{replace}.gxtrace"));
        let hw = Rc::new(RefCell::new(Hw::new(ios)));
        hw.borrow_mut()
            .set_gx_trace(GxTrace::create(&trace_path).unwrap());
        hw.borrow_mut().begin_gx_trace_field(0, 0);
        let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
        mem.write_u16(0xcc00_0002, 0x10).unwrap();
        mem.write_u32(0xcc00_300c, 0x1000).unwrap();
        mem.write_u32(0xcc00_3010, 0x1800).unwrap();
        mem.write_u32(0xcc00_3014, 0x1000).unwrap();
        if threaded {
            hw.borrow_mut().gpu.start_thread(mem.view(), || {});
        }
        let layout = load(&mut hw.borrow_mut().gpu);
        write_fifo(&mut mem, &prefix);
        hw.borrow_mut().advance(0, &mut mem);
        let span = StagedFifoDraws {
            start: prefix.len() as u64,
            bytes: &picture,
        };
        let address = 0x1000 + span.start as u32;
        let mut stale = picture.clone();
        stale[4] ^= 1;
        let mut foreign = GpuPort::default();
        let foreign_layout = load(&mut foreign);

        write_fifo(&mut mem, &picture[..picture.len() - 1]);
        assert_eq!(
            hw.borrow_mut()
                .replace_staged_rlyt_layout(&mut mem, span, &layout, viewport, viewport, 0.375),
            Ok(false)
        );
        write_fifo(&mut mem, &picture[picture.len() - 1..]);
        assert_eq!(
            hw.borrow_mut().replace_staged_rlyt_layout(
                &mut mem,
                StagedFifoDraws {
                    bytes: &stale,
                    ..span
                },
                &layout,
                viewport,
                viewport,
                0.375
            ),
            Ok(false)
        );
        if replace {
            assert_eq!(
                hw.borrow_mut().replace_staged_rlyt_layout(
                    &mut mem,
                    span,
                    &foreign_layout,
                    viewport,
                    viewport,
                    0.375
                ),
                Err(HostPortError::Layout(Error::WrongGpu))
            );
            assert_eq!(
                hw.borrow_mut().replace_staged_rlyt_layout(
                    &mut mem,
                    span,
                    &layout,
                    viewport,
                    Rect::default(),
                    0.375
                ),
                Ok(false)
            );
            assert_eq!(
                hw.borrow_mut().replace_staged_rlyt_layout(
                    &mut mem,
                    span,
                    &layout,
                    viewport,
                    viewport,
                    f32::NAN
                ),
                Err(HostPortError::Layout(Error::InvalidDepth))
            );
        }
        assert!(mem
            .ram(address, picture.len())
            .unwrap()
            .iter()
            .all(|&byte| byte == 0));
        assert_eq!(
            hw.borrow_mut()
                .replace_staged_rlyt_layout(&mut mem, span, &layout, viewport, viewport, 0.375),
            Ok(replace)
        );
        if replace {
            assert_eq!(mem.ram(address, picture.len()).unwrap(), picture);
        } else {
            assert!(mem
                .ram(address, picture.len())
                .unwrap()
                .iter()
                .all(|&byte| byte == 0));
        }
        hw.borrow_mut().gpu.release_rlyt_layout(layout);
        write_fifo(&mut mem, &suffix);
        hw.borrow_mut().advance(0, &mut mem);
        assert_eq!(mem.ram(address, picture.len()).unwrap(), picture);
        assert_eq!(
            mem.ram(address + picture.len() as u32, suffix.len())
                .unwrap(),
            suffix
        );
        assert_eq!(
            mem.read_u32(0xcc00_3014).unwrap(),
            address + (picture.len() + suffix.len()) as u32
        );
        assert_eq!(
            mem.read_u16(0xcc00_100e).unwrap(),
            if replace { 0 } else { 0xabcd }
        );

        let mut hw = hw.borrow_mut();
        assert_eq!(hw.pe_finishes, 1);
        assert_eq!(hw.native_gx_model_replacements, 0);
        assert_eq!(hw.native_gx_layout_replacements, u64::from(replace));
        hw.finish_gx_trace_field(0, true).unwrap();
        let trace = fs::read_to_string(&trace_path).unwrap();
        let end = span.start + picture.len() as u64;
        let marker = format!("0 replace-rlyt start={} end={end}", span.start);
        assert_eq!(
            trace.lines().filter(|line| *line == marker).count(),
            usize::from(replace)
        );
        assert!(trace
            .lines()
            .any(|line| line.starts_with(&format!("0 burst offset={end} "))));

        let output = hw.gpu.take_output();
        let [Cmd::CopyXfb { addr: 0x3000, .. }, Cmd::Draw(draw), Cmd::CopyXfb { addr: 0x4000, .. }] =
            output.cmds.as_slice()
        else {
            panic!("expected one picture draw between the guest copies");
        };
        assert_eq!(draw.count, 6);
        assert_eq!(output.new_textures.len(), usize::from(replace));
        if replace {
            let id = output.new_textures[0].id;
            assert_eq!(output.shadings[draw.shading as usize].0[sh::TEX], id);
            assert!(output.evicted.is_empty());
            assert!(hw.gpu.take_output().evicted.is_empty());
            hw.gpu.recycle(output);
            assert_eq!(hw.gpu.take_output().evicted, [id]);
        }
    }
}

#[test]
fn staged_model_replacement_preserves_fifo_bytes_and_declines_atomically() {
    use hw::{GxTrace, StagedFifoDraws};

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture =
        Fixture(std::env::temp_dir().join(format!("hw-draw-span-{}-{stamp}", std::process::id())));
    let bytes = model_archive();
    let archive = Archive::parse(&bytes).unwrap();
    let plan = archive.opaque_draw_plan(b"board").unwrap().unwrap();
    let pose = OpaquePose {
        visible_bones: &[true],
        model_to_view: &[[
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]],
        view_to_clip: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let rect = Rect {
        x: 0,
        y: 0,
        w: 8,
        h: 8,
    };
    let mut before = vec![8, 0x50, 0, 0, 2, 0, 8, 0x70, 0, 0, 0, 9];
    triangle(&mut before);
    copy(&mut before, 0x3000);
    before.resize(before.len().next_multiple_of(32), 0);
    let mut guest = Vec::new();
    triangle(&mut guest);
    guest.resize(64, 0);
    let mut after = Vec::new();
    copy(&mut after, 0x6000);
    triangle(&mut after);
    bp(&mut after, 0x47, 0xabcd);
    bp(&mut after, 0x45, 2);
    after.resize(after.len().next_multiple_of(32), 0);
    let span = StagedFifoDraws {
        start: before.len() as u64,
        bytes: &guest,
    };
    let mut wrong_bytes = guest.clone();
    wrong_bytes[4] ^= 1;

    let mut fallback_digest = None;
    let mut replacement_digest = None;
    for (threaded, replace) in [(false, false), (true, false), (false, true), (true, true)] {
        let hw = Rc::new(RefCell::new(Hw::new(fixture.ios())));
        let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
        let trace_path = fixture.0.join(format!("span-{threaded}-{replace}.gxtrace"));
        hw.borrow_mut()
            .set_gx_trace(GxTrace::create(&trace_path).unwrap());
        hw.borrow_mut().begin_gx_trace_field(0, 0);
        mem.write_u16(0xcc00_0002, 0x10).unwrap();
        mem.write_u32(0xcc00_300c, 0x1000).unwrap();
        mem.write_u32(0xcc00_3010, 0x1800).unwrap();
        mem.write_u32(0xcc00_3014, 0x1000).unwrap();
        if threaded {
            hw.borrow_mut().gpu.start_thread(mem.view(), || {});
        }
        let sampler = hw
            .borrow_mut()
            .gpu
            .upload_mdl0_sampler(&archive, b"board", b"paint")
            .unwrap()
            .unwrap();
        let materials = [Some(OpaqueMaterial {
            sampler: &sampler,
            shading: Shading([0; SHADING_WORDS]),
            raster: Raster {
                blend: 0x18,
                zmode: 0x1f,
                cull: 0,
                efb_alpha: true,
            },
        })];
        write_fifo(&mut mem, &before);
        hw.borrow_mut().advance(0, &mut mem);
        let fifo_addr = 0x1000 + before.len() as u32;
        write_fifo(&mut mem, &guest[..63]);
        assert_eq!(
            hw.borrow_mut()
                .replace_staged_model_draws(&mut mem, span, &plan, &pose, &materials, rect),
            Ok(false)
        );
        assert_eq!(mem.ram(fifo_addr, 64).unwrap(), &[0; 64]);
        write_fifo(&mut mem, &guest[63..]);
        assert_eq!(
            hw.borrow_mut().replace_staged_model_draws(
                &mut mem,
                StagedFifoDraws {
                    bytes: &wrong_bytes,
                    ..span
                },
                &plan,
                &pose,
                &materials,
                rect,
            ),
            Ok(false)
        );
        assert_eq!(
            hw.borrow_mut().replace_staged_model_draws(
                &mut mem,
                StagedFifoDraws {
                    start: span.start + 32,
                    ..span
                },
                &plan,
                &pose,
                &materials,
                rect,
            ),
            Ok(false)
        );
        assert_eq!(
            hw.borrow_mut()
                .replace_staged_model_draws(&mut mem, span, &plan, &pose, &[], rect),
            Err(HostPortError::Injection(OpaqueInjectError::Submit(
                OpaqueSubmitError::MissingMaterial(0)
            )))
        );
        let mut foreign = gx::thread::GpuPort::default();
        let foreign_sampler = foreign
            .upload_mdl0_sampler(&archive, b"board", b"paint")
            .unwrap()
            .unwrap();
        let foreign_materials = [Some(OpaqueMaterial {
            sampler: &foreign_sampler,
            ..materials[0].unwrap()
        })];
        assert_eq!(
            hw.borrow_mut().replace_staged_model_draws(
                &mut mem,
                span,
                &plan,
                &pose,
                &foreign_materials,
                rect
            ),
            Err(HostPortError::Injection(OpaqueInjectError::Submit(
                OpaqueSubmitError::WrongGpu
            )))
        );
        let hidden = OpaquePose {
            visible_bones: &[false],
            ..pose
        };
        assert_eq!(
            hw.borrow_mut()
                .replace_staged_model_draws(&mut mem, span, &plan, &hidden, &materials, rect),
            Ok(false)
        );
        assert_eq!(mem.ram(fifo_addr, 64).unwrap(), &[0; 64]);
        if replace {
            assert_eq!(
                hw.borrow_mut()
                    .replace_staged_model_draws(&mut mem, span, &plan, &pose, &materials, rect),
                Ok(true)
            );
            assert_eq!(mem.ram(fifo_addr, 64).unwrap(), &guest);
            assert_eq!(
                hw.borrow_mut()
                    .replace_staged_model_draws(&mut mem, span, &plan, &pose, &materials, rect),
                Ok(false)
            );
        }
        write_fifo(&mut mem, &after);
        let staged = if replace {
            after.clone()
        } else {
            [guest.as_slice(), &after].concat()
        };
        let start = span.start + if replace { 64 } else { 0 };
        let bad = StagedFifoDraws {
            start,
            bytes: &staged,
        };
        assert_eq!(
            hw.borrow_mut()
                .replace_staged_model_draws(&mut mem, bad, &plan, &pose, &materials, rect),
            Ok(false)
        ); // A real copy, draw and PE events still belong to guest FIFO.
        hw.borrow_mut().advance(0, &mut mem);
        assert_eq!(mem.ram(fifo_addr, 64).unwrap(), &guest);
        assert_eq!(mem.ram(fifo_addr + 64, after.len()).unwrap(), &after);
        assert_eq!(mem.read_u16(0xcc00_100e).unwrap(), 0xabcd);
        assert_eq!(hw.borrow().pe_finishes, 1);
        assert_eq!(hw.borrow().native_gx_model_replacements, u64::from(replace));
        hw.borrow_mut().finish_gx_trace_field(0, true).unwrap();
        let trace = fs::read_to_string(&trace_path).unwrap();
        for offset in [span.start, span.start + 32] {
            assert!(trace.lines().any(|line| line
                .starts_with(&format!("0 burst offset={offset} "))
                && line.contains(" linked=1 ")));
        }
        let replacement = format!(
            "0 replace-model start={} end={}",
            span.start,
            span.start + 64
        );
        assert_eq!(
            trace.lines().filter(|line| *line == replacement).count(),
            usize::from(replace)
        );
        assert_eq!(
            trace
                .lines()
                .filter(|line| line.starts_with("0 host-draw offset="))
                .count(),
            usize::from(replace)
        );
        let output = hw.borrow_mut().gpu.take_output();
        let [Cmd::Draw(_), Cmd::CopyXfb { addr: 0x3000, .. }, Cmd::Draw(draw), Cmd::CopyXfb { addr: 0x6000, .. }, Cmd::Draw(_)] =
            output.cmds.as_slice()
        else {
            panic!("expected both copies and exactly three draws");
        };
        if replace {
            assert_eq!(
                output.shadings[draw.shading as usize].0[sh::TEX],
                output.new_textures[0].id
            );
            assert_eq!(
                output.digest(),
                *replacement_digest.get_or_insert(output.digest())
            );
        } else {
            assert_eq!(
                output.shadings[draw.shading as usize].0[sh::TEX],
                gx::NO_TEXTURE
            );
            assert_eq!(
                output.digest(),
                *fallback_digest.get_or_insert(output.digest())
            );
        }
    }
    assert_ne!(replacement_digest, fallback_digest);
}

#[test]
fn staged_display_list_checks_live_payload_and_fifo_ram_aliases() {
    assert_staged_display_lists(ListSpan::One, true);
}

#[test]
fn staged_display_list_sequence_checks_every_payload_before_worker_commit() {
    assert_staged_display_lists(ListSpan::Many, true);
}

#[test]
fn staged_display_list_sequence_replays_only_witnessed_setup() {
    for threaded in [false, true] {
        assert_staged_display_lists(ListSpan::WithSetup, threaded);
    }
}

#[test]
fn staged_preprimitive_list_requires_live_setup_payload() {
    assert_staged_display_lists(ListSpan::WithSetupList, true);
}

#[test]
fn staged_authored_strip_rolls_back_when_live_bytes_change() {
    assert_staged_display_lists(ListSpan::WithStrip, true);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ListSpan {
    One,
    Many,
    WithSetup,
    WithSetupList,
    WithStrip,
}

fn assert_staged_display_lists(path: ListSpan, threaded: bool) {
    use hw::{GxTrace, StagedFifoDisplayList, StagedFifoDisplayLists, StagedFifoDraws};

    const FIRST_LIST: u32 = 0x8000_5100;
    const SETUP_LIST: u32 = 0x8000_5200;
    const SETUP: &[u8] = &[
        0x08, 0x70, 0, 0, 0, 3, // XYZ, direct S8
        0x10, 0, 0, 0x10, 8, 0, 0, 0, 0, // XF vertex spec
    ];
    const MODEL: usize = 0xc0;
    const OBJECT: usize = MODEL + 0x180;
    const POSITIONS: u32 = 0x7000;
    const COORDS: u32 = 0x8000;
    const STRIP: &[u8] = &[0x98, 0, 4, 0, 0, 1, 1, 2, 2, 2, 2];
    const STRIP_SETUP: &[u8] = &[
        8, 0x50, 0, 0, 4, 0, 8, 0x60, 0, 0, 0, 2, 8, 0x70, 1, 0x20, 0, 9,
    ];
    let sequence = path != ListSpan::One;
    let setup_list = path == ListSpan::WithSetupList;
    let strip = path == ListSpan::WithStrip;
    let preserve_setup = setup_list || strip || path == ListSpan::WithSetup;

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture =
        Fixture(std::env::temp_dir().join(format!("hw-list-span-{}-{stamp}", std::process::id())));
    let mut bytes = model_archive();
    if strip {
        words(&mut bytes, MODEL + 0x5c, &[4, 2]);
        words(&mut bytes, OBJECT + 0x28, &[STRIP.len() as u32]);
        words(&mut bytes, OBJECT + 0x40, &[4, 2]);
        bytes[OBJECT + 0xb0..OBJECT + 0xb0 + STRIP.len()].copy_from_slice(STRIP);
    }
    let archive = Archive::parse(&bytes).unwrap();
    let plan = archive.opaque_draw_plan(b"board").unwrap().unwrap();
    let pose = OpaquePose {
        visible_bones: &[true],
        model_to_view: &[[
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]],
        view_to_clip: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let rect = Rect {
        x: 0,
        y: 0,
        w: 8,
        h: 8,
    };
    let mut before = vec![8, 0x50, 0, 0, 2, 0, 8, 0x70, 0, 0, 0, 9];
    triangle(&mut before);
    copy(&mut before, 0x3000);
    if strip {
        for (reg, value) in [(0xa0, POSITIONS), (0xb0, 12), (0xa4, COORDS), (0xb4, 8)] {
            before.extend([8, reg]);
            before.extend(value.to_be_bytes());
        }
    }
    before.resize(before.len().next_multiple_of(32), 0);
    let mut after = Vec::new();
    if preserve_setup {
        bp(&mut after, 0x47, 0xbaba);
    }
    copy(&mut after, 0x6000);
    after.resize(after.len().next_multiple_of(32), 0);

    for (replace, alias) in [(true, false), (false, false), (false, true)] {
        let hw = Rc::new(RefCell::new(Hw::new(fixture.ios())));
        let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
        let trace_path = fixture.0.join(format!("list-{replace}-{alias}.gxtrace"));
        hw.borrow_mut()
            .set_gx_trace(GxTrace::create(&trace_path).unwrap());
        hw.borrow_mut().begin_gx_trace_field(0, 0);
        mem.write_u16(0xcc00_0002, 0x10).unwrap();
        mem.write_u32(0xcc00_300c, 0x1000).unwrap();
        mem.write_u32(0xcc00_3010, 0x1800).unwrap();
        mem.write_u32(0xcc00_3014, 0x1000).unwrap();
        if strip {
            mem.ram_mut(0x8000_0000 + POSITIONS, 36)
                .unwrap()
                .copy_from_slice(&bytes[MODEL + 0x140..MODEL + 0x164]);
            mem.ram_mut(0x8000_0000 + COORDS, 24)
                .unwrap()
                .copy_from_slice(&bytes[MODEL + 0x2c0..MODEL + 0x2d8]);
        }
        if threaded {
            hw.borrow_mut().gpu.start_thread(mem.view(), || {});
        }
        let sampler = hw
            .borrow_mut()
            .gpu
            .upload_mdl0_sampler(&archive, b"board", b"paint")
            .unwrap()
            .unwrap();
        let materials = [Some(OpaqueMaterial {
            sampler: &sampler,
            shading: Shading([0; SHADING_WORDS]),
            raster: Raster {
                blend: 0x18,
                zmode: 0x1f,
                cull: 0,
                efb_alpha: true,
            },
        })];
        write_fifo(&mut mem, &before);
        hw.borrow_mut().advance(0, &mut mem);
        let fifo_addr = 0x1000 + before.len() as u32;
        let list_offset = if sequence { 32 } else { 0 };
        let list_addr = if alias {
            (fifo_addr + list_offset) | 0xc000_0000
        } else {
            0x8000_5000
        };
        let mut fifo = vec![0; 64];
        let write_call = |fifo: &mut [u8], addr: u32, size: usize| {
            fifo[0] = 0x40;
            fifo[1..5].copy_from_slice(&addr.to_be_bytes());
            fifo[5..9].copy_from_slice(&(size as u32).to_be_bytes());
        };
        if sequence {
            write_call(&mut fifo, FIRST_LIST, 64);
        }
        write_call(&mut fifo[list_offset as usize..], list_addr, 64);
        if preserve_setup {
            if setup_list {
                write_call(&mut fifo[9..], SETUP_LIST, SETUP.len());
                mem.ram_mut(SETUP_LIST, SETUP.len())
                    .unwrap()
                    .copy_from_slice(SETUP);
            } else if !strip {
                fifo[9..15].copy_from_slice(&[0x08, 0x70, 0, 0, 0, 9]);
            }
            fifo[41..46].copy_from_slice(&[0x61, 0xfe, 0, 0, 0xff]);
        }
        let span = StagedFifoDraws {
            start: before.len() as u64,
            bytes: &fifo,
        };

        let mut first_payload = Vec::new();
        if strip {
            first_payload.extend_from_slice(STRIP_SETUP);
        } else {
            triangle(&mut first_payload);
        }
        let mut payload = if strip {
            STRIP.to_vec()
        } else if setup_list {
            vec![0x90, 0, 3, 0, 0, 1, 1, 0, 1, 0, 1, 0]
        } else {
            first_payload.clone()
        };
        let command_end = payload.len();
        payload.resize(64, 0);
        first_payload.resize(64, 0);
        if !strip {
            first_payload[11..15].copy_from_slice(&0.75_f32.to_be_bytes());
        }
        let mut stateful = payload.clone();
        stateful[command_end..command_end + 5].copy_from_slice(&[0x61, 0x47, 0, 0xfa, 0xce]);
        let mut nested = payload.clone();
        nested[command_end..command_end + 9]
            .copy_from_slice(&[0x40, 0x80, 0, 0x50, 0, 0, 0, 0, 64]);
        mem.ram_mut(FIRST_LIST, 64)
            .unwrap()
            .copy_from_slice(&first_payload);

        write_fifo(&mut mem, &fifo);
        let attempt = |mem: &mut Mem, expected: &[u8]| {
            if preserve_setup {
                let pure = [first_payload.as_slice(), expected];
                let with_setup = [first_payload.as_slice(), SETUP, expected];
                hw.borrow_mut()
                    .replace_staged_model_display_lists_with_setup(
                        mem,
                        StagedFifoDisplayLists {
                            fifo: span,
                            payloads: if setup_list { &with_setup } else { &pure },
                        },
                        &plan,
                        &pose,
                        &materials,
                        rect,
                    )
            } else if sequence {
                hw.borrow_mut().replace_staged_model_display_lists(
                    mem,
                    StagedFifoDisplayLists {
                        fifo: span,
                        payloads: &[&first_payload, expected],
                    },
                    &plan,
                    &pose,
                    &materials,
                    rect,
                )
            } else {
                hw.borrow_mut().replace_staged_model_display_list(
                    mem,
                    StagedFifoDisplayList {
                        fifo: span,
                        payload: expected,
                    },
                    &plan,
                    &pose,
                    &materials,
                    rect,
                )
            }
        };
        if setup_list && !alias {
            mem.ram_mut(list_addr, 64)
                .unwrap()
                .copy_from_slice(&payload);
            // The later draw is current. Only the pre-primitive setup is stale.
            mem.ram_mut(SETUP_LIST, SETUP.len()).unwrap()[5] = 9;
            assert_eq!(attempt(&mut mem, &payload), Ok(false));
            let current_setup = mem.ram_mut(SETUP_LIST, SETUP.len()).unwrap();
            assert_eq!(current_setup[5], 9);
            current_setup.copy_from_slice(SETUP);
            assert_eq!(mem.ram(fifo_addr, 64).unwrap(), &[0; 64]);
        }
        if !alias {
            // The outer call remains unchanged throughout these declines.
            mem.ram_mut(list_addr, 64)
                .unwrap()
                .copy_from_slice(&stateful);
            assert_eq!(attempt(&mut mem, &payload), Ok(false)); // Stale witness.
            assert_eq!(attempt(&mut mem, &stateful), Ok(false)); // BP token in the list.
            assert_eq!(mem.ram(fifo_addr, 64).unwrap(), &[0; 64]);
            mem.ram_mut(list_addr, 64).unwrap().copy_from_slice(&nested);
            assert_eq!(attempt(&mut mem, &nested), Ok(false)); // Nested call.
            assert_eq!(mem.ram(fifo_addr, 64).unwrap(), &[0; 64]);
        }
        mem.ram_mut(list_addr, 64)
            .unwrap()
            .copy_from_slice(&payload);
        if replace || alias {
            assert_eq!(attempt(&mut mem, &payload), Ok(replace));
        } else {
            // After declining an exact stateful list, the original call must
            // deliver its PE token and draw when drained normally.
            mem.ram_mut(list_addr, 64)
                .unwrap()
                .copy_from_slice(&stateful);
            assert_eq!(attempt(&mut mem, &stateful), Ok(false));
        }
        if alias {
            assert_eq!(mem.ram(list_addr, 64).unwrap(), &payload);
        }
        write_fifo(&mut mem, &after);
        hw.borrow_mut().advance(0, &mut mem);
        assert_eq!(mem.ram(fifo_addr, 64).unwrap(), &fifo);
        assert_eq!(
            mem.read_u16(0xcc00_100e).unwrap(),
            if preserve_setup {
                if replace || alias {
                    0x00ba
                } else {
                    0xfaba
                }
            } else if replace || alias {
                0
            } else {
                0xface
            }
        );
        hw.borrow_mut().finish_gx_trace_field(0, true).unwrap();
        let trace = fs::read_to_string(trace_path).unwrap();
        let markers: Vec<_> = trace
            .lines()
            .filter(|line| line.contains(" replace-model-list "))
            .collect();
        let mut expected_markers = Vec::new();
        if replace {
            if sequence {
                expected_markers.push(format!(
                    "0 replace-model-list addr={FIRST_LIST:08x} size=64"
                ));
            }
            if setup_list {
                expected_markers.push(format!(
                    "0 replace-model-list addr={SETUP_LIST:08x} size={}",
                    SETUP.len()
                ));
            }
            expected_markers.push(format!("0 replace-model-list addr={list_addr:08x} size=64"));
        }
        assert_eq!(markers, expected_markers);
        assert_eq!(
            trace
                .lines()
                .filter(|line| line.contains(" display-list fifo_end="))
                .count(),
            if replace {
                0
            } else if alias {
                2 + usize::from(sequence) + usize::from(setup_list)
            } else {
                1 + usize::from(sequence) + usize::from(setup_list)
            },
        );
        let out = hw.borrow_mut().gpu.take_output();
        if alias && (!sequence || strip) {
            assert!(matches!(
                out.cmds.as_slice(),
                [
                    Cmd::Draw(_),
                    Cmd::CopyXfb { addr: 0x3000, .. },
                    Cmd::CopyXfb { addr: 0x6000, .. }
                ]
            )); // Publishing the raw call replaced the old list in RAM.
        } else {
            let [Cmd::Draw(_), Cmd::CopyXfb { addr: 0x3000, .. }, Cmd::Draw(draw), Cmd::CopyXfb { addr: 0x6000, .. }] =
                out.cmds.as_slice()
            else {
                panic!("expected one draw between the copies");
            };
            let tex = out.shadings[draw.shading as usize].0[sh::TEX];
            assert_eq!(
                tex,
                if replace {
                    out.new_textures[0].id
                } else {
                    gx::NO_TEXTURE
                }
            );
            assert_eq!(
                draw.count,
                if strip || (sequence && !replace && !alias) {
                    6
                } else {
                    3
                }
            );
        }
    }
}

#[test]
fn mmio_bursts_order_host_model_and_copies_in_both_ports() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("hw-host-gx-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let fixture = Fixture(root);
    let brres = model_archive();
    let archive = Archive::parse(&brres).unwrap();
    let plan = archive.opaque_draw_plan(b"board").unwrap().unwrap();
    let pose = OpaquePose {
        visible_bones: &[true],
        model_to_view: &[[
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]],
        view_to_clip: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };
    let rect = Rect {
        x: 0,
        y: 0,
        w: 8,
        h: 8,
    };
    let mut prefix = vec![8, 0x50, 0, 0, 2, 0, 8, 0x70, 0, 0, 0, 9];
    triangle(&mut prefix);
    copy(&mut prefix, 0x3000);
    prefix.resize((prefix.len() + 1).next_multiple_of(32) - 1, 0);
    prefix.push(0x61); // The BP token begins exactly at a burst boundary.
    let mut recovery = vec![0x47, 0, 0x12, 0x34];
    recovery.resize(32, 0);
    let mut suffix = Vec::new();
    copy(&mut suffix, 0x4000);
    triangle(&mut suffix);
    bp(&mut suffix, 0x45, 2);
    suffix.resize(suffix.len().next_multiple_of(32), 0);

    let mut digest = None;
    for threaded in [false, true] {
        let hw = Rc::new(RefCell::new(Hw::new(fixture.ios())));
        let mut mem = Mem::new(Box::new(HwPort(hw.clone())));
        mem.write_u16(0xcc00_0002, 0x10).unwrap();
        mem.write_u32(0xcc00_300c, 0x1000).unwrap();
        mem.write_u32(0xcc00_3010, 0x1800).unwrap();
        mem.write_u32(0xcc00_3014, 0x1000).unwrap();
        if threaded {
            hw.borrow_mut().gpu.start_thread(mem.view(), || {});
        }
        let bind = |name| {
            hw.borrow_mut()
                .gpu
                .upload_mdl0_sampler(&archive, b"board", name)
                .unwrap()
                .unwrap()
        };
        let sampler = bind(b"paint");
        let unused = bind(b"paint");
        let mut checked = Shading([0; SHADING_WORDS]);
        unused.bind(&mut checked);
        let evicted = checked.0[sh::TEX];
        hw.borrow_mut().gpu.release_mdl0_sampler(unused);
        let materials = [Some(OpaqueMaterial {
            sampler: &sampler,
            shading: Shading([0; SHADING_WORDS]),
            raster: Raster {
                blend: 0x18,
                zmode: 0x1f,
                cull: 0,
                efb_alpha: true,
            },
        })];

        let mut foreign = gx::thread::GpuPort::default();
        assert_eq!(
            foreign.submit_opaque_draws(&plan, &pose, &materials, rect),
            Err(HostPortError::Injection(OpaqueInjectError::Submit(
                OpaqueSubmitError::WrongGpu
            )))
        );
        assert!(foreign.take_output().cmds.is_empty());

        let incomplete = Err(HostPortError::Injection(OpaqueInjectError::IncompleteFifo));
        write_fifo(&mut mem, &prefix[..1]);
        assert_eq!(
            hw.borrow_mut()
                .submit_opaque_draws(&mut mem, &plan, &pose, &materials, rect),
            incomplete
        );
        write_fifo(&mut mem, &prefix[1..]);
        assert_eq!(
            hw.borrow_mut()
                .submit_opaque_draws(&mut mem, &plan, &pose, &materials, rect),
            incomplete
        );
        assert_eq!(mem.ram(0x1000, prefix.len()).unwrap(), prefix);
        assert_eq!(mem.read_u16(0xcc00_100e).unwrap(), 0);
        write_fifo(&mut mem, &recovery);
        assert_eq!(
            hw.borrow_mut()
                .submit_opaque_draws(&mut mem, &plan, &pose, &[], rect),
            Err(HostPortError::Injection(OpaqueInjectError::Submit(
                OpaqueSubmitError::MissingMaterial(0)
            )))
        );
        assert_eq!(mem.read_u16(0xcc00_100e).unwrap(), 0x1234);
        hw.borrow_mut()
            .submit_opaque_draws(&mut mem, &plan, &pose, &materials, rect)
            .unwrap();
        write_fifo(&mut mem, &suffix);
        let mut hw = hw.borrow_mut();
        hw.advance(0, &mut mem);
        assert_eq!(hw.pe_finishes, 1);
        hw.gpu.request_output();
        if threaded {
            assert_eq!(
                hw.submit_opaque_draws(&mut mem, &plan, &pose, &materials, rect),
                Err(HostPortError::OutputPending)
            );
        }
        hw.gpu.release_mdl0_sampler(sampler);
        let output = hw.gpu.finish_output();
        assert_eq!(output.draw_ops, 3);
        let [Cmd::Draw(_), Cmd::CopyXfb { addr: 0x3000, .. }, Cmd::Draw(host), Cmd::CopyXfb { addr: 0x4000, .. }, Cmd::Draw(_)] =
            output.cmds.as_slice()
        else {
            panic!("unexpected MMIO-to-output order")
        };
        let [upload] = output.new_textures.as_slice() else {
            panic!("releasing the sampler discarded a draw's pending upload")
        };
        assert_eq!(output.shadings[host.shading as usize].0[sh::TEX], upload.id);
        assert_eq!(&upload.levels[0][..4], &[0x89; 4]);
        assert_eq!(output.evicted, [evicted]);
        assert_eq!(*digest.get_or_insert(output.digest()), output.digest());
        let id = upload.id;
        assert!(hw.gpu.take_output().evicted.is_empty());
        hw.gpu.recycle(output);
        assert_eq!(hw.gpu.take_output().evicted, [id]);
        assert!(hw.gpu.take_output().evicted.is_empty());
    }
}
