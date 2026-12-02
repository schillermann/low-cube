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

@group(0) @binding(0) var<uniform> u_scene: SceneGlobals;
@group(0) @binding(1) var t_shadow: texture_depth_2d;
@group(0) @binding(2) var s_shadow: sampler_comparison;
@group(0) @binding(3) var t_sky_lut: texture_cube<f32>;
@group(0) @binding(4) var s_sky_lut: sampler;
@group(0) @binding(5) var t_radiance: texture_3d<f32>;
@group(0) @binding(6) var s_radiance: sampler;

struct VertexIn {
    @location(0) pos_glow: vec4<f32>,
    @location(1) norm_pad: vec4<f32>,
    @location(2) color_pad: vec4<f32>,
    @location(3) inst_col0: vec4<f32>,
    @location(4) inst_col1: vec4<f32>,
    @location(5) inst_col2: vec4<f32>,
    @location(6) inst_col3: vec4<f32>,
    @location(7) inst_meta: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_norm: vec3<f32>,
    @location(2) color_glow: vec4<f32>,
};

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
fn vs_shadow(in: VertexIn) -> @builtin(position) vec4<f32> {
    let model = mat4x4<f32>(in.inst_col0, in.inst_col1, in.inst_col2, in.inst_col3);
    let world = model * vec4<f32>(in.pos_glow.xyz, 1.0);
    return u_scene.light_view_proj * world;
}

@vertex
fn vs_main(in: VertexIn) -> VsOut {
    let model = mat4x4<f32>(in.inst_col0, in.inst_col1, in.inst_col2, in.inst_col3);
    let world = model * vec4<f32>(in.pos_glow.xyz, 1.0);
    let n_mat = mat3x3<f32>(in.inst_col0.xyz, in.inst_col1.xyz, in.inst_col2.xyz);
    let raw_clip = u_scene.view_proj * world;
    var out: VsOut;
    out.clip_pos = reversed_infinite_clip(raw_clip);
    out.world_pos = world.xyz;
    out.world_norm = normalize(n_mat * in.norm_pad.xyz);
    out.color_glow = vec4<f32>(in.color_pad.xyz * in.inst_meta.yzw, in.pos_glow.w);
    return out;
}

fn evaluate_helmet_beam(world_pos: vec3<f32>, norm: vec3<f32>) -> vec3<f32> {
    let intensity = u_scene.lamp_dir_intensity.w;
    if (intensity <= 0.001) { return vec3<f32>(0.0); }
    let lamp_pos = u_scene.lamp_origin_range.xyz;
    let range = max(u_scene.lamp_origin_range.w, 0.5);
    let to_lamp = lamp_pos - world_pos;
    let dist_sq = dot(to_lamp, to_lamp);
    if (dist_sq >= range * range || dist_sq < 0.0004) { return vec3<f32>(0.0); }
    let dist = sqrt(dist_sq);
    let l_dir = to_lamp / dist;
    let spot_cos = dot(-l_dir, normalize(u_scene.lamp_dir_intensity.xyz));
    if (spot_cos <= 0.80) { return vec3<f32>(0.0); }
    let ndotl = max(dot(norm, l_dir), 0.0);
    if (ndotl <= 0.001) { return vec3<f32>(0.0); }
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
                if (iv.x >= 0 && iv.y >= 0 && iv.z >= 0 && iv.x < 32 && iv.y < 32 && iv.z < 32) {
                    if (textureLoad(t_radiance, iv, 0).a < 0.002) { beam_shadow = 0.0; break; }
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
    let norm = normalize(in.world_norm);
    let raw_sun = u_scene.sun_dir_shadow.xyz;
    let sun_beam = clamp(length(raw_sun), 0.25, 1.0);
    let sun_dir = normalize(select(vec3<f32>(0.0, 1.0, 0.0), raw_sun, dot(raw_sun, raw_sun) > 1e-6));
    let ndotl = max(dot(norm, sun_dir), 0.0);

    var sh = 1.0;
    if (u_scene.sun_dir_shadow.w > 0.01) {
        let ls = u_scene.light_view_proj * vec4<f32>(in.world_pos + norm * 0.045, 1.0);
        let ndc = ls.xyz / max(ls.w, 0.0001);
        let suv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
        let in_sb = suv.x >= 0.01 && suv.x <= 0.99 && suv.y >= 0.01 && suv.y <= 0.99 && ndc.z >= 0.0 && ndc.z <= 0.995;
        let raw_sh = textureSampleCompareLevel(t_shadow, s_shadow, clamp(suv, vec2<f32>(0.0), vec2<f32>(1.0)), clamp(ndc.z - 0.0010, 0.0, 1.0));
        sh = select(1.0, mix(1.0, raw_sh, u_scene.sun_dir_shadow.w), in_sb);
    }

    let count = min(u32(u_scene.cam_pos_lights.w), 16u);
    var pt_acc = vec3<f32>(0.0);
    for (var i = 0u; i < count; i = i + 1u) {
        let pl = u_scene.point_lights[i];
        let to_l = pl.pos_radius.xyz - in.world_pos;
        let rad = max(pl.pos_radius.w, 0.1);
        let d2 = dot(to_l, to_l);
        if (d2 < rad * rad) {
            let d = sqrt(max(d2, 0.0004));
            let f = clamp(1.0 - d / rad, 0.0, 1.0);
            pt_acc = pt_acc + pl.color_intensity.xyz * (pl.color_intensity.w * f * f * max(dot(norm, to_l / d), 0.15));
        }
    }

    var sky_vis = 1.0;
    var local_pt = pt_acc;
    let inv_span = u_scene.vol_origin_inv.w;
    if (inv_span > 0.0) {
        let uvw = (in.world_pos + norm * 0.25 - u_scene.vol_origin_inv.xyz) * inv_span;
        let d_edge = min(min(uvw.x, 1.0 - uvw.x), min(min(uvw.y, 1.0 - uvw.y), min(uvw.z, 1.0 - uvw.z)));
        if (d_edge > 0.0) {
            let rad_s = textureSampleLevel(t_radiance, s_radiance, clamp(uvw, vec3<f32>(0.015625), vec3<f32>(0.984375)), 0.0);
            let inside = smoothstep(0.0, 0.12, d_edge);
            let sky_raw = clamp((rad_s.a * 255.0 - 1.0) / 254.0, 0.0, 1.0);
            sky_vis = mix(1.0, sky_raw, inside);
            local_pt = mix(pt_acc, rad_s.rgb * 1.4, inside);
        }
    }
    let sun_gate = smoothstep(0.0, 0.12, sky_vis);
    let beam = evaluate_helmet_beam(in.world_pos, norm);
    let visor = u_scene.visor_exposure;
    let col = in.color_glow.xyz;
    let glow = in.color_glow.w;
    let hdr = col * (vec3<f32>(visor.z * sky_vis) + vec3<f32>(visor.y * sun_beam * ndotl * sh * sun_gate) + local_pt * visor.w + beam);
    let lit = agx_tonemap(hdr * visor.x);
    let radiant = min(col * 1.16, vec3<f32>(1.0));
    return vec4<f32>(mix(lit, radiant, clamp(glow, 0.0, 1.0)), 1.0);
}
