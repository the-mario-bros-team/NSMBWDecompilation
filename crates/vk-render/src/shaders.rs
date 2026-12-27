//! WGSL to SPIR-V with `naga` (pure Rust, no Vulkan SDK needed).

use naga::back::spv;
use naga::valid::{Capabilities, ValidationFlags, Validator};

use render::{COPY, PULLED, UBERSHADER};

// Naga decorates some local struct and array layouts. Vulkan allows explicit
// layout on Function and Private types through SPIR-V 1.4.
pub const MODERN_SPIRV: (u8, u8) = (1, 4);

/// Compiles one entry point for the requested SPIR-V version.
fn entry(module: &naga::Module, info: &naga::valid::ModuleInfo, stage: naga::ShaderStage, name: &str, spirv: (u8, u8)) -> Result<Vec<u32>, String> {
    let mut opts = spv::Options { lang_version: spirv, ..Default::default() };
    // The CPU already outputs Vulkan clip space; don't flip y.
    opts.flags.remove(spv::WriterFlags::ADJUST_COORDINATE_SPACE);
    let pipeline = spv::PipelineOptions { shader_stage: stage, entry_point: name.to_string() };
    spv::write_vec(module, info, &opts, Some(&pipeline)).map_err(|e| format!("{name}: {e}"))
}

fn parse(source: &str, draw_fragments: bool) -> Result<(naga::Module, naga::valid::ModuleInfo), String> {
    let mut module = naga::front::wgsl::parse_str(source).map_err(|e| e.emit_to_string(source))?;
    if draw_fragments {
        let logic = source.contains("fn fs_logic_early(").then_some(LOGIC);
        for [_, raster_depth, forced] in [DUAL_SOURCE, ONE, ONE_BLEND].into_iter().chain(logic) {
            let mut ep = module.entry_points.iter().find(|ep| ep.name == raster_depth).ok_or_else(|| format!("missing fragment entry point {raster_depth}"))?.clone();
            ep.name = forced.into();
            ep.early_depth_test = Some(naga::EarlyDepthTest::Force);
            module.entry_points.push(ep);
        }
    }
    let info = Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&module).map_err(|e| e.emit_to_string(source))?;
    Ok((module, info))
}

/// (vertex, fragment) SPIR-V for one WGSL source with entry points `vs` and `fs`.
fn compile(source: &str, spirv: (u8, u8)) -> Result<(Vec<u32>, Vec<u32>), String> {
    let (module, info) = parse(source, false)?;
    Ok((entry(&module, &info, naga::ShaderStage::Vertex, "vs", spirv)?, entry(&module, &info, naga::ShaderStage::Fragment, "fs", spirv)?))
}

/// Dual-source entry points, in order: depth export, raster depth, and
/// raster depth tested and written before the shader runs.
pub const DUAL_SOURCE: [&str; 3] = ["fs", "fs_early", "fs_forced"];
/// One output, the EFB's colour, in the same depth order.
pub const ONE: [&str; 3] = ["fs_one", "fs_one_early", "fs_one_forced"];
/// One output, the blending alpha in place of the EFB's.
pub const ONE_BLEND: [&str; 3] = ["fs_one_blend", "fs_one_early_blend", "fs_one_blend_forced"];
/// Shader logic ops, using the color attachment's contents before the triangle.
pub const LOGIC: [&str; 3] = ["fs_logic", "fs_logic_early", "fs_logic_forced"];

const LOGIC_WGSL: &str = r#"
fn logic_color(pos: vec2<f32>, color: vec4<f32>) -> vec4<f32> {
    let dst = textureLoad(textures[LOGIC_TEXTURE_SLOT], vec2<i32>(pos), 0);
    let s = vec4<u32>(round(clamp(color, vec4<f32>(0.0), vec4<f32>(1.0)) * 255.0));
    let d = vec4<u32>(round(dst * 255.0));
    let op = word(LOGIC_BLEND) >> 12u;
    let zero = vec4<u32>(0u);
    let bits = select(zero, s & d, (op & 1u) != 0u)
        | select(zero, s & ~d, (op & 2u) != 0u)
        | select(zero, ~s & d, (op & 4u) != 0u)
        | select(zero, ~s & ~d, (op & 8u) != 0u);
    return vec4<f32>(bits & vec4<u32>(255u)) / 255.0;
}

@fragment
fn fs_logic(i: VOut) -> FOne {
    let s = shade(i);
    return FOne(logic_color(i.pos.xy, s.color), s.depth);
}

@fragment
fn fs_logic_early(i: VOut) -> FOneEarly {
    return FOneEarly(logic_color(i.pos.xy, shade(i).color));
}
"#;

/// SPIR-V for the ubershader's vertex stage and the fragment entry points
/// `names` (each a module of its own).
pub fn ubershader(names: &[&str], spirv: (u8, u8)) -> Result<(Vec<u32>, Vec<Vec<u32>>), String> {
    let source = if names.iter().any(|n| LOGIC.contains(n)) {
        format!("{UBERSHADER}\nconst LOGIC_TEXTURE_SLOT: u32 = {}u;\nconst LOGIC_BLEND: u32 = {}u;\n{LOGIC_WGSL}", crate::LOGIC_TEXTURE_SLOT, gx::sh::BLEND)
    } else {
        UBERSHADER.to_owned()
    };
    let (module, info) = parse(&source, true)?;
    let vs = entry(&module, &info, naga::ShaderStage::Vertex, "vs", spirv)?;
    let fs = names.iter().map(|n| entry(&module, &info, naga::ShaderStage::Fragment, n, spirv)).collect::<Result<_, _>>()?;
    Ok((vs, fs))
}

