//! The WGSL shaders as HLSL (naga), compiled to DXBC by the system's
//! `d3dcompiler_47.dll`.
//!
//! Direct3D differs from Vulkan in ways the WGSL is adapted for, as text,
//! before naga sees it:
//! - Clip space: y points up, so the vertex stage negates y (the CPU puts
//!   vertices in Vulkan's clip space). Window coordinates, winding and
//!   depth are then the same.
//! - `SV_InstanceID` starts at 0 whatever the draw's first instance, so the
//!   draw index comes from a per-instance vertex attribute (location 11, a
//!   buffer holding 0, 1, 2...) that does follow the first instance.
//! - Logic ops work on integer formats only: logic-op draws write the
//!   colour as integers (`fs_logic`) through the EFB's UINT view.
//! - Direct3D 11 (shader model 5.0) cannot index an array of textures with
//!   a value computed in the shader: each draw's eight textures and
//!   samplers are bound to slots 0..7 of their own ([`Api::D3d11`]).

use std::collections::BTreeMap;

use naga::back::hlsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use render::{Api, Res};

/// Compiled shader bytecode.
pub type Blob = Vec<u8>;

/// The ubershader's vertex and fragment stages.
pub struct Ubershader {
    pub vs: Blob,
    pub vs_pulled: Blob,
    pub fs: Blob,
    pub fs_early: Blob,
    pub fs_forced: Blob,
    /// For logic-op draws: the colour as integers (0..255), into the
    /// EFB's UINT view, where Direct3D has logic ops.
    pub fs_logic: Blob,
    pub fs_logic_forced: Blob,
}

/// The fragment stage for logic-op draws (`Ubershader::fs_logic`).
const FS_LOGIC: &str = "
struct FOutLogic {
    @location(0) color: vec4<u32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fs_logic(i: VOut) -> FOutLogic {
    let s = shade(i);
    var o: FOutLogic;
    o.color = vec4<u32>(round(clamp(s.color, vec4<f32>(0.0), vec4<f32>(1.0)) * 255.0));
    o.depth = s.depth;
    return o;
}

struct FOutLogicRaster {
    @location(0) color: vec4<u32>,
}

@fragment
fn fs_logic_raster(i: VOut) -> FOutLogicRaster {
    var o: FOutLogicRaster;
    o.color = vec4<u32>(round(clamp(shade(i).color, vec4<f32>(0.0), vec4<f32>(1.0)) * 255.0));
    return o;
}
";

const FS_SHADER_LOGIC: &str = r#"
@group(3) @binding(0) var logic_snapshot: texture_2d<f32>;

fn shader_logic_color(i: VOut, color: vec4<f32>) -> vec4<f32> {
    let dst = textureLoad(logic_snapshot, vec2<i32>(i.pos.xy), 0);
    return gx_logic_color(color, dst, word(LOGIC_BLEND) >> 12u);
}

@fragment
fn fs_shader_logic(i: VOut) -> FOne {
    let s = shade(i);
    return FOne(shader_logic_color(i, s.color), s.depth);
}

@fragment
fn fs_shader_logic_raster(i: VOut) -> FOneEarly {
    return FOneEarly(shader_logic_color(i, shade(i).color));
}
"#;

/// The texture and sampler declarations of `shader.wgsl` and its
/// `sample`, replaced for Direct3D 11.
const D3D11_TEXTURES: &str = "
@group(0) @binding(1) var tex0: texture_2d<f32>;
@group(0) @binding(2) var tex1: texture_2d<f32>;
@group(0) @binding(6) var tex2: texture_2d<f32>;
@group(0) @binding(7) var tex3: texture_2d<f32>;
@group(0) @binding(8) var tex4: texture_2d<f32>;
@group(0) @binding(9) var tex5: texture_2d<f32>;
@group(0) @binding(10) var tex6: texture_2d<f32>;
@group(0) @binding(11) var tex7: texture_2d<f32>;
@group(1) @binding(0) var smp0: sampler;
@group(1) @binding(1) var smp1: sampler;
@group(1) @binding(2) var smp2: sampler;
@group(1) @binding(3) var smp3: sampler;
@group(1) @binding(4) var smp4: sampler;
@group(1) @binding(5) var smp5: sampler;
@group(1) @binding(6) var smp6: sampler;
@group(1) @binding(7) var smp7: sampler;
";

const D3D11_SAMPLE: &str =
    "fn sample(m: u32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    if (word(TEX + m) == NONE) {
        return vec4<f32>(1.0);
    }
    switch m {
        case 0u: { return textureSampleGrad(tex0, smp0, uv, dx, dy); }
        case 1u: { return textureSampleGrad(tex1, smp1, uv, dx, dy); }
        case 2u: { return textureSampleGrad(tex2, smp2, uv, dx, dy); }
        case 3u: { return textureSampleGrad(tex3, smp3, uv, dx, dy); }
        case 4u: { return textureSampleGrad(tex4, smp4, uv, dx, dy); }
        case 5u: { return textureSampleGrad(tex5, smp5, uv, dx, dy); }
        case 6u: { return textureSampleGrad(tex6, smp6, uv, dx, dy); }
        default: { return textureSampleGrad(tex7, smp7, uv, dx, dy); }
    }
}
";

