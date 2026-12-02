struct PointLight {
    pos_radius: vec4<f32>,
    color_intensity: vec4<f32>,
};

struct SceneGlobals {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    sun_dir_shadow: vec4<f32>,
    cam_pos_lights: vec4<f32>,
    up_axis_haze: vec4<f32>,
    vol_origin_inv: vec4<f32>,
    lamp_origin_range: vec4<f32>,
    lamp_dir_intensity: vec4<f32>,
    visor_exposure: vec4<f32>,
    point_lights: array<PointLight, 16>,
};

struct PatchFrame {
    model: mat4x4<f32>,
    origin_step: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u_scene: SceneGlobals;
@group(0) @binding(1) var t_shadow: texture_depth_2d;
@group(0) @binding(2) var s_shadow: sampler_comparison;
@group(0) @binding(3) var t_sky_lut: texture_cube<f32>;
@group(0) @binding(4) var s_sky_lut: sampler;
@group(0) @binding(5) var t_radiance: texture_3d<f32>;
@group(0) @binding(6) var s_radiance: sampler;

@group(1) @binding(0) var<storage, read> u_patches: array<PatchFrame>;
@group(1) @binding(1) var<storage, read> packed_quads: array<vec2<u32>>;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_norm: vec3<f32>,
    @location(2) base_col: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) @interpolate(flat) ao_tag: u32,
};

fn decode_quad_vertex(vid: u32, origin_step: vec4<f32>, out_norm: ptr<function, vec3<f32>>, out_uv: ptr<function, vec2<f32>>, out_col: ptr<function, vec3<f32>>, out_ao_tag: ptr<function, u32>) -> vec3<f32> {
    let q = packed_quads[vid / 6u];
    let corner_lut = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
    let corner = corner_lut[vid % 6u];
    let cu = select(0.0, 1.0, corner == 1u || corner == 2u);
    let cv = select(0.0, 1.0, corner == 2u || corner == 3u);
    *out_uv = vec2<f32>(cu, cv);

    let qx = f32(q.x & 0xFFu);
    let qy = f32((q.x >> 8u) & 0xFFu);
    let qz = f32((q.x >> 16u) & 0xFFu);
    let n_idx = (q.x >> 24u) & 7u;
    let w_steps = f32(((q.x >> 27u) & 31u) + 1u);
    let h_steps = f32((q.y & 31u) + 1u);
    *out_ao_tag = (q.y >> 5u) & 0x7FFu;

    let rgb = (q.y >> 16u) & 0xFFFFu;
    let r = f32((rgb >> 11u) & 31u) / 31.0;
    let g = f32((rgb >> 5u) & 63u) / 63.0;
    let b = f32(rgb & 31u) / 31.0;
    *out_col = vec3<f32>(r, g, b);

    var au = vec3<f32>(0.0, 1.0, 0.0);
    var av = vec3<f32>(1.0, 0.0, 0.0);
    var n = vec3<f32>(0.0, 0.0, -1.0);
    switch n_idx {
        case 0u: { au = vec3<f32>(0.0, 1.0, 0.0); av = vec3<f32>(0.0, 0.0, 1.0); n = vec3<f32>(1.0, 0.0, 0.0); }
        case 1u: { au = vec3<f32>(0.0, 0.0, 1.0); av = vec3<f32>(0.0, 1.0, 0.0); n = vec3<f32>(-1.0, 0.0, 0.0); }
        case 2u: { au = vec3<f32>(0.0, 0.0, 1.0); av = vec3<f32>(1.0, 0.0, 0.0); n = vec3<f32>(0.0, 1.0, 0.0); }
        case 3u: { au = vec3<f32>(1.0, 0.0, 0.0); av = vec3<f32>(0.0, 0.0, 1.0); n = vec3<f32>(0.0, -1.0, 0.0); }
        case 4u: { au = vec3<f32>(1.0, 0.0, 0.0); av = vec3<f32>(0.0, 1.0, 0.0); n = vec3<f32>(0.0, 0.0, 1.0); }
        default: { au = vec3<f32>(0.0, 1.0, 0.0); av = vec3<f32>(1.0, 0.0, 0.0); n = vec3<f32>(0.0, 0.0, -1.0); }
    }
    *out_norm = n;
    let step = origin_step.w;
    let base_pos = origin_step.xyz + vec3<f32>(qx, qy, qz) * step;
    return base_pos + au * (cu * w_steps * step) + av * (cv * h_steps * step);
}

