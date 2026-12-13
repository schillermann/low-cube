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

fn lower_tactical_panel(p: vec2<f32>, cyan: vec3<f32>, blue: vec3<f32>, bg: vec3<f32>) -> vec3<f32> {
    var col = bg;
    if (p.x >= 0.03 && p.x <= 0.33) {
        let lp = vec2<f32>((p.x - 0.03) / 0.30, (p.y - 0.02) / 0.11);
        let cell_x = fract(lp.x * 6.0);
        let cell_y = fract(lp.y * 3.0);
        let block_on = cell_x > 0.14 && cell_x < 0.86 && cell_y > 0.18 && cell_y < 0.82;
        let is_weapon = lp.x < 0.17 && lp.y > 0.35;
        let bar_col = select(cyan * 0.72, vec3<f32>(0.92, 0.24, 0.42), is_weapon);
        col = select(bg, bar_col, block_on);
        col = mix(col, cyan, rect_border(p, vec2<f32>(0.03, 0.02), vec2<f32>(0.33, 0.13), 0.004));
    } else if (p.x >= 0.36 && p.x <= 0.64) {
        let cp = vec2<f32>((p.x - 0.50) / 0.14, (p.y - 0.075) / 0.055);
        let r = length(cp);
        let ring = abs(r - 0.68) < 0.06;
        let axis = abs(cp.x) < 0.035 || (abs(cp.y) < 0.05 && r < 0.85);
        let hull = abs(cp.x) < 0.11 && abs(cp.y) < 0.52;
        col = select(bg, blue * 0.75, hull);
        col = select(col, cyan, ring || axis);
        col = mix(col, cyan, rect_border(p, vec2<f32>(0.36, 0.02), vec2<f32>(0.64, 0.13), 0.004));
    } else if (p.x >= 0.67 && p.x <= 0.97) {
        let rp = vec2<f32>((p.x - 0.82) / 0.15, (p.y - 0.075) / 0.055);
        let r = length(rp);
        let rings = abs(r - 0.35) < 0.05 || abs(r - 0.72) < 0.05;
        let cross = (abs(rp.x) < 0.025 || abs(rp.y) < 0.04) && r < 0.88;
        col = select(bg, cyan * 0.85, rings || cross);
        col = mix(col, cyan, rect_border(p, vec2<f32>(0.67, 0.02), vec2<f32>(0.97, 0.13), 0.004));
    }
    return col;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let p = in.local_uv;
    let obsidian = vec3<f32>(0.016, 0.028, 0.056);
    let combat_blue = vec3<f32>(0.08, 0.58, 1.00);
    let tac_cyan = vec3<f32>(0.22, 0.84, 1.00);

    let side_glow = pow(max(0.0, 1.0 - min(p.x, 1.0 - p.x) * 6.5), 2.0) * 0.22;
    var out_col = obsidian + combat_blue * side_glow;

    let cam_lo = vec2<f32>(0.02, 0.14);
    let cam_hi = vec2<f32>(0.98, 0.96);
    let in_cam = p.x >= cam_lo.x && p.x <= cam_hi.x && p.y >= cam_lo.y && p.y <= cam_hi.y;
    let cam_uv = clamp((p - cam_lo) / (cam_hi - cam_lo), vec2<f32>(0.0), vec2<f32>(1.0));
    let raw = textureSampleLevel(t_screen, s_screen, vec2<f32>(cam_uv.x, 1.0 - cam_uv.y), 0.0).rgb;

    if (in_cam) {
        let scan = 0.985 + 0.015 * cos(cam_uv.y * 270.0 * 3.14159265);
        var feed = raw * scan;
        let c = cam_uv - vec2<f32>(0.5, 0.5);
        let d = length(vec2<f32>(c.x * 1.78, c.y));
        let reticle = (abs(c.x) < 0.0016 && d > 0.022 && d < 0.065)
            || (abs(c.y) < 0.0028 && d > 0.022 && d < 0.065)
            || abs(d - 0.048) < 0.0024;
        feed = mix(feed, tac_cyan, select(0.0, 0.55, reticle));
        let edge = min(min(cam_uv.x, 1.0 - cam_uv.x), min(cam_uv.y, 1.0 - cam_uv.y));
        let corner = edge <= 0.008 && max(min(cam_uv.x, 1.0 - cam_uv.x), min(cam_uv.y, 1.0 - cam_uv.y)) < 0.08;
        let rim = select(feed, tac_cyan * 0.75, edge <= 0.004);
        out_col = select(rim, tac_cyan, corner);
    } else if (p.y >= 0.02 && p.y <= 0.12) {
        out_col = lower_tactical_panel(p, tac_cyan, combat_blue, vec3<f32>(0.012, 0.025, 0.052));
    }

    out_col = mix(out_col, combat_blue * 0.55, rect_border(p, vec2<f32>(0.002, 0.002), vec2<f32>(0.998, 0.998), 0.005));
    return vec4<f32>(out_col, 1.0);
}
