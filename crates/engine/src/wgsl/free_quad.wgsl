struct PatchFrame {
    model: mat4x4<f32>,
    origin_step: vec4<f32>,
};

@group(1) @binding(0) var<storage, read> u_patches: array<PatchFrame>;
@group(1) @binding(1) var<storage, read> free_quads: array<vec4<f32>>;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_pos: vec3<f32>,
    @location(1) world_pos: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) color: vec3<f32>,
    @location(4) uv: vec2<f32>,
    @location(5) @interpolate(flat) glow: f32,
    @location(6) @interpolate(flat) holo: f32,
};

@vertex
fn vs_shadow(@builtin(vertex_index) vid: u32, @builtin(instance_index) patch_idx: u32) -> @builtin(position) vec4<f32> {
    let pf = u_patches[patch_idx];
    let base = (vid / 6u) * 5u;
    let corner_lut = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
    let c = corner_lut[vid % 6u];
    let glow = free_quads[base + 3u].w;
    let holo = free_quads[base + 4u].w;
    if (glow < 0.0 || glow >= 1.98 || holo > 0.5) {
        return vec4<f32>(0.0, 0.0, -2.0, 1.0);
    }
    let pos = free_quads[base + c].xyz;
    return u_scene.light_view_proj * (pf.model * vec4<f32>(pos, 1.0));
}

@vertex
fn vs_main(@builtin(vertex_index) vid: u32, @builtin(instance_index) patch_idx: u32) -> VsOut {
    let pf = u_patches[patch_idx];
    let base = (vid / 6u) * 5u;
    let corner_lut = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
    let c = corner_lut[vid % 6u];
    let c0 = free_quads[base + 0u];
    let c1 = free_quads[base + 1u];
    let c2 = free_quads[base + 2u];
    let c3 = free_quads[base + 3u];
    let c4 = free_quads[base + 4u];
    let col = c4.xyz;

    var local_p = c0.xyz;
    if (c == 1u) { local_p = c1.xyz; }
    if (c == 2u) { local_p = c2.xyz; }
    if (c == 3u) { local_p = c3.xyz; }

    let raw_n = vec3<f32>(c0.w, c1.w, c2.w);
    let glow = c3.w;
    let world = pf.model * vec4<f32>(local_p, 1.0);
    let xform_n = (pf.model * vec4<f32>(raw_n, 0.0)).xyz;
    let eff_n = select(xform_n, raw_n, (glow < 0.0 && glow > -1.5) || glow <= -15.5);
    let uv = vec2<f32>(
        select(0.0, 1.0, c == 1u || c == 2u),
        select(0.0, 1.0, c >= 2u),
    );

    let raw_clip = u_scene.view_proj * world;
    var out: VsOut;
    out.clip_pos = reversed_infinite_clip(raw_clip);
    out.local_pos = local_p;
    out.world_pos = world.xyz;
    out.normal = eff_n;
    out.color = col;
    out.uv = uv;
    out.glow = glow;
    out.holo = c4.w;
    return out;
}