fn perspective_camera() -> bool {
    let w = vec3<f32>(u_scene.view_proj[0][3], u_scene.view_proj[1][3], u_scene.view_proj[2][3]);
    return dot(w, w) > 0.25;
}

fn reversed_infinite_clip(clip_in: vec4<f32>) -> vec4<f32> {
    var clip = clip_in;
    if (perspective_camera()) {
        clip.z = 0.03;
    } else {
        clip.z = clip.w - clip.z;
    }
    return clip;
}

@vertex
fn vs_shadow(@builtin(vertex_index) vid: u32, @builtin(instance_index) patch_idx: u32) -> @builtin(position) vec4<f32> {
    let pf = u_patches[patch_idx];
    var n = vec3<f32>(0.0);
    var uv = vec2<f32>(0.0);
    var col = vec3<f32>(0.0);
    var ao_tag = 0u;
    let local_pos = decode_quad_vertex(vid, pf.origin_step, &n, &uv, &col, &ao_tag);
    let world = pf.model * vec4<f32>(local_pos, 1.0);
    return u_scene.light_view_proj * world;
}

@vertex
fn vs_main(@builtin(vertex_index) vid: u32, @builtin(instance_index) patch_idx: u32) -> VsOut {
    let pf = u_patches[patch_idx];
    var n = vec3<f32>(0.0);
    var uv = vec2<f32>(0.0);
    var col = vec3<f32>(0.0);
    var ao_tag = 0u;
    let local_pos = decode_quad_vertex(vid, pf.origin_step, &n, &uv, &col, &ao_tag);
    let world = pf.model * vec4<f32>(local_pos, 1.0);
    let world_n = normalize((pf.model * vec4<f32>(n, 0.0)).xyz);

    let raw_clip = u_scene.view_proj * world;
    var out: VsOut;
    out.clip_pos = reversed_infinite_clip(raw_clip);
    out.world_pos = world.xyz;
    out.world_norm = world_n;
    out.base_col = col;
    out.uv = uv;
    out.ao_tag = ao_tag;
    return out;
}

fn ao_level(code: u32) -> f32 {
    return 0.44 + f32(code & 3u) * 0.1866667;
}

fn sample_sun_shadow(world_pos: vec3<f32>, world_norm: vec3<f32>) -> f32 {
    let strength = u_scene.sun_dir_shadow.w;
    if (strength <= 0.01) {
        return 1.0;
    }
    let biased = vec4<f32>(world_pos + world_norm * 0.045, 1.0);
    let ls = u_scene.light_view_proj * biased;
    let ndc = ls.xyz / max(ls.w, 0.0001);
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let in_bounds = uv.x >= 0.01 && uv.x <= 0.99 && uv.y >= 0.01 && uv.y <= 0.99 && ndc.z >= 0.0 && ndc.z <= 0.995;
    let raw = textureSampleCompareLevel(t_shadow, s_shadow, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), clamp(ndc.z - 0.0010, 0.0, 1.0));
    let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let fade = smoothstep(0.01, 0.08, edge) * strength;
    return select(1.0, mix(1.0, raw, fade), in_bounds);
}

fn evaluate_point_lights(world_pos: vec3<f32>, norm: vec3<f32>) -> vec3<f32> {
    let count = min(u32(u_scene.cam_pos_lights.w), 16u);
    var acc = vec3<f32>(0.0);
    for (var i = 0u; i < count; i = i + 1u) {
        let pl = u_scene.point_lights[i];
        let to_l = pl.pos_radius.xyz - world_pos;
        let dist_sq = dot(to_l, to_l);
        let rad = max(pl.pos_radius.w, 0.1);
        if (dist_sq < rad * rad) {
            let dist = sqrt(max(dist_sq, 0.0004));
            let falloff = clamp(1.0 - dist / rad, 0.0, 1.0);
            let ndotl = max(dot(norm, to_l / dist), 0.15);
            acc = acc + pl.color_intensity.xyz * (pl.color_intensity.w * falloff * falloff * ndotl);
        }
    }
    return acc;
}

