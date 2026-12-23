const COLOR_RED: u8 = 0b001;
const COLOR_GREEN: u8 = 0b010;
const COLOR_BLUE: u8 = 0b100;
pub(super) const COLOR_YELLOW: u8 = COLOR_RED | COLOR_GREEN;
pub(super) const COLOR_CYAN: u8 = COLOR_GREEN | COLOR_BLUE;
pub(super) const COLOR_MAGENTA: u8 = COLOR_RED | COLOR_BLUE;
pub(super) const COLOR_WHITE: u8 = COLOR_RED | COLOR_GREEN | COLOR_BLUE;

/// Directed normalized contour segment tagged with its MSDF channel bitmask (`4` private fields).
#[derive(Clone, Copy)]
pub(super) struct ColoredSegment {
    start: [f32; 2],
    end: [f32; 2],
    unit_dir: [f32; 2],
    channels: u8,
}

impl ColoredSegment {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(start: [f32; 2], end: [f32; 2], unit_dir: [f32; 2], channels: u8) -> Self {
        Self { start, end, unit_dir, channels }
    }

    pub(super) fn from_endpoints(start: [f32; 2], end: [f32; 2], channels: u8) -> Option<Self> {
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        let len = (dx * dx + dy * dy).sqrt();
        (len > 1e-6).then_some(Self::new(start, end, [dx / len, dy / len], channels))
    }

    fn double_signed_area(self) -> f32 {
        self.start[0] * self.end[1] - self.end[0] * self.start[1]
    }

    fn distance_ortho_pseudo(self, x: f32, y: f32, orient_sign: f32) -> (f32, f32, f32) {
        let dx = self.end[0] - self.start[0];
        let dy = self.end[1] - self.start[1];
        let len_sq = dx * dx + dy * dy;
        let rx = x - self.start[0];
        let ry = y - self.start[1];
        let t = ((rx * dx + ry * dy) / len_sq).clamp(0.0, 1.0);
        let vx = rx - dx * t;
        let vy = ry - dy * t;
        let dist_sq = vx * vx + vy * vy;
        let ortho = if dist_sq > 1e-14 {
            (self.unit_dir[0] * vy - self.unit_dir[1] * vx).abs() / dist_sq.sqrt()
        } else {
            1.0
        };
        let pseudo = (self.unit_dir[0] * ry - self.unit_dir[1] * rx) * orient_sign;
        (dist_sq, ortho, pseudo)
    }

    fn winding_step(self, x: f32, y: f32) -> i32 {
        let (a, b) = (self.start, self.end);
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        if a[1] <= y {
            if b[1] > y && (dx * (y - a[1]) - (x - a[0]) * dy) > 0.0 {
                return 1;
            }
        } else if b[1] <= y && (dx * (y - a[1]) - (x - a[0]) * dy) < 0.0 {
            return -1;
        }
        0
    }
}

/// Closest-edge accumulator per MSDF channel with orthogonality tie-breaking (`3` private fields).
#[derive(Clone, Copy)]
struct ChannelEdge {
    dist_sq: f32,
    ortho: f32,
    pseudo: f32,
}

impl ChannelEdge {
    const fn far() -> Self {
        Self { dist_sq: f32::INFINITY, ortho: -1.0, pseudo: -1.0 }
    }

    fn consider(self, dist_sq: f32, ortho: f32, pseudo: f32) -> Self {
        let d_new = dist_sq.sqrt();
        let d_old = self.dist_sq.sqrt();
        if d_new + 1e-5 < d_old || ((d_new - d_old).abs() <= 1e-5 && ortho > self.ortho) {
            Self { dist_sq, ortho, pseudo }
        } else {
            self
        }
    }
}

/// Normalized Multi-Channel + True Signed Distance Field evaluator for a single glyph (`3` private fields).
pub(super) struct MsdfField {
    segments: Vec<ColoredSegment>,
    orient_sign: f32,
    bounds: ([f32; 2], [f32; 2]),
}