const D3D11_TEXTURE_LEVELS: &str = r#"    switch slot {
        case 0u: { return textureNumLevels(tex0); }
        case 1u: { return textureNumLevels(tex1); }
        case 2u: { return textureNumLevels(tex2); }
        case 3u: { return textureNumLevels(tex3); }
        case 4u: { return textureNumLevels(tex4); }
        case 5u: { return textureNumLevels(tex5); }
        case 6u: { return textureNumLevels(tex6); }
        default: { return textureNumLevels(tex7); }
    }"#;

const D3D11_TEXEL_LOAD: &str = r#"    var texel: vec4<f32>;
    switch slot {
        case 0u: { texel = textureLoad(tex0, coord, level); }
        case 1u: { texel = textureLoad(tex1, coord, level); }
        case 2u: { texel = textureLoad(tex2, coord, level); }
        case 3u: { texel = textureLoad(tex3, coord, level); }
        case 4u: { texel = textureLoad(tex4, coord, level); }
        case 5u: { texel = textureLoad(tex5, coord, level); }
        case 6u: { texel = textureLoad(tex6, coord, level); }
        default: { texel = textureLoad(tex7, coord, level); }
    }
    return vec4<u32>(round(texel * 255.0));"#;

fn replace_once(s: &str, from: &str, to: &str) -> Res<String> {
    if s.matches(from).count() != 1 {
        return Err(format!(
            "shader.wgsl: expected one `{}`",
            from.lines().next().unwrap_or(from)
        )
        .into());
    }
    Ok(s.replacen(from, to, 1))
}

fn adapt_vertex(s: &str) -> Res<String> {
    // Line ends as checked out (CRLF on Windows) made plain.
    let s = replace_once(
        &s.replace('\r', ""),
        "@builtin(instance_index) inst: u32",
        "@location(11) inst: u32",
    )?;
    replace_once(
        &s,
        "    o.draw = inst;\n    return o;",
        "    o.draw = inst;\n    o.pos.y = -o.pos.y;\n    return o;",
    )
}

/// The GX shaders adapted for Direct3D (see the module's documentation).
pub fn ubershader_wgsl(api: Api) -> Res<String> {
    let mut s = adapt_vertex(render::UBERSHADER)?;
    if api == Api::D3d11 {
        s = replace_once(&s, "enable wgpu_binding_array;\n", "")?;
        s = replace_once(
            &s,
            "@group(0) @binding(1) var textures: binding_array<texture_2d<f32>, 4096>;\n@group(0) @binding(2) var samplers: binding_array<sampler, 256>;\n",
            D3D11_TEXTURES,
        )?;
        let start = s.find("fn sample(").ok_or("shader.wgsl: no `fn sample`")?;
        let end = start
            + s[start..]
                .find("\n}\n")
                .ok_or("shader.wgsl: `fn sample` has no end")?
            + 3;
        s.replace_range(start..end, D3D11_SAMPLE);
        s = replace_once(
            &s,
            "    return textureNumLevels(textures[slot]);",
            D3D11_TEXTURE_LEVELS,
        )?;
        s = replace_once(
            &s,
            "    return vec4<u32>(round(textureLoad(textures[slot], coord, level) * 255.0));",
            D3D11_TEXEL_LOAD,
        )?;
    }
    s.push_str(FS_LOGIC);
    s.push_str(&format!(
        "\nconst LOGIC_BLEND: u32 = {}u;\n{FS_SHADER_LOGIC}",
        gx::sh::BLEND
    ));
    // D3D11's texture bindings already occupy group 0 slots 6..10.
    s.push_str(&adapt_vertex(
        &render::PULLED.replace("@group(0)", "@group(2)"),
    )?);
    Ok(s)
}

