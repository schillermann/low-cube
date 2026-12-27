struct PointLight {
    pos_radius: vec4<f32>,
    color_intensity: vec4<f32>,
    dir_cos: vec4<f32>,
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
    holo_clock: vec4<f32>,
    point_lights: array<PointLight, 16>,
};

@group(0) @binding(0) var<uniform> u_scene: SceneGlobals;
@group(0) @binding(1) var t_shadow: texture_depth_2d;
@group(0) @binding(2) var s_shadow: sampler_comparison;
@group(0) @binding(3) var t_sky_lut: texture_cube<f32>;
@group(0) @binding(4) var s_sky_lut: sampler;
@group(0) @binding(5) var t_radiance: texture_3d<f32>;
@group(0) @binding(6) var s_radiance: sampler;
@group(0) @binding(7) var t_font_sdf: texture_2d<f32>;
@group(0) @binding(8) var s_font_sdf: sampler;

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
    let raw = textureSampleCompareLevel(
        t_shadow,
        s_shadow,
        clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)),
        clamp(ndc.z - 0.0010, 0.0, 1.0),
    );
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
            let light_dir = to_l / dist;
            let cos_outer = pl.dir_cos.w;
            var cone = 1.0;
            if (cos_outer > -0.99) {
                let align = dot(pl.dir_cos.xyz, -light_dir);
                let cos_inner = min(cos_outer + 0.16, 0.995);
                cone = smoothstep(cos_outer, cos_inner, align);
            }
            let falloff = clamp(1.0 - dist / rad, 0.0, 1.0);
            let ndotl = max(dot(norm, light_dir), 0.15);
            acc = acc + pl.color_intensity.xyz * (pl.color_intensity.w * falloff * falloff * ndotl * cone);
        }
    }
    return acc;
}

fn sample_radiance_field(world_pos: vec3<f32>, norm: vec3<f32>, fallback_pt: vec3<f32>) -> vec4<f32> {
    let inv_span = u_scene.vol_origin_inv.w;
    if (inv_span <= 0.0) {
        return vec4<f32>(fallback_pt, 1.0);
    }
    let rel = world_pos + norm * 0.25 - u_scene.vol_origin_inv.xyz;
    let uvw = rel * inv_span;
    let d_edge = min(min(uvw.x, 1.0 - uvw.x), min(min(uvw.y, 1.0 - uvw.y), min(uvw.z, 1.0 - uvw.z)));
    if (d_edge <= 0.0) {
        return vec4<f32>(fallback_pt, 1.0);
    }
    let gp = uvw * 32.0 - vec3<f32>(0.5);
    let b = vec3<i32>(floor(gp));
    let f = fract(gp);
    var acc = vec4<f32>(0.0);
    var w_sum = 0.0;
    for (var i = 0u; i < 8u; i = i + 1u) {
        let o = vec3<i32>(i32(i & 1u), i32((i >> 1u) & 1u), i32((i >> 2u) & 1u));
        let iv = clamp(b + o, vec3<i32>(0), vec3<i32>(31));
        let t = textureLoad(t_radiance, iv, 0);
        if (t.a >= 0.002) {
            let wx = select(1.0 - f.x, f.x, o.x == 1);
            let wy = select(1.0 - f.y, f.y, o.y == 1);
            let wz = select(1.0 - f.z, f.z, o.z == 1);
            let w = wx * wy * wz;
            acc = acc + t * w;
            w_sum = w_sum + w;
        }
    }
    if (w_sum <= 0.0001) {
        let up_p = world_pos + norm * 0.15 + u_scene.up_axis_haze.xyz * 0.45 - u_scene.vol_origin_inv.xyz;
        let up_iv = clamp(vec3<i32>(floor(up_p * (inv_span * 32.0))), vec3<i32>(0), vec3<i32>(31));
        acc = textureLoad(t_radiance, up_iv, 0);
        w_sum = select(0.0, 1.0, acc.a >= 0.002);
    }
    let rad = select(vec4<f32>(fallback_pt / 1.4, 1.0), acc / max(w_sum, 0.0001), w_sum > 0.0001);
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
            let raw = textureSampleCompareLevel(
                t_shadow,
                s_shadow,
                clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)),
                clamp(ndc.z - 0.0018, 0.0, 1.0),
            );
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

fn linearize_albedo(srgb: vec3<f32>) -> vec3<f32> {
    return pow(max(srgb, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn agx_tonemap(hdr: vec3<f32>) -> vec3<f32> {
    let x = max(hdr, vec3<f32>(0.0));
    let m_in = mat3x3<f32>(
        vec3<f32>(0.842479, 0.042328, 0.042376),
        vec3<f32>(0.078434, 0.878469, 0.078434),
        vec3<f32>(0.079224, 0.079166, 0.879143),
    );
    let m_out = mat3x3<f32>(
        vec3<f32>(1.196879, -0.052897, -0.052972),
        vec3<f32>(-0.098021, 1.151903, -0.098043),
        vec3<f32>(-0.099030, -0.098961, 1.151074),
    );
    let inset = m_in * x;
    let mapped = (inset * (2.51 * inset + 0.03)) / (inset * (2.43 * inset + 0.59) + 0.14);
    let lin = clamp(m_out * mapped, vec3<f32>(0.0), vec3<f32>(1.0));
    return pow(lin, vec3<f32>(1.0 / 2.2));
}

fn holo_flicker(world_pos: vec3<f32>, clip_y: f32) -> vec2<f32> {
    if (!perspective_camera()) {
        return vec2<f32>(1.0, 1.0);
    }
    let t = u_scene.holo_clock.x;
    let scan = 0.88 + 0.12 * sin(clip_y * 1.15 - t * 22.0);
    let up_h = dot(world_pos, u_scene.up_axis_haze.xyz);
    let sweep = pow(0.5 + 0.5 * sin(up_h * 14.0 - t * 6.5), 6.0) * 0.22;
    let shimmer = 0.92 + 0.05 * sin(t * 37.0) + 0.03 * sin(t * 73.0 + 1.3);
    let tick = floor(t * 14.0);
    let h = fract(sin(tick * 127.1 + 311.7) * 43758.5453);
    let glitch = select(1.0, 0.62 + 0.18 * fract(h * 19.3), h > 0.91);
    let color_mul = clamp((scan + sweep) * shimmer * glitch, 0.45, 1.28);
    let alpha_mul = clamp(scan * shimmer * glitch, 0.55, 1.15);
    return vec2<f32>(color_mul, alpha_mul);
}