fn sample_radiance_field(world_pos: vec3<f32>, norm: vec3<f32>, fallback_pt: vec3<f32>) -> vec4<f32> {
    let inv_span = u_scene.vol_origin_inv.w;
    if (inv_span <= 0.0) {
        return vec4<f32>(fallback_pt, 1.0);
    }
    let uvw = (world_pos + norm * 0.25 - u_scene.vol_origin_inv.xyz) * inv_span;
    let d_edge = min(min(uvw.x, 1.0 - uvw.x), min(min(uvw.y, 1.0 - uvw.y), min(uvw.z, 1.0 - uvw.z)));
    if (d_edge <= 0.0) {
        return vec4<f32>(fallback_pt, 1.0);
    }
    let rad = textureSampleLevel(t_radiance, s_radiance, clamp(uvw, vec3<f32>(0.015625), vec3<f32>(0.984375)), 0.0);
    let inside = smoothstep(0.0, 0.12, d_edge);
    let sky_raw = clamp((rad.a * 255.0 - 1.0) / 254.0, 0.0, 1.0);
    return vec4<f32>(mix(fallback_pt, rad.rgb * 1.4, inside), mix(1.0, sky_raw, inside));
}

fn evaluate_helmet_beam(world_pos: vec3<f32>, norm: vec3<f32>) -> vec3<f32> {
    let intensity = u_scene.lamp_dir_intensity.w;
    if (intensity <= 0.001) {
        return vec3<f32>(0.0);
    }
    let lamp_pos = u_scene.lamp_origin_range.xyz;
    let range = max(u_scene.lamp_origin_range.w, 0.5);
    let to_lamp = lamp_pos - world_pos;
    let dist_sq = dot(to_lamp, to_lamp);
    if (dist_sq >= range * range || dist_sq < 0.0004) {
        return vec3<f32>(0.0);
    }
    let dist = sqrt(dist_sq);
    let l_dir = to_lamp / dist;
    let spot_cos = dot(-l_dir, normalize(u_scene.lamp_dir_intensity.xyz));
    let ndotl = max(dot(norm, l_dir), 0.0);
    if (spot_cos <= 0.80 || ndotl <= 0.001) {
        return vec3<f32>(0.0);
    }
    var beam_shadow = 1.0;
    if (u_scene.sun_dir_shadow.w < -0.5) {
        let ls = u_scene.light_view_proj * vec4<f32>(world_pos + norm * 0.04, 1.0);
        if (ls.w > 0.001) {
            let ndc = ls.xyz / ls.w;
            let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
            let in_b = uv.x >= 0.01 && uv.x <= 0.99 && uv.y >= 0.01 && uv.y <= 0.99 && ndc.z >= 0.0 && ndc.z <= 0.998;
            let raw = textureSampleCompareLevel(t_shadow, s_shadow, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)), clamp(ndc.z - 0.0018, 0.0, 1.0));
            beam_shadow = select(1.0, raw, in_b);
        }
    } else {
        let inv_span = u_scene.vol_origin_inv.w;
        if (inv_span > 0.0 && dist > 0.35) {
            let p0 = world_pos + norm * 0.16;
            let ray = lamp_pos - p0;
            let scale = inv_span * 32.0;
            for (var s = 1u; s < 9u; s = s + 1u) {
                let p = p0 + ray * (f32(s) / 9.0);
                let iv = vec3<i32>(floor((p - u_scene.vol_origin_inv.xyz) * scale));
                let in_vol = iv.x >= 0 && iv.y >= 0 && iv.z >= 0 && iv.x < 32 && iv.y < 32 && iv.z < 32;
                if (in_vol && textureLoad(t_radiance, iv, 0).a < 0.002) {
                    beam_shadow = 0.0;
                    break;
                }
            }
        }
    }
    let core = smoothstep(0.93, 0.988, spot_cos);
    let spill = smoothstep(0.80, 0.94, spot_cos) * 0.34;
    let falloff = clamp(1.0 - dist / range, 0.0, 1.0);
    return vec3<f32>(1.0, 0.95, 0.86) * (intensity * (core + spill) * falloff * falloff * ndotl * beam_shadow);
}

