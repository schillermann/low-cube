use ttf_parser::OutlineBuilder;
use super::msdf_field::{
    ColoredSegment, MsdfField, COLOR_CYAN, COLOR_MAGENTA, COLOR_WHITE, COLOR_YELLOW,
};

const QUAD_CHORDS: usize = 6;
const CUBIC_CHORDS: usize = 8;
const CORNER_CROSS_THRESHOLD: f32 = 0.1411;

/// Single TrueType outline edge discretized into chords sharing one MSDF channel color (`1` private field).
struct OutlineEdge {
    chords: Vec<([f32; 2], [f32; 2])>,
}

impl OutlineEdge {
    const fn new(chords: Vec<([f32; 2], [f32; 2])>) -> Self {
        Self { chords }
    }

    fn start_direction(&self) -> Option<[f32; 2]> {
        self.chords.first().and_then(|&(a, b)| unit_vector(a, b))
    }

    fn end_direction(&self) -> Option<[f32; 2]> {
        self.chords.last().and_then(|&(a, b)| unit_vector(a, b))
    }

    fn bends_sharply(&self) -> bool {
        if self.chords.len() < 2 {
            return false;
        }
        matches!((self.start_direction(), self.end_direction()), (Some(a), Some(b)) if a[0] * b[0] + a[1] * b[1] < 0.85)
    }
}

/// Closed TrueType glyph outline assigning Chlumský MSDF edge colors at sharp corners (`4` private fields).
pub(super) struct GlyphContour {
    loops: Vec<Vec<OutlineEdge>>,
    active_loop: Vec<OutlineEdge>,
    cursor: [f32; 2],
    contour_start: [f32; 2],
}

impl GlyphContour {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(
        loops: Vec<Vec<OutlineEdge>>,
        active_loop: Vec<OutlineEdge>,
        cursor: [f32; 2],
        contour_start: [f32; 2],
    ) -> Self {
        Self { loops, active_loop, cursor, contour_start }
    }

    /// Empty outline ready to receive TrueType Bézier contour commands.
    pub(super) fn empty() -> Self {
        Self::new(Vec::with_capacity(4), Vec::with_capacity(16), [0.0, 0.0], [0.0, 0.0])
    }

    pub(super) fn empty_outline(&self) -> bool {
        self.loops.is_empty() && self.active_loop.is_empty()
    }

    /// Normalizes all closed loops into `[0..1]×[0..1]` cell space, colors sharp corners, and builds `MsdfField`.
    pub(super) fn into_msdf_field(mut self, advance_w: f32, units_per_em: f32, box_span: f32) -> MsdfField {
        if !self.active_loop.is_empty() {
            self.loops.push(std::mem::take(&mut self.active_loop));
        }
        let mid_x = 0.5 * advance_w;
        let mid_y = 0.35 * units_per_em;
        let inv_span = 1.0 / box_span;
        let mut min_p = [f32::INFINITY; 2];
        let mut max_p = [f32::NEG_INFINITY; 2];
        let mut segments = Vec::with_capacity(64);

        for contour in self.loops {
            if contour.is_empty() {
                continue;
            }
            let colors = assign_loop_colors(&contour);
            for (edge, color) in contour.into_iter().zip(colors) {
                for (a_raw, b_raw) in edge.chords {
                    let a = [0.5 + (a_raw[0] - mid_x) * inv_span, 0.5 - (a_raw[1] - mid_y) * inv_span];
                    let b = [0.5 + (b_raw[0] - mid_x) * inv_span, 0.5 - (b_raw[1] - mid_y) * inv_span];
                    for p in [a, b] {
                        min_p[0] = min_p[0].min(p[0]);
                        min_p[1] = min_p[1].min(p[1]);
                        max_p[0] = max_p[0].max(p[0]);
                        max_p[1] = max_p[1].max(p[1]);
                    }
                    if let Some(seg) = ColoredSegment::from_endpoints(a, b, color) {
                        segments.push(seg);
                    }
                }
            }
        }
        MsdfField::from_segments(segments, (min_p, max_p))
    }

    fn push_chords(&mut self, chords: Vec<([f32; 2], [f32; 2])>) {
        if !chords.is_empty() {
            self.active_loop.push(OutlineEdge::new(chords));
        }
    }
}

