use ttf_parser::OutlineBuilder;

const QUAD_CHORDS: usize = 6;
const CUBIC_CHORDS: usize = 8;

/// Closed piecewise-linear TrueType glyph outline computing exact winding-rule SDF (`3` private fields).
pub(super) struct GlyphContour {
    segments: Vec<([f32; 2], [f32; 2])>,
    cursor: [f32; 2],
    contour_start: [f32; 2],
}

impl GlyphContour {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        segments: Vec<([f32; 2], [f32; 2])>,
        cursor: [f32; 2],
        contour_start: [f32; 2],
    ) -> Self {
        Self { segments, cursor, contour_start }
    }

    /// Empty outline ready to receive TrueType Bézier contour commands.
    pub(super) fn empty() -> Self {
        Self::new(Vec::with_capacity(64), [0.0, 0.0], [0.0, 0.0])
    }

    pub(super) fn empty_outline(&self) -> bool {
        self.segments.is_empty()
    }

    /// Transforms font-unit segments into normalized `[0..1]×[0..1]` atlas cell coordinates.
    pub(super) fn normalize_into_cell(&mut self, advance_w: f32, units_per_em: f32, box_span: f32) -> ([f32; 2], [f32; 2]) {
        let mid_x = 0.5 * advance_w;
        let mid_y = 0.35 * units_per_em;
        let inv_span = 1.0 / box_span;
        let mut min_p = [f32::INFINITY; 2];
        let mut max_p = [f32::NEG_INFINITY; 2];
        for (a, b) in &mut self.segments {
            for p in [a, b] {
                p[0] = 0.5 + (p[0] - mid_x) * inv_span;
                p[1] = 0.5 - (p[1] - mid_y) * inv_span;
                min_p[0] = min_p[0].min(p[0]);
                min_p[1] = min_p[1].min(p[1]);
                max_p[0] = max_p[0].max(p[0]);
                max_p[1] = max_p[1].max(p[1]);
            }
        }
        (min_p, max_p)
    }

    /// Exact Euclidean signed distance (`> 0` inside closed contour, `< 0` outside) via non-zero winding.
    pub(super) fn signed_distance(&self, x: f32, y: f32) -> f32 {
        let mut min_sq = f32::INFINITY;
        let mut winding = 0i32;
        for &(a, b) in &self.segments {
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let len_sq = dx * dx + dy * dy;
            let t = if len_sq > 1e-10 {
                (((x - a[0]) * dx + (y - a[1]) * dy) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let px = x - (a[0] + dx * t);
            let py = y - (a[1] + dy * t);
            min_sq = min_sq.min(px * px + py * py);

            if a[1] <= y {
                if b[1] > y && (dx * (y - a[1]) - (x - a[0]) * dy) > 0.0 {
                    winding += 1;
                }
            } else if b[1] <= y && (dx * (y - a[1]) - (x - a[0]) * dy) < 0.0 {
                winding -= 1;
            }
        }
        let dist = min_sq.sqrt();
        if winding != 0 { dist } else { -dist }
    }
}

impl OutlineBuilder for GlyphContour {
    fn move_to(&mut self, x: f32, y: f32) {
        self.cursor = [x, y];
        self.contour_start = [x, y];
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let next = [x, y];
        if (next[0] - self.cursor[0]).abs() > 1e-5 || (next[1] - self.cursor[1]).abs() > 1e-5 {
            self.segments.push((self.cursor, next));
            self.cursor = next;
        }
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let p0 = self.cursor;
        for step in 1..=QUAD_CHORDS {
            let t = (step as f32) / (QUAD_CHORDS as f32);
            let mt = 1.0 - t;
            let qx = mt * mt * p0[0] + 2.0 * mt * t * x1 + t * t * x;
            let qy = mt * mt * p0[1] + 2.0 * mt * t * y1 + t * t * y;
            self.line_to(qx, qy);
        }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let p0 = self.cursor;
        for step in 1..=CUBIC_CHORDS {
            let t = (step as f32) / (CUBIC_CHORDS as f32);
            let mt = 1.0 - t;
            let cx = mt * mt * mt * p0[0]
                + 3.0 * mt * mt * t * x1
                + 3.0 * mt * t * t * x2
                + t * t * t * x;
            let cy = mt * mt * mt * p0[1]
                + 3.0 * mt * mt * t * y1
                + 3.0 * mt * t * t * y2
                + t * t * t * y;
            self.line_to(cx, cy);
        }
    }

    fn close(&mut self) {
        self.line_to(self.contour_start[0], self.contour_start[1]);
    }
}