fn agx_tonemap(hdr: vec3<f32>) -> vec3<f32> {
    let x = max(hdr, vec3<f32>(0.0));
    let m = mat3x3<f32>(
        vec3<f32>(0.842479, 0.042328, 0.042376),
        vec3<f32>(0.078434, 0.878469, 0.078434),
        vec3<f32>(0.079224, 0.079166, 0.879143),
    );
    let inset = m * x;
    let mapped = (inset * (2.51 * inset + 0.03)) / (inset * (2.43 * inset + 0.59) + 0.14);
    return clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let ao_pack = in.ao_tag & 0xFFu;
    let tag = (in.ao_tag >> 8u) & 7u;
    let ao = mix(
        mix(ao_level(ao_pack), ao_level(ao_pack >> 2u), in.uv.x),
        mix(ao_level(ao_pack >> 6u), ao_level(ao_pack >> 4u), in.uv.x),
        in.uv.y,
    );
    var albedo = in.base_col;
    let norm = normalize(in.world_norm);
    if (tag == 1u) {
        let wp = in.world_pos.xz;
        let w = sin(wp.x * 3.8 + wp.y * 2.7) + cos(wp.x * 2.1 - wp.y * 4.3);
        albedo = clamp(albedo * select(0.92, 1.08, w > 0.15), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    let raw_sun = u_scene.sun_dir_shadow.xyz;
    let sun_beam = clamp(length(raw_sun), 0.25, 1.0);
    let sun_dir = normalize(select(vec3<f32>(0.0, 1.0, 0.0), raw_sun, dot(raw_sun, raw_sun) > 1e-6));
    let ndotl = max(dot(norm, sun_dir), 0.0);
    let shadow = sample_sun_shadow(in.world_pos, norm);
    let shade = 1.0 - sun_beam;
    let raw_pt = evaluate_point_lights(in.world_pos, norm);
    let rad = sample_radiance_field(in.world_pos, norm, raw_pt);
    let sky_vis = rad.a;
    let visor = u_scene.visor_exposure;
    let amb_tint = mix(vec3<f32>(1.0), vec3<f32>(0.76, 0.84, 1.0), shade);
    let amb = amb_tint * (visor.z * ao * sky_vis);
    let sun_gate = smoothstep(0.0, 0.12, sky_vis);
    let direct = vec3<f32>(visor.y * sun_beam * ndotl * shadow * sun_gate);
    let beam = evaluate_helmet_beam(in.world_pos, norm);
    let hdr = albedo * (amb + direct + rad.rgb * visor.w + beam);
    var lit = agx_tonemap(hdr * visor.x);
    let cam_vec = in.world_pos - u_scene.cam_pos_lights.xyz;
    let cam_dist = length(cam_vec);
    let haze_k = u_scene.up_axis_haze.w * smoothstep(55.0, 260.0, cam_dist) * 0.42;
    if (haze_k > 0.004 && tag < 2u) {
        let sky_sample = textureSampleLevel(t_sky_lut, s_sky_lut, cam_vec / max(cam_dist, 0.001), 0.0);
        lit = mix(lit, sky_sample.rgb, haze_k * sky_sample.a);
    }
    if (tag == 3u) {
        return vec4<f32>(min(albedo * 1.16, vec3<f32>(1.0)), 1.0);
    }
    if (tag == 2u) {
        return vec4<f32>(mix(lit, min(albedo * 1.12, vec3<f32>(1.0)), 0.55), 1.0);
    }
    return vec4<f32>(lit, 1.0);
}
