use super::{DiscFixture, System, ACTOR, STATE};
use gx::brres::{Archive, OpaqueInjectError, OpaqueMaterial, OpaquePose, OpaqueSubmitError};
use gx::thread::HostPortError;
use gx::{sh, Cmd, Raster, Rect, Shading, NO_TEXTURE, SHADING_WORDS};

#[path = "../../hw/tests/support/host_model.rs"]
mod host_model;

const PROGRAM: u32 = ACTOR + 0x2000;
const FIFO_BASE: u32 = 0x0020_0000;
const TEX: u32 = 0x0030_0000;
const PREFIX: u32 = STATE + 0x1000;
const TARGET: u32 = STATE + 0x1400;
const NOPS: u32 = STATE + 0x1600;
const SUFFIX: u32 = STATE + 0x1800;
const IRQ_COUNT: u32 = STATE + 0x1c00;
const GATHER: u32 = 0xcc00_8000;
const PE_STATUS: u32 = 0xcc00_100a;
const NOP: u32 = 0x6000_0000;
const TARGET_POINTS: [[f32; 3]; 3] = [[-0.5, -0.5, 0.25], [0.5, -0.5, 0.5], [0.0, 0.5, 0.75]];
const UV: [[f32; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];

fn word_instruction(op: u32, register: u32, base: u32, offset: u32) -> u32 {
    (op << 26) | (register << 21) | (base << 16) | offset
}

#[derive(Default)]
struct Program(Vec<u32>);

impl Program {
    fn load(&mut self, register: u32, value: u32) {
        self.0.push(word_instruction(15, register, 0, value >> 16)); // lis
        self.0
            .push(word_instruction(24, register, register, value & 0xffff)); // ori
    }

    fn store(&mut self, op: u32, address: u32, value: u32) {
        self.load(4, address);
        self.load(5, value);
        self.0.push(word_instruction(op, 5, 4, 0));
    }

    fn fifo(&mut self, bytes: usize) {
        assert!(bytes.is_multiple_of(32));
        self.load(4, GATHER);
        for at in (0..bytes as u32).step_by(4) {
            self.0.push(word_instruction(32, 6, 7, at)); // lwz r6,offset(r7)
            self.0.push(word_instruction(36, 6, 4, 0)); // stw r6,0(r4)
        }
    }

    fn sentinel(&mut self) -> u32 {
        let pc = PROGRAM + self.0.len() as u32 * 4;
        self.0.push(NOP);
        pc
    }

    fn finish(mut self, system: &mut System) {
        self.load(7, 0);
        self.0.push(0x4800_0000); // park until the VI field boundary
        for (i, word) in self.0.into_iter().enumerate() {
            system.mem.write_u32(PROGRAM + i as u32 * 4, word).unwrap();
        }
        system.cpu.pc = PROGRAM;
    }
}

#[derive(Default)]
struct Fifo(Vec<u8>);

impl Fifo {
    fn cp(&mut self, reg: u8, value: u32) {
        self.0.extend([8, reg]);
        self.0.extend(value.to_be_bytes());
    }

    fn bp(&mut self, reg: u8, value: u32) {
        self.0.push(0x61);
        self.0.extend((u32::from(reg) << 24 | value).to_be_bytes());
    }

    fn xf(&mut self, reg: u16, values: &[u32]) {
        self.0.push(0x10);
        self.0
            .extend((((values.len() as u32 - 1) << 16) | u32::from(reg)).to_be_bytes());
        for value in values {
            self.0.extend(value.to_be_bytes());
        }
    }

    fn triangle(&mut self, points: [[f32; 3]; 3], rgba: [u8; 4]) {
        self.0.extend([0x90, 0, 3]);
        for (point, uv) in points.into_iter().zip(UV) {
            for coord in point {
                self.0.extend(coord.to_be_bytes());
            }
            self.0.extend(rgba);
            for coord in uv {
                self.0.extend(coord.to_be_bytes());
            }
        }
    }

    fn copy(&mut self, xfb: u32) {
        self.bp(0x49, 0);
        self.bp(0x4a, 63 | (63 << 10));
        self.bp(0x4b, xfb >> 5);
        self.bp(0x52, 1 << 14);
    }

    fn place(mut self, system: &mut System, address: u32) -> usize {
        self.0.resize(self.0.len().next_multiple_of(32), 0);
        let len = self.0.len();
        system
            .mem
            .ram_mut(address, len)
            .unwrap()
            .copy_from_slice(&self.0);
        len
    }
}

fn fifo_setup() -> Fifo {
    let mut fifo = Fifo::default();
    fifo.cp(0x50, (1 << 9) | (1 << 13)); // direct position and color
    fifo.cp(0x60, 1); // direct ST0
    fifo.cp(0x70, 1 | (4 << 1) | (5 << 14) | (1 << 21) | (4 << 22));
    fifo.xf(
        0,
        &[
            1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
        ]
        .map(f32::to_bits),
    );
    fifo.xf(
        0x101a,
        &[320.0f32, 264.0, 16_777_216.0, 662.0, 606.0, 0.0].map(f32::to_bits),
    );
    fifo.xf(
        0x1020,
        &[
            1.0f32.to_bits(),
            0,
            1.0f32.to_bits(),
            0,
            1.0f32.to_bits(),
            0,
            1,
        ],
    );
    fifo.xf(0x1009, &[1]);
    fifo.xf(0x100e, &[1]);
    fifo.xf(0x1010, &[1]);
    fifo.xf(0x103f, &[1]);
    fifo.xf(0x1040, &[5 << 7]); // texgen 0 passes authored ST through identity
    fifo.bp(0x59, 171 | (171 << 10));
    fifo.bp(0x20, 342 | (342 << 12));
    fifo.bp(0x21, (527 + 342) | ((639 + 342) << 12));
    fifo.bp(0x41, 0x18);
    fifo.bp(0x40, 0x1f);
    fifo.bp(0x43, 1);
    fifo.bp(0xf3, (7 << 16) | (7 << 19));
    fifo.bp(0xf6, 4);
    fifo.bp(0xf7, 14);
    fifo.bp(
        0xc1,
        (7 << 13) | (7 << 10) | (7 << 7) | (5 << 4) | (1 << 19),
    );
    fifo
}

fn vertex_color(fifo: &mut Fifo) {
    fifo.bp(0x00, 0x10);
    fifo.bp(0x28, 0);
    fifo.bp(0xc0, 0x8_fffa);
}

fn texture_color(fifo: &mut Fifo) {
    fifo.bp(0x00, 0x11);
    fifo.bp(0x28, 1 << 6);
    fifo.bp(0xc0, 0x8_fff8);
    fifo.bp(0x80, 0x100);
    fifo.bp(0x88, 7 | (3 << 10) | (gx::texture::I8 << 20));
    fifo.bp(0x94, TEX >> 5);
    fifo.bp(0x30, 7);
    fifo.bp(0x31, 3);
}

fn host_shading() -> Shading {
    let mut state = [0; SHADING_WORDS];
    state[sh::GENMODE] = 0x11;
    state[sh::TREF] = 1 << 6;
    state[sh::ENV] = 0x8_fff8;
    state[sh::ENV + 1] = (7 << 13) | (7 << 10) | (7 << 7) | (5 << 4) | (1 << 19);
    state[sh::KSEL] = 4;
    state[sh::KSEL + 1] = 14;
    state[sh::ALPHA_TEST] = (7 << 16) | (7 << 19);
    state[sh::PE_CONTROL] = 1;
    state[sh::BLEND] = 0x18;
    state[sh::TEX..sh::TEX + 8].fill(NO_TEXTURE);
    state[sh::SU_SIZE..sh::SU_SIZE + 8].fill(1 | (1 << 16));
    state[sh::FOG_WIDTH] = 320.0f32.to_bits();
    Shading(state)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    Fifo,
    Host,
    Declined,
}

#[derive(Debug, PartialEq, Eq)]
struct Field {
    output: u64,
    clock: u64,
    steps: u64,
    irq_count: u32,
    fifo_head: u32,
    xfb: u32,
}

fn run(fixture: &DiscFixture, route: Route, threaded: bool) -> Vec<Field> {
    let mut system = fixture.boot(&format!("gx-{route:?}-{threaded}"));
    system.mem.ram_mut(TEX, 32).unwrap().fill(0x89);
    system.mem.write_u32(IRQ_COUNT, 0).unwrap();
    system.cpu.msr |= guest_cpu::MSR_EE;
    system.cpu.gpr[23] = IRQ_COUNT;
    system.cpu.gpr[24] = PE_STATUS;
    system.cpu.gpr[25] = 0xf;
    // The guest handler counts the real PE interrupt, clears both pending
    // flags while retaining the enables, then resumes the interrupted code.
    for (i, word) in [
        word_instruction(32, 20, 23, 0),
        word_instruction(14, 20, 20, 1),
        word_instruction(36, 20, 23, 0),
        word_instruction(44, 25, 24, 0),
        0x4c00_0064, // rfi
    ]
    .into_iter()
    .enumerate()
    {
        system.mem.write_u32(0x500 + i as u32 * 4, word).unwrap();
    }
    let hw = system.hw.clone();
    if threaded {
        hw.borrow_mut().gpu.start_thread(system.mem.view(), || {});
    }
    let bytes = host_model::model_archive();
    let archive = Archive::parse(&bytes).unwrap();
    let plan = archive.opaque_draw_plan(b"board").unwrap().unwrap();
    let sampler = (route == Route::Host).then(|| {
        hw.borrow_mut()
            .gpu
            .upload_mdl0_sampler(&archive, b"board", b"paint")
            .unwrap()
            .unwrap()
    });
    let materials = [sampler.as_ref().map(|sampler| OpaqueMaterial {
        sampler,
        shading: host_shading(),
        raster: Raster {
            blend: 0x18,
            zmode: 0x1f,
            cull: 0,
            efb_alpha: true,
        },
    })];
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
    let scissor = Rect {
        x: 0,
        y: 0,
        w: 640,
        h: 528,
    };
    let mut fields = Vec::new();
    for (index, xfb) in [0x5000, 0x6000].into_iter().enumerate() {
        let mut prefix = fifo_setup();
        vertex_color(&mut prefix);
        prefix.triangle(
            [[-1.0, -1.0, 0.875], [1.0, -1.0, 0.875], [0.0, 1.0, 0.875]],
            [20, 30, 40, 255],
        );
        prefix.copy(0x4000);
        texture_color(&mut prefix);
        let prefix_len = prefix.place(&mut system, PREFIX);
        let mut target = Fifo::default();
        target.triangle(TARGET_POINTS, [255; 4]);
        let target_len = target.place(&mut system, TARGET);
        system.mem.ram_mut(NOPS, target_len).unwrap().fill(0);
        let mut suffix = Fifo::default();
        suffix.copy(xfb);
        vertex_color(&mut suffix);
        suffix.triangle(
            [
                [-0.25, -0.25, 0.125],
                [0.25, -0.25, 0.125],
                [0.0, 0.25, 0.125],
            ],
            [50, 60, 70, 255],
        );
        suffix.bp(0x47, 0x5100 + index as u32);
        suffix.bp(0x45, 2);
        let suffix_len = suffix.place(&mut system, SUFFIX);

        let mut program = Program::default();
        if index == 0 {
            program.load(4, 0x7fff_ffff);
            program.0.push(0x7c96_03a6); // mtdec r4
            program.store(44, 0xcc00_0002, 0x10); // linked CPU/GPU FIFO
            program.store(36, 0xcc00_300c, FIFO_BASE);
            program.store(36, 0xcc00_3010, FIFO_BASE + 0x1000);
            program.store(36, 0xcc00_3014, FIFO_BASE);
            program.store(36, 0xcc00_3004, hw::INT_PE_TOKEN | hw::INT_PE_FINISH);
            program.store(44, PE_STATUS, 3);
            program.store(44, 0xcc00_2000, 0x0100);
            program.store(44, 0xcc00_2030, 0x1002);
            program.store(44, 0xcc00_2034, 0x1003);
        }
        program.store(36, 0xcc00_201c, xfb);
        program.load(7, PREFIX);
        program.fifo(prefix_len);
        program.load(7, TARGET);
        let sentinel = program.sentinel();
        program.fifo(target_len);
        program.load(7, SUFFIX);
        program.fifo(suffix_len);
        program.finish(&mut system);

        let mut saw_sentinel = false;
        let completed = system
            .run_slice(2_000, |cpu, mem, pc| {
                if pc != sentinel {
                    return true;
                }
                saw_sentinel = true;
                assert_eq!(mem.read_u32(pc), Ok(NOP));
                assert_eq!(cpu.pc, sentinel + 4);
                assert_eq!(cpu.gpr[7], TARGET);
                if route != Route::Fifo {
                    let submit = hw
                        .borrow_mut()
                        .submit_opaque_draws(mem, &plan, &pose, &materials, scissor);
                    if route == Route::Host {
                        submit.unwrap();
                        cpu.gpr[7] = NOPS;
                    } else {
                        assert_eq!(
                            submit,
                            Err(HostPortError::Injection(OpaqueInjectError::Submit(
                                OpaqueSubmitError::MissingMaterial(0)
                            )))
                        );
                    }
                }
                false
            })
            .unwrap();
        assert!(!completed && saw_sentinel);
        system
            .run_field(system.cpu.cycles + 2 * hw::CYCLES_PER_LINE)
            .unwrap();
        let field_number = index as u64 + 1;
        assert_eq!(hw.borrow().retraces, field_number);
        assert_eq!(hw.borrow().pe_finishes, field_number);
        assert_eq!(system.interrupts(), field_number);
        assert_eq!(system.decrementers(), 0);
        assert_eq!(system.mem.read_u32(IRQ_COUNT), Ok(field_number as u32));
        assert_eq!(system.mem.read_u16(0xcc00_100e), Ok(0x5100 + index as u16));
        assert_eq!(hw.borrow().xfb_addr(), xfb);
        assert!(hw.borrow().display_on());
        assert!(!hw.borrow().interrupt_pending());

        hw.borrow_mut().gpu.request_output();
        let output = hw.borrow_mut().gpu.finish_output();
        let [Cmd::Draw(_), Cmd::CopyXfb { addr: 0x4000, .. }, Cmd::Draw(model), Cmd::CopyXfb { addr, .. }, Cmd::Draw(_)] =
            output.cmds.as_slice()
        else {
            panic!("unexpected frame order")
        };
        assert_eq!(*addr, xfb);
        assert_eq!(output.draw_ops, 3);
        let shader = output.shadings[model.shading as usize];
        assert_eq!(shader.0[sh::TEX], 1);
        assert_eq!(output.new_textures.len(), usize::from(index == 0));
        assert!(output.evicted.is_empty());
        fields.push(Field {
            output: output.digest(),
            clock: system.cpu.cycles,
            steps: system.steps,
            irq_count: system.mem.read_u32(IRQ_COUNT).unwrap(),
            fifo_head: system.mem.read_u32(0xcc00_3014).unwrap(),
            xfb,
        });
        hw.borrow_mut().gpu.recycle(output);
    }
    if let Some(sampler) = sampler {
        hw.borrow_mut().gpu.release_mdl0_sampler(sampler);
        let retired = hw.borrow_mut().gpu.take_output();
        assert_eq!(retired.evicted, [1]);
        assert!(retired.cmds.is_empty() && retired.new_textures.is_empty());
    }
    fields
}

#[test]
fn ppc_sentinel_submits_opaque_draws_across_two_real_fields() {
    let fixture = DiscFixture::new();
    let reference = run(&fixture, Route::Fifo, false);
    for threaded in [false, true] {
        for route in [Route::Host, Route::Declined] {
            assert_eq!(
                run(&fixture, route, threaded),
                reference,
                "{route:?}, threaded={threaded}"
            );
        }
    }
}
