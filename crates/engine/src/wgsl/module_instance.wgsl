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

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let norm = normalize(in.world_norm);
    let raw_sun = u_scene.sun_dir_shadow.xyz;
    let sun_beam = clamp(length(raw_sun), 0.25, 1.0);
    let sun_dir = normalize(select(vec3<f32>(0.0, 1.0, 0.0), raw_sun, dot(raw_sun, raw_sun) > 1e-6));
    let ndotl = max(dot(norm, sun_dir), 0.0);
    let sh = sample_sun_shadow(in.world_pos, norm);
    let pt_acc = evaluate_point_lights(in.world_pos, norm);
    let rad = sample_radiance_field(in.world_pos, norm, pt_acc);
    let sky_vis = rad.a;
    let sun_gate = smoothstep(0.0, 0.12, sky_vis);
    let beam = evaluate_helmet_beam(in.world_pos, norm);
    let visor = u_scene.visor_exposure;
    let col = in.color_glow.xyz;
    let glow = in.color_glow.w;
    let hdr = linearize_albedo(col) * (vec3<f32>(visor.z * sky_vis) + vec3<f32>(visor.y * sun_beam * ndotl * sh * sun_gate) + rad.rgb * visor.w + beam);
    let lit = agx_tonemap(hdr * visor.x);
    let radiant = min(col * 1.16, vec3<f32>(1.0));
    return vec4<f32>(mix(lit, radiant, clamp(glow, 0.0, 1.0)), 1.0);
}