fn target(space: u8, register: u32) -> hlsl::BindTarget {
    hlsl::BindTarget {
        space,
        register,
        binding_array_size: None,
        dynamic_storage_buffer_offsets_index: None,
        restrict_indexing: false,
    }
}

fn binding(group: u32, binding: u32) -> naga::ResourceBinding {
    naga::ResourceBinding { group, binding }
}

/// First of the five vertex-pulling shader resource registers.
pub(crate) const PULL_REGISTER: u32 = 13;
pub(crate) const LOGIC_REGISTER: u32 = PULL_REGISTER + 5;

/// Where each WGSL binding goes. Direct3D 12 (root signature in `d3d12`):
/// - t0: draw states; t1..t3: frame interpolation's buffers (root SRVs);
/// - t0 space1: the textures (a table of 4096);
/// - s0: the sampler heap naga indexes through t4 (the sampler index
///   buffer, 0..255 in order: the frame's samplers start the table);
/// - b0: the vertex stage's immediates.
///
/// Direct3D 11: t0 draw states, t1..t3 interpolation, t4..t11 the draw's
/// textures, s0..s7 its samplers, b0 the immediates; the copy pass's EFB
/// at t0/t1 and its parameters at b0.
fn options(api: Api, kind: Kind) -> hlsl::Options {
    let mut map = BTreeMap::new();
    if kind == Kind::Copy {
        map.insert(binding(0, 0), target(0, 0));
        map.insert(binding(0, 1), target(0, 1));
        return hlsl::Options {
            shader_model: if api == Api::D3d12 {
                hlsl::ShaderModel::V5_1
            } else {
                hlsl::ShaderModel::V5_0
            },
            binding_map: map,
            immediates_target: Some(target(0, 0)),
            ..Default::default()
        };
    }
    map.insert(binding(0, 0), target(0, 0));
    map.insert(binding(0, 3), target(0, 1));
    map.insert(binding(0, 4), target(0, 2));
    map.insert(binding(0, 5), target(0, 3));
    for i in 0..5 {
        map.insert(binding(2, 6 + i), target(0, PULL_REGISTER + i));
    }
    map.insert(binding(3, 0), target(0, LOGIC_REGISTER));
    let mut samplers = BTreeMap::new();
    match api {
        Api::D3d12 => {
            map.insert(
                binding(0, 1),
                hlsl::BindTarget {
                    binding_array_size: Some(4096),
                    ..target(1, 0)
                },
            );
            // Samplers: the register is the index into the index buffer.
            map.insert(
                binding(0, 2),
                hlsl::BindTarget {
                    binding_array_size: Some(256),
                    ..target(0, 0)
                },
            );
            samplers.insert(hlsl::SamplerIndexBufferKey { group: 0 }, target(0, 4));
        }
        _ => {
            for (i, b) in [1, 2, 6, 7, 8, 9, 10, 11].into_iter().enumerate() {
                map.insert(binding(0, b), target(0, 4 + i as u32));
                map.insert(binding(1, i as u32), target(0, i as u32));
            }
            samplers.insert(hlsl::SamplerIndexBufferKey { group: 1 }, target(0, 12));
        }
    }
    hlsl::Options {
        shader_model: if api == Api::D3d12 {
            hlsl::ShaderModel::V5_1
        } else {
            hlsl::ShaderModel::V5_0
        },
        binding_map: map,
        fake_missing_bindings: false,
        immediates_target: Some(target(0, 0)),
        sampler_buffer_binding_map: samplers,
        ..Default::default()
    }
}

