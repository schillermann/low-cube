struct PatchFrame {
    model: mat4x4<f32>,
    origin_step: vec4<f32>,
};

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

fn decode_quad_vertex(
    vid: u32,
    origin_step: vec4<f32>,
    out_norm: ptr<function, vec3<f32>>,
    out_uv: ptr<function, vec2<f32>>,
    out_col: ptr<function, vec3<f32>>,
    out_ao_tag: ptr<function, u32>,
) -> vec3<f32> {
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
    let hdr = linearize_albedo(albedo) * (amb + direct + rad.rgb * visor.w + beam);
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
