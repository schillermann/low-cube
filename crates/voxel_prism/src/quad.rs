use glam::Vec3;

/// Interface for objects accepting generated mesh primitives.
pub trait MeshTarget {
    fn push_quad(&mut self, quad: Quad);
}

/// Borrowed targets forward primitives so owned `MeshTarget` decorators can wrap `&mut dyn MeshTarget`.
impl<T: MeshTarget + ?Sized> MeshTarget for &mut T {
    fn push_quad(&mut self, quad: Quad) {
        (**self).push_quad(quad);
    }
}

/// Four ordered 3D corner vertices of a surface quad.
#[derive(Clone, Copy, Debug)]
struct QuadCorners {
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    v3: Vec3,
}

/// Self-emitted radiance, paint-immunity, and holographic-projection optics of a quad (`3` fields).
#[derive(Clone, Copy, Debug)]
struct QuadOptics {
    glow: f32,
    uncoated: bool,
    holographic: bool,
}

impl QuadOptics {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(glow: f32, uncoated: bool, holographic: bool) -> Self {
        Self { glow, uncoated, holographic }
    }
}

/// Surface normal, diffuse albedo, and optical properties of a quad (`3` fields).
#[derive(Clone, Copy, Debug)]
struct QuadShading {
    normal: Vec3,
    color: Vec3,
    optics: QuadOptics,
}

/// Encapsulated geometric quad entity composed of corner vertices and surface shading (`2` fields).
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    corners: QuadCorners,
    shading: QuadShading,
}

impl Quad {
    /// Primary constructor: assigns fields directly without computation (glow 0 = matte, 1 = fully self-luminous).
    pub fn glowing(v0: Vec3, v1: Vec3, v2: Vec3, v3: Vec3, normal: Vec3, color: Vec3, glow: f32) -> Self {
        Self {
            corners: QuadCorners { v0, v1, v2, v3 },
            shading: QuadShading {
                normal,
                color,
                optics: QuadOptics::new(glow, false, false),
            },
        }
    }

    /// Secondary constructor for a matte, purely sun-lit quad.
    pub fn new(v0: Vec3, v1: Vec3, v2: Vec3, v3: Vec3, normal: Vec3, color: Vec3) -> Self {
        Self::glowing(v0, v1, v2, v3, normal, color, 0.0)
    }

    /// Returns an immutable copy marked as bare metal immune to `SurfaceCoat` overlays.
    pub const fn as_uncoated(mut self) -> Self {
        self.shading.optics.uncoated = true;
        self
    }

    /// Returns an immutable copy marked as an explicit 3D holographic projection.
    pub const fn as_hologram(mut self) -> Self {
        self.shading.optics.holographic = true;
        self
    }

    /// Reports whether this quad is an explicit 3D holographic projection rather than a solid physical surface.
    pub const fn holographic(&self) -> bool {
        self.shading.optics.holographic
    }

    /// Tell-Don't-Ask pigment tinting: recolors only matte paintable quads below `emissive_limit`.
    pub fn tinted(mut self, emissive_limit: f32, recolor: impl FnOnce(Vec3) -> Vec3) -> Self {
        if !self.shading.optics.uncoated && self.shading.optics.glow.abs() <= emissive_limit {
            self.shading.color = recolor(self.shading.color);
        }
        self
    }

    /// Produces a translated copy of this quad without exposing corner fields.
    pub fn shifted(self, offset: Vec3) -> Self {
        self.map_vertices(|v| v + offset)
    }

    /// Maps all four corner vertices while preserving surface normal, color, glow, and holographic optics.
    pub fn map_vertices(self, mut transform: impl FnMut(Vec3) -> Vec3) -> Self {
        let c = self.corners;
        Self {
            corners: QuadCorners {
                v0: transform(c.v0),
                v1: transform(c.v1),
                v2: transform(c.v2),
                v3: transform(c.v3),
            },
            shading: self.shading,
        }
    }

    /// Feeds its encapsulated data to a target without exposing raw getters.
    pub fn transfer<T>(&self, consumer: impl FnOnce(Vec3, Vec3, Vec3, Vec3, Vec3, Vec3) -> T) -> T {
        let c = self.corners;
        consumer(c.v0, c.v1, c.v2, c.v3, self.shading.normal, self.shading.color)
    }

    /// Feeds its self-emitted radiance share to a consumer without exposing raw getters.
    pub fn radiate<T>(&self, consumer: impl FnOnce(f32) -> T) -> T {
        consumer(self.shading.optics.glow)
    }

    /// Emits this quad directly when stage == 0, or subdivides it into a recessed 3D digging crater for stages 1..=3.
    pub fn emit_crater(&self, stage: u8, target: &mut dyn MeshTarget) {
        if stage == 0 {
            target.push_quad(*self);
            return;
        }
        if self.shading.optics.holographic || self.shading.optics.glow > 1.5 {
            return;
        }
        let c = self.corners;
        let span_a = (c.v1 - c.v0).length().max((c.v2 - c.v3).length());
        let span_b = (c.v3 - c.v0).length().max((c.v2 - c.v1).length());
        let min_span = span_a.min(span_b);
        if min_span < 0.22 {
            if span_a.max(span_b) >= 0.49 {
                target.push_quad(*self);
            }
            return;
        }
        let (normal, color, glow) = (self.shading.normal, self.shading.color, self.shading.optics.glow);
        let bilerp = |fu: f32, fv: f32| {
            c.v0 * ((1.0 - fu) * (1.0 - fv))
                + c.v1 * (fu * (1.0 - fv))
                + c.v2 * (fu * fv)
                + c.v3 * ((1.0 - fu) * fv)
        };
        let s = stage.min(3) as f32;
        let (r0, depth) = (0.40 - s * 0.10, (s * 0.09).min(min_span * 0.36));
        let (r1, f0, f1, drop) = (1.0 - r0, r0 + 0.08, 0.92 - r0, normal * depth);
        let o = [c.v0, c.v1, c.v2, c.v3];
        let m = [bilerp(r0, r0), bilerp(r1, r0), bilerp(r1, r1), bilerp(r0, r1)];
        let b = [
            bilerp(f0, f0) - drop,
            bilerp(f1, f0) - drop,
            bilerp(f1, f1) - drop,
            bilerp(f0, f1) - drop,
        ];
        let (wall_col, floor_col) = (
            (color * 0.72).clamp(Vec3::ZERO, Vec3::ONE),
            (color * 0.52).clamp(Vec3::ZERO, Vec3::ONE),
        );
        for i in 0..4 {
            let j = (i + 1) & 3;
            target.push_quad(Self::glowing(o[i], o[j], m[j], m[i], normal, color, glow));
            let wn = (b[j] - b[i]).cross(m[i] - b[i]).normalize_or_zero();
            target.push_quad(Self::glowing(
                b[i],
                b[j],
                m[j],
                m[i],
                if wn.length_squared() > 0.5 { wn } else { normal },
                wall_col,
                glow,
            ));
        }
        target.push_quad(Self::glowing(b[0], b[1], b[2], b[3], normal, floor_col, glow));
    }
}

/// Pure-OOP `MeshTarget` decorator opting every emitted quad into 3D holographic projection (`1` field).
pub struct HologramProjection<T> {
    origin: T,
}

impl<T> HologramProjection<T> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub const fn new(origin: T) -> Self {
        Self { origin }
    }
}

impl<T: MeshTarget> MeshTarget for HologramProjection<T> {
    fn push_quad(&mut self, quad: Quad) {
        self.origin.push_quad(quad.as_hologram());
    }
}