/// Which WGSL source: the ubershader or the copy pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Uber,
    Copy,
}

/// HLSL for every entry point of `source`.
pub fn hlsl(source: &str, api: Api, kind: Kind) -> Res<String> {
    let module = naga::front::wgsl::parse_str(source).map_err(|e| e.emit_to_string(source))?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|e| e.emit_to_string(source))?;
    let mut out = String::new();
    let opts = options(api, kind);
    let pipeline = hlsl::PipelineOptions { entry_point: None };
    hlsl::Writer::new(&mut out, &opts, &pipeline)
        .write(&module, &info, None)
        .map_err(|e| format!("HLSL: {e}"))?;
    if api == Api::D3d11 {
        out = shader_model_5_0(&out);
    }
    Ok(out)
}

/// naga emits the no-depth-output entry but does not lower forced depth
/// testing to HLSL. Require its exact declaration before adding the attribute.
pub fn force_early_depth(source: &str, output: &str, entry: &str) -> Res<String> {
    let declaration = format!("\n{output} {entry}(");
    if source.matches(&declaration).count() != 1 {
        return Err(format!("HLSL: expected one fragment declaration for {entry}").into());
    }
    Ok(source.replacen(
        &declaration,
        &format!("\n[earlydepthstencil]{declaration}"),
        1,
    ))
}

/// naga writes for Direct3D 12: shader model 5.1's `ConstantBuffer<T>`, and
/// samplers taken from a heap through an index buffer. Shader model 5.0
/// gets `cbuffer`s and each sampler at a register of its own.
fn shader_model_5_0(hlsl: &str) -> String {
    let mut out = String::with_capacity(hlsl.len());
    for line in hlsl.lines() {
        let t = line.trim_start();
        if t.starts_with("SamplerState nagaSamplerHeap")
            || t.starts_with("SamplerComparisonState nagaComparisonSamplerHeap")
            || (t.starts_with("StructuredBuffer<uint> nagaGroup")
                && t.contains("SamplerIndexArray"))
        {
            continue;
        }
        // static const SamplerState smp0_ = nagaSamplerHeap[nagaGroup1SamplerIndexArray[0]];
        if let Some(rest) = t.strip_prefix("static const SamplerState ") {
            if let (Some((name, _)), Some(i)) = (
                rest.split_once(" = "),
                rest.rsplit_once('[').and_then(|(_, i)| i.split(']').next()),
            ) {
                out.push_str(&format!("SamplerState {name} : register(s{i});\n"));
                continue;
            }
        }
        // ConstantBuffer<Interp> interp: register(b0);
        if let Some(rest) = t.strip_prefix("ConstantBuffer<") {
            if let Some((ty, rest)) = rest.split_once('>') {
                if let Some((name, reg)) = rest.split_once(':') {
                    out.push_str(&format!(
                        "cbuffer {ty}_block : {} {{ {ty} {}; }}\n",
                        reg.trim().trim_end_matches(';'),
                        name.trim()
                    ));
                    continue;
                }
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_hlsl() {
        for api in [Api::D3d12, Api::D3d11] {
            let wgsl = ubershader_wgsl(api).unwrap();
            let text = hlsl(&wgsl, api, Kind::Uber).unwrap_or_else(|e| panic!("{e}"));
            for (output, entry) in [
                ("FOutEarly", "fs_early"),
                ("FOutLogicRaster", "fs_logic_raster"),
            ] {
                let forced = force_early_depth(&text, output, entry).unwrap();
                assert_eq!(forced.matches("[earlydepthstencil]").count(), 1);
            }
            if let Some(dir) = std::env::var_os("NSMBW_HLSL_DUMP") {
                std::fs::write(
                    std::path::Path::new(&dir).join(format!("{api:?}.hlsl")),
                    &text,
                )
                .unwrap();
                std::fs::write(
                    std::path::Path::new(&dir).join(format!("copy-{api:?}.hlsl")),
                    hlsl(render::COPY, api, Kind::Copy).unwrap(),
                )
                .unwrap();
            }
        }
    }
}