impl OutlineBuilder for GlyphContour {
    fn move_to(&mut self, x: f32, y: f32) {
        if !self.active_loop.is_empty() {
            self.loops.push(std::mem::take(&mut self.active_loop));
        }
        self.cursor = [x, y];
        self.contour_start = [x, y];
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let next = [x, y];
        if (next[0] - self.cursor[0]).abs() > 1e-5 || (next[1] - self.cursor[1]).abs() > 1e-5 {
            self.push_chords(vec![(self.cursor, next)]);
            self.cursor = next;
        }
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let p0 = self.cursor;
        let mut cur = p0;
        let mut chords = Vec::with_capacity(QUAD_CHORDS);
        for step in 1..=QUAD_CHORDS {
            let t = (step as f32) / (QUAD_CHORDS as f32);
            let mt = 1.0 - t;
            let q = [
                mt * mt * p0[0] + 2.0 * mt * t * x1 + t * t * x,
                mt * mt * p0[1] + 2.0 * mt * t * y1 + t * t * y,
            ];
            if (q[0] - cur[0]).abs() > 1e-5 || (q[1] - cur[1]).abs() > 1e-5 {
                chords.push((cur, q));
                cur = q;
            }
        }
        self.cursor = cur;
        self.push_chords(chords);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let p0 = self.cursor;
        let mut cur = p0;
        let mut chords = Vec::with_capacity(CUBIC_CHORDS);
        for step in 1..=CUBIC_CHORDS {
            let t = (step as f32) / (CUBIC_CHORDS as f32);
            let mt = 1.0 - t;
            let c = [
                mt * mt * mt * p0[0] + 3.0 * mt * mt * t * x1 + 3.0 * mt * t * t * x2 + t * t * t * x,
                mt * mt * mt * p0[1] + 3.0 * mt * mt * t * y1 + 3.0 * mt * t * t * y2 + t * t * t * y,
            ];
            if (c[0] - cur[0]).abs() > 1e-5 || (c[1] - cur[1]).abs() > 1e-5 {
                chords.push((cur, c));
                cur = c;
            }
        }
        self.cursor = cur;
        self.push_chords(chords);
    }

    fn close(&mut self) {
        self.line_to(self.contour_start[0], self.contour_start[1]);
        if !self.active_loop.is_empty() {
            self.loops.push(std::mem::take(&mut self.active_loop));
        }
    }
}

fn unit_vector(a: [f32; 2], b: [f32; 2]) -> Option<[f32; 2]> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = (dx * dx + dy * dy).sqrt();
    (len > 1e-6).then_some([dx / len, dy / len])
}

fn sharp_corner(prev_dir: [f32; 2], next_dir: [f32; 2]) -> bool {
    let dot = prev_dir[0] * next_dir[0] + prev_dir[1] * next_dir[1];
    let cross = prev_dir[0] * next_dir[1] - prev_dir[1] * next_dir[0];
    dot <= 0.0 || cross.abs() > CORNER_CROSS_THRESHOLD
}

fn assign_loop_colors(edges: &[OutlineEdge]) -> Vec<u8> {
    let n = edges.len();
    let mut corners = Vec::new();
    for i in 0..n {
        let prev = edges[(i + n - 1) % n].end_direction();
        let next = edges[i].start_direction();
        let vertex_corner = matches!((prev, next), (Some(a), Some(b)) if sharp_corner(a, b));
        if vertex_corner || edges[i].bends_sharply() {
            corners.push(i);
        }
    }
    if corners.is_empty() {
        return vec![COLOR_WHITE; n];
    }
    if corners.len() == 1 {
        let mut out = vec![COLOR_WHITE; n];
        let start = corners[0];
        for step in 0..n {
            out[(start + step) % n] = match (step * 3) / n.max(1) {
                0 => COLOR_MAGENTA,
                1 => COLOR_WHITE,
                _ => COLOR_YELLOW,
            };
        }
        return out;
    }
    let mut out = vec![COLOR_YELLOW; n];
    let count = corners.len();
    let mut current = COLOR_YELLOW;
    for seg_idx in 0..count {
        let color = if seg_idx == 0 {
            COLOR_YELLOW
        } else if seg_idx + 1 == count {
            if current == COLOR_CYAN { COLOR_MAGENTA } else { COLOR_CYAN }
        } else {
            match current {
                COLOR_YELLOW => COLOR_CYAN,
                COLOR_CYAN => COLOR_MAGENTA,
                _ => COLOR_YELLOW,
            }
        };
        current = color;
        let from = corners[seg_idx];
        let to = corners[(seg_idx + 1) % count];
        let mut idx = from;
        loop {
            out[idx] = color;
            idx = (idx + 1) % n;
            if idx == to {
                break;
            }
        }
    }
    out
}