fn sdf_median(r: f32, g: f32, b: f32) -> f32 {
    return max(min(r, g), min(max(r, g), b));
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let v_uv = in.uv;
    let v_glow = in.glow;
    let raw_sun = u_scene.sun_dir_shadow.xyz;
    let sun_dir = normalize(select(vec3<f32>(0.0, 1.0, 0.0), raw_sun, dot(raw_sun, raw_sun) > 1e-6));

    if (v_glow <= -15.5) {
        let gid = u32(floor(-v_glow - 16.0 + 0.5));
        let col_i = gid % 16u;
        let row_i = gid / 16u;
        let raw_uv = vec2<f32>(
            (f32(col_i) + v_uv.x) / 16.0,
            (f32(row_i) + (1.0 - v_uv.y)) / 8.0,
        );
        let dx_uv = dpdx(raw_uv);
        let dy_uv = dpdy(raw_uv);
        let c_min = vec2<f32>((f32(col_i) + 0.015) / 16.0, (f32(row_i) + 0.015) / 8.0);
        let c_max = vec2<f32>((f32(col_i) + 0.985) / 16.0, (f32(row_i) + 0.985) / 8.0);
        let dx_cell = length(dx_uv * vec2<f32>(16.0, 8.0));
        let dy_cell = length(dy_uv * vec2<f32>(16.0, 8.0));
        let duv = sqrt(0.5 * (dx_cell * dx_cell + dy_cell * dy_cell));
        const SDF_SPREAD: f32 = 0.12;
        let lod = clamp(log2(max(duv * 4.0, 1.0)), 0.0, 1.5);
        let aa = clamp(duv * (0.18 / SDF_SPREAD), 0.003, 0.15);
        let t0 = textureSampleLevel(t_font_sdf, s_font_sdf, clamp(raw_uv - 0.125 * dx_uv - 0.375 * dy_uv, c_min, c_max), lod);
        let t1 = textureSampleLevel(t_font_sdf, s_font_sdf, clamp(raw_uv + 0.375 * dx_uv - 0.125 * dy_uv, c_min, c_max), lod);
        let t2 = textureSampleLevel(t_font_sdf, s_font_sdf, clamp(raw_uv - 0.375 * dx_uv + 0.125 * dy_uv, c_min, c_max), lod);
        let t3 = textureSampleLevel(t_font_sdf, s_font_sdf, clamp(raw_uv + 0.125 * dx_uv + 0.375 * dy_uv, c_min, c_max), lod);
        let m0 = sdf_median(t0.r, t0.g, t0.b);
        let m1 = sdf_median(t1.r, t1.g, t1.b);
        let m2 = sdf_median(t2.r, t2.g, t2.b);
        let m3 = sdf_median(t3.r, t3.g, t3.b);
        let raw_fill = 0.25 * (
            smoothstep(0.50 - aa, 0.50 + aa, m0)
            + smoothstep(0.50 - aa, 0.50 + aa, m1)
            + smoothstep(0.50 - aa, 0.50 + aa, m2)
            + smoothstep(0.50 - aa, 0.50 + aa, m3)
        );
        let fill_a = pow(clamp(raw_fill, 0.0, 1.0), 0.90);
        let fl = holo_flicker(in.world_pos, in.clip_pos.y);
        let text_mul = select(1.0, mix(1.0, fl.x, 0.45), in.holo > 0.5);
        let ink_rgb = min(in.color * text_mul, vec3<f32>(1.0));
        let halo = clamp(in.normal.x, 0.0, 1.0);
        if (halo > 0.01) {
            let outline_a = 0.25 * (
                smoothstep(0.41 - aa, 0.41 + aa, t0.a)
                + smoothstep(0.41 - aa, 0.41 + aa, t1.a)
                + smoothstep(0.41 - aa, 0.41 + aa, t2.a)
                + smoothstep(0.41 - aa, 0.41 + aa, t3.a)
            );
            let halo_a = outline_a * (0.68 * halo);
            let out_a = fill_a + halo_a * (1.0 - fill_a);
            if (out_a < 0.01) { discard; }
            let out_rgb = (ink_rgb * fill_a + vec3<f32>(0.01, 0.02, 0.04) * (halo_a * (1.0 - fill_a))) / out_a;
            return vec4<f32>(out_rgb, out_a);
        }
        if (fill_a < 0.01) { discard; }
        return vec4<f32>(ink_rgb, fill_a);
    }
    if (v_glow < -7.5) {
        let base_a = clamp(-v_glow - 8.0, 0.01, 0.85);
        if (in.holo > 0.5) {
            let fl = holo_flicker(in.world_pos, in.clip_pos.y);
            return vec4<f32>(min(in.color * fl.x, vec3<f32>(1.0)), clamp(base_a * fl.y, 0.01, 0.72));
        }
        return vec4<f32>(min(in.color, vec3<f32>(1.0)), base_a);
    }
    if (v_glow < -5.5) {
        let p = v_uv * 2.0 - 1.0;
        let r2 = dot(p, p);
        if (r2 >= 1.0) { discard; }
        let soft = 1.0 - r2;
        let alpha = clamp(-v_glow - 6.0, 0.02, 0.85) * soft * soft;
        if (alpha < 0.005) { discard; }
        return vec4<f32>(in.color, alpha);
    }
    if (v_glow < -3.5) {
        let p = v_uv * 2.0 - 1.0;
        let r = length(p);
        if (r >= 0.92) { discard; }
        let soft = 1.0 - (r / 0.92) * (r / 0.92);
        let alpha = clamp(-v_glow - 4.0, 0.01, 0.92) * soft * soft;
        if (alpha < 0.004) { discard; }
        return vec4<f32>(in.color, alpha);
    }
    if (v_glow < -1.5) {
        let base_alpha = clamp(-v_glow - 2.0, 0.0, 1.0);
        let axial = clamp(1.0 - 0.72 * v_uv.y * v_uv.y, 0.08, 1.0);
        let mach = 0.88 + 0.12 * cos(v_uv.y * 12.56637);
        let hot = min(in.color * (1.10 + 0.22 * (1.0 - v_uv.y)) * mach, vec3<f32>(1.0));
        return vec4<f32>(hot, clamp(base_alpha * axial, 0.03, 0.90));
    }
    if (v_glow < 0.0) {
        let ramp = clamp((length(in.local_pos.xy) - in.normal.x) / max(in.normal.y, 0.0001), 0.0, 1.0);
        let alpha = clamp(-v_glow * mix(in.normal.z, 1.0, ramp), 0.0, 1.0);
        return vec4<f32>(in.color, alpha);
    }
    if (v_glow >= 1.98) {
        let cam_dist = distance(in.world_pos, u_scene.cam_pos_lights.xyz);
        let dist_fade = clamp((42.0 - cam_dist) * 0.15, 0.0, 1.0);
        if (dist_fade <= 0.01) { discard; }
        let seed = max(v_glow - 2.0, 0.0);
        let x = v_uv.x * 9.0 + seed;
        let cell = floor(x);
        let lu = x - cell;
        let h_hash = fract((cell * 0.618034 + seed * 0.381966) * 17.31);
        let max_h = (0.60 + 0.38 * h_hash) * dist_fade;
        if (v_uv.y > max_h) { discard; }
        let t = clamp(v_uv.y / max_h, 0.0, 1.0);
        let center = 0.5 + t * t * 0.44 * (h_hash - 0.5);
        let half_w = max(0.42 * (1.0 - t * (0.65 + 0.35 * t)), 0.04);
        if (abs(lu - center) > half_w) { discard; }
        let ridge = 1.0 - abs(lu - center) / half_w * 0.25;
        let sun_beam = clamp(length(raw_sun), 0.25, 1.0);
        let diff = abs(dot(normalize(in.normal), sun_dir)) * (0.45 * sun_beam) + 0.48;
        let blade = in.color * vec3<f32>(0.75 + 0.42 * t, 0.84 + 0.34 * t, 0.70 + 0.18 * t) * ridge * diff;
        return vec4<f32>(min(blade, vec3<f32>(1.0)), 1.0);
    }

    let norm = normalize(select(vec3<f32>(0.0, 1.0, 0.0), in.normal, dot(in.normal, in.normal) > 1e-6));
    let sun_beam = clamp(length(raw_sun), 0.25, 1.0);
    let ndotl = max(dot(norm, sun_dir), 0.0);
    let sh = sample_sun_shadow(in.world_pos, norm);
    let pt_acc = evaluate_point_lights(in.world_pos, norm);
    let rad = sample_radiance_field(in.world_pos, norm, pt_acc);
    let sky_vis = rad.a;
    let sun_gate = smoothstep(0.0, 0.12, sky_vis);
    let beam = evaluate_helmet_beam(in.world_pos, norm);
    let visor = u_scene.visor_exposure;
    let hdr = linearize_albedo(in.color) * (vec3<f32>(visor.z * sky_vis) + vec3<f32>(visor.y * sun_beam * ndotl * sh * sun_gate) + rad.rgb * visor.w + beam);
    let lit = agx_tonemap(hdr * visor.x);
    let glow_mix = select(0.0, clamp(v_glow, 0.0, 1.0), v_glow >= 0.05);
    let holo_gain = select(1.0, holo_flicker(in.world_pos, in.clip_pos.y).x, in.holo > 0.5);
    let radiant = min(in.color * (1.15 * holo_gain), vec3<f32>(1.0));
    return vec4<f32>(mix(lit, radiant, glow_mix), 1.0);
}