/// The vertex stage for draws whose vertices the GPU decodes and transforms:
/// `vs_pulled` (`render::PULLED`, appended to the ubershader).
pub fn pulled_vertex(spirv: (u8, u8)) -> Result<Vec<u32>, String> {
    let (module, info) = parse(&format!("{UBERSHADER}\n{PULLED}"), false)?;
    entry(&module, &info, naga::ShaderStage::Vertex, "vs_pulled", spirv)
}

/// The ubershader's fragment entry point `name` with shading words baked in
/// (`fixed`: index, mask of the bits baked, their value): `word(i)` returns
/// those bits as constants (and reads only the rest), so the driver can
/// unroll the TEV loop and leave out what the draw doesn't use. The
/// arithmetic is the ubershader's, so the pixels are the same.
pub fn specialized(name: &str, fixed: &[(u32, u32, u32)], spirv: (u8, u8)) -> Result<Vec<u32>, String> {
    const BODY: &str = "    return shadings[sidx].w[i >> 2u][i & 3u];";
    let mut cases = String::new();
    for &(i, mask, v) in fixed {
        let v = v & mask;
        if mask == u32::MAX {
            cases += &format!("        case {i}u: {{ return {v}u; }}\n");
        } else {
            cases += &format!("        case {i}u: {{ return (shadings[sidx].w[{}u][{}u] & {}u) | {v}u; }}\n", i >> 2, i & 3, !mask);
        }
    }
    let src = UBERSHADER.replacen(BODY, &format!("    switch i {{\n{cases}        default: {{ return shadings[sidx].w[i >> 2u][i & 3u]; }}\n    }}"), 1);
    if src == UBERSHADER {
        return Err("the ubershader's word() changed".into());
    }
    let (module, info) = parse(&src, true)?;
    entry(&module, &info, naga::ShaderStage::Fragment, name, spirv)
}

/// The EFB copy pass.
pub fn copy(spirv: (u8, u8)) -> Result<(Vec<u32>, Vec<u32>), String> {
    compile(COPY, spirv)
}

#[cfg(test)]
mod tests {
    /// Whether SPIR-V `code` decorates anything with `Index` (dual-source
    /// blending's second output).
    fn has_index_decoration(code: &[u32]) -> bool {
        const OP_DECORATE: u32 = 71;
        const OP_MEMBER_DECORATE: u32 = 72;
        const INDEX: u32 = 32;
        let mut i = 5;
        while i < code.len() {
            let (count, op) = ((code[i] >> 16) as usize, code[i] & 0xFFFF);
            if (op == OP_DECORATE && code.get(i + 2) == Some(&INDEX)) || (op == OP_MEMBER_DECORATE && code.get(i + 3) == Some(&INDEX)) {
                return true;
            }
            i += count.max(1);
        }
        false
    }

    fn has_early_fragment_tests(code: &[u32]) -> bool {
        const OP_EXECUTION_MODE: u32 = 16;
        const EARLY_FRAGMENT_TESTS: u32 = 9;
        let mut i = 5;
        while i < code.len() {
            let (count, op) = ((code[i] >> 16) as usize, code[i] & 0xFFFF);
            if op == OP_EXECUTION_MODE && code.get(i + 2) == Some(&EARLY_FRAGMENT_TESTS) {
                return true;
            }
            i += count.max(1);
        }
        false
    }

    #[test]
    fn shaders_compile() {
        let all: Vec<&str> = super::DUAL_SOURCE.iter().chain(&super::ONE).chain(&super::ONE_BLEND).chain(&super::LOGIC).copied().collect();
        for spirv in [super::MODERN_SPIRV, (1, 3)] {
            let version = u32::from(spirv.0) << 16 | u32::from(spirv.1) << 8;
            let (vs, fs) = super::ubershader(&all, spirv).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(vs[..2], [0x0723_0203, version]);
            for (name, code) in all.iter().zip(&fs) {
                assert_eq!(code[..2], [0x0723_0203, version]);
                // The single-output stages must run on GPUs without dual-source blending.
                assert_eq!(has_index_decoration(code), super::DUAL_SOURCE.contains(name), "{name}");
                assert_eq!(has_early_fragment_tests(code), name.ends_with("_forced"), "{name}");
            }
            let pulled = super::pulled_vertex(spirv).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(pulled[..2], [0x0723_0203, version]);
            let (vs, fs) = super::copy(spirv).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(vs[..2], [0x0723_0203, version]);
            assert_eq!(fs[..2], [0x0723_0203, version]);
        }
    }

    #[test]
    fn specialized_compiles() {
        // Two stages, partly masked words, every fragment entry point.
        let fixed = [(0, u32::MAX, 1 << 10), (1, u32::MAX, 0x0004_8040), (65, 0xFFFF_0000, 0x00E0_0000), (135, 0xFFF0_0000, 0)];
        for spirv in [super::MODERN_SPIRV, (1, 3)] {
            let version = u32::from(spirv.0) << 16 | u32::from(spirv.1) << 8;
            for name in super::DUAL_SOURCE.iter().chain(&super::ONE).chain(&super::ONE_BLEND) {
                let code = super::specialized(name, &fixed, spirv).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_eq!(code[..2], [0x0723_0203, version]);
                assert_eq!(has_early_fragment_tests(&code), name.ends_with("_forced"), "{name}");
            }
        }
    }
}