impl MsdfField {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        segments: Vec<ColoredSegment>,
        orient_sign: f32,
        bounds: ([f32; 2], [f32; 2]),
    ) -> Self {
        Self { segments, orient_sign, bounds }
    }

    pub(super) fn from_segments(segments: Vec<ColoredSegment>, bounds: ([f32; 2], [f32; 2])) -> Self {
        let double_area: f32 = segments.iter().map(|s| s.double_signed_area()).sum();
        let orient_sign = if double_area >= 0.0 { 1.0 } else { -1.0 };
        Self::new(segments, orient_sign, bounds)
    }

    pub(super) fn empty_field(&self) -> bool {
        self.segments.is_empty()
    }

    pub(super) fn pixel_window(&self, spread: f32, cell_dim: u32) -> (u32, u32, u32, u32) {
        let (min_p, max_p) = self.bounds;
        let dim = cell_dim as f32;
        let hi = (cell_dim - 1) as f32;
        (
            ((min_p[0] - spread) * dim).floor().clamp(0.0, hi) as u32,
            ((max_p[0] + spread) * dim).ceil().clamp(0.0, hi) as u32,
            ((min_p[1] - spread) * dim).floor().clamp(0.0, hi) as u32,
            ((max_p[1] + spread) * dim).ceil().clamp(0.0, hi) as u32,
        )
    }

    /// Evaluates `[R_msdf, G_msdf, B_msdf, A_true_sdf]` at normalized cell coordinate `(nx, ny)`.
    pub(super) fn sample_rgba(&self, nx: f32, ny: f32, spread: f32) -> [u8; 4] {
        let (mut ch_r, mut ch_g, mut ch_b) = (ChannelEdge::far(), ChannelEdge::far(), ChannelEdge::far());
        let mut min_sq = f32::INFINITY;
        let mut winding = 0i32;

        for &seg in &self.segments {
            let (dist_sq, ortho, pseudo) = seg.distance_ortho_pseudo(nx, ny, self.orient_sign);
            min_sq = min_sq.min(dist_sq);
            winding += seg.winding_step(nx, ny);
            if (seg.channels & COLOR_RED) != 0 {
                ch_r = ch_r.consider(dist_sq, ortho, pseudo);
            }
            if (seg.channels & COLOR_GREEN) != 0 {
                ch_g = ch_g.consider(dist_sq, ortho, pseudo);
            }
            if (seg.channels & COLOR_BLUE) != 0 {
                ch_b = ch_b.consider(dist_sq, ortho, pseudo);
            }
        }

        let true_dist = min_sq.sqrt();
        let true_sd = if winding != 0 { true_dist } else { -true_dist };
        let (mut r_sd, mut g_sd, mut b_sd) = (ch_r.pseudo, ch_g.pseudo, ch_b.pseudo);
        let med = median3(r_sd, g_sd, b_sd);
        if (med >= 0.0) != (true_sd >= 0.0) {
            r_sd = true_sd;
            g_sd = true_sd;
            b_sd = true_sd;
        }
        [
            encode_sd(r_sd, spread),
            encode_sd(g_sd, spread),
            encode_sd(b_sd, spread),
            encode_sd(true_sd, spread),
        ]
    }

    /// Eliminates rare multi-channel bilinear clashes by snapping affected texels to their exact true SDF alpha.
    pub(super) fn heal_bilinear_clashes(cell: &mut [[u8; 4]], cell_dim: u32, spread: f32) {
        let dim = cell_dim as usize;
        let max_jump = ((1.0 / ((cell_dim as f32) * spread)) * 1.45 * 255.0).clamp(24.0, 120.0) as i32;
        let mut clash = vec![false; dim * dim];
        for y in 0..dim {
            for x in 0..dim {
                let idx = y * dim + x;
                let a = cell[idx];
                if x + 1 < dim && channels_clash(a, cell[idx + 1], max_jump) {
                    clash[idx] = true;
                    clash[idx + 1] = true;
                }
                if y + 1 < dim && channels_clash(a, cell[idx + dim], max_jump) {
                    clash[idx] = true;
                    clash[idx + dim] = true;
                }
            }
        }
        for (px, flagged) in cell.iter_mut().zip(clash) {
            if flagged {
                let a = px[3];
                *px = [a, a, a, a];
            }
        }
    }
}

fn channels_clash(a: [u8; 4], b: [u8; 4], max_jump: i32) -> bool {
    let (mut rose, mut fell) = (false, false);
    for c in 0..3 {
        let (va, vb) = (i32::from(a[c]), i32::from(b[c]));
        if (va - vb).abs() > max_jump && ((va >= 128) != (vb >= 128)) {
            if vb > va {
                rose = true;
            } else {
                fell = true;
            }
        }
    }
    rose && fell
}

fn median3(a: f32, b: f32, c: f32) -> f32 {
    a.min(b).max(a.max(b).min(c))
}

fn encode_sd(sd: f32, spread: f32) -> u8 {
    let encoded = (0.5 + sd / spread).clamp(0.0, 1.0);
    (encoded * 255.0).round() as u8
}
