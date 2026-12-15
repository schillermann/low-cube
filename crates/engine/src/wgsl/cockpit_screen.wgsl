struct CockpitScreenUniform {
    view_proj: mat4x4<f32>,
    corners: array<vec4<f32>, 4>,
};

@group(0) @binding(0) var<uniform> u_screen: CockpitScreenUniform;
@group(0) @binding(1) var t_screen: texture_2d<f32>;
@group(0) @binding(2) var s_screen: sampler;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    let corner_lut = array<u32, 6>(0u, 1u, 2u, 0u, 2u, 3u);
    let c = corner_lut[vid % 6u];
    let world_pos = u_screen.corners[c].xyz;
    let local_uv = vec2<f32>(
        select(0.0, 1.0, c == 1u || c == 2u),
        select(0.0, 1.0, c >= 2u),
    );
    let raw_clip = u_screen.view_proj * vec4<f32>(world_pos, 1.0);
    let w_row = vec3<f32>(u_screen.view_proj[0][3], u_screen.view_proj[1][3], u_screen.view_proj[2][3]);
    var clip = raw_clip;
    if (dot(w_row, w_row) > 0.25) {
        clip.z = 0.03;
    } else {
        clip.z = clip.w - clip.z;
    }

    var out: VsOut;
    out.clip_pos = clip;
    out.local_uv = local_uv;
    return out;
}

fn rect_border(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, thick: f32) -> f32 {
    let inside = p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y;
    let d = min(min(p.x - lo.x, hi.x - p.x), min(p.y - lo.y, hi.y - p.y));
    return select(0.0, 1.0, inside && d <= thick);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let p = in.local_uv;
    let obsidian = vec3<f32>(0.014, 0.026, 0.054);
    let combat_blue = vec3<f32>(0.08, 0.58, 1.00);
    let tac_cyan = vec3<f32>(0.24, 0.86, 1.00);

    let side_glow = pow(max(0.0, 1.0 - min(p.x, 1.0 - p.x) * 7.5), 2.0) * 0.20;
    var out_col = obsidian + combat_blue * side_glow;

    let cam_lo = vec2<f32>(0.015, 0.024);
    let cam_hi = vec2<f32>(0.985, 0.976);
    let in_cam = p.x >= cam_lo.x && p.x <= cam_hi.x && p.y >= cam_lo.y && p.y <= cam_hi.y;
    let cam_uv = clamp((p - cam_lo) / (cam_hi - cam_lo), vec2<f32>(0.0), vec2<f32>(1.0));
    let raw = textureSampleLevel(t_screen, s_screen, vec2<f32>(cam_uv.x, 1.0 - cam_uv.y), 0.0).rgb;

    if (in_cam) {
        let scan = 0.988 + 0.012 * cos(cam_uv.y * 270.0 * 3.14159265);
        var feed = raw * scan;
        let c = cam_uv - vec2<f32>(0.5, 0.5);
        let d = length(vec2<f32>(c.x * 1.60, c.y));
        let reticle = (abs(c.x) < 0.0014 && d > 0.020 && d < 0.056)
            || (abs(c.y) < 0.0022 && d > 0.020 && d < 0.056)
            || abs(d - 0.042) < 0.0020;
        feed = mix(feed, tac_cyan, select(0.0, 0.45, reticle));
        let edge = min(min(cam_uv.x, 1.0 - cam_uv.x), min(cam_uv.y, 1.0 - cam_uv.y));
        let corner = edge <= 0.008 && max(min(cam_uv.x, 1.0 - cam_uv.x), min(cam_uv.y, 1.0 - cam_uv.y)) < 0.075;
        let rim = select(feed, tac_cyan * 0.72, edge <= 0.0035);
        out_col = select(rim, tac_cyan, corner);
    }

    out_col = mix(out_col, combat_blue * 0.65, rect_border(p, vec2<f32>(0.002, 0.002), vec2<f32>(0.998, 0.998), 0.005));
    return vec4<f32>(out_col, 1.0);
}
