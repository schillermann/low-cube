use glam::Vec3;
use world::{BlockMold, MeshTarget, Quad, SatchelManifest};
use crate::attire::{LimbFrame, ToolNozzle};
use crate::menu::PixelStamp;
use super::catalog::{BlueprintEntry, SlateCategory};
use super::slab::{BeveledEdgeSlab, CrystalPlate, EdgeDiodeSlab, GlassSlab, SlabContour, SmokyWellSlab};

const HOLO_MINIATURE_GLOW: f32 = 0.68;
const FOCUS_PILL_GLOW: f32 = -8.38;

/// Pure-OOP `MeshTarget` decorator projecting any 3D miniature into a glowing holographic cyan or amber tint (`2` fields).
pub struct HoloTintTarget<'a> {
    tint: Vec3,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> HoloTintTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(tint: Vec3, origin: &'a mut dyn MeshTarget) -> Self {
        Self { tint, origin }
    }
}

impl<'a> MeshTarget for HoloTintTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        let holo = quad.transfer(|v0, v1, v2, v3, n, col| {
            let luma = (col.x * 0.299 + col.y * 0.587 + col.z * 0.114).clamp(0.28, 1.0);
            Quad::glowing(v0, v1, v2, v3, n, self.tint * (0.72 + 0.65 * luma), HOLO_MINIATURE_GLOW)
        });
        self.origin.push_quad(holo);
    }
}

/// Pure-OOP `MeshTarget` decorator lifting glyph or accent quads into self-luminous Expanse UI ink (`2` fields).
pub struct LuminousInkTarget<'a> {
    glow: f32,
    origin: &'a mut dyn MeshTarget,
}

impl<'a> LuminousInkTarget<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub fn new(glow: f32, origin: &'a mut dyn MeshTarget) -> Self {
        Self { glow, origin }
    }

    /// Full self-luminous UI ink independent of planetary sun angle.
    pub fn radiant(origin: &'a mut dyn MeshTarget) -> Self {
        Self::new(1.0, origin)
    }
}

impl<'a> MeshTarget for LuminousInkTarget<'a> {
    fn push_quad(&mut self, quad: Quad) {
        let lit = quad.transfer(|v0, v1, v2, v3, n, col| {
            Quad::glowing(v0, v1, v2, v3, n, col, self.glow)
        });
        self.origin.push_quad(lit);
    }
}

/// View-space 3D projection rendering the frameless Expanse glass slab, tabs, recipes, and rotating holo miniature (`4` fields).
pub(super) struct SlateProjection<'a> {
    category: SlateCategory,
    entries: &'a [BlueprintEntry],
    cursor_and_spin: (usize, f32),
    manifest: &'a SatchelManifest,
}

impl<'a> SlateProjection<'a> {
    /// Primary constructor doing nothing except assigning arguments to fields.
    pub(super) const fn new(
        category: SlateCategory,
        entries: &'a [BlueprintEntry],
        cursor_and_spin: (usize, f32),
        manifest: &'a SatchelManifest,
    ) -> Self {
        Self { category, entries, cursor_and_spin, manifest }
    }

    pub(super) fn emit(&self, view_frame: &LimbFrame, armed_mold: BlockMold, mounted: ToolNozzle, target: &mut dyn MeshTarget) {
        let slate = view_frame.shifted(0.0, 0.005, 0.44);
        let (rx, ry) = (0.310, 0.195);
        let contour = SlabContour::expanse(rx, ry);
        let accent = self.category.accent_tint();
        SmokyWellSlab::new(
            EdgeDiodeSlab::new(
                BeveledEdgeSlab::new(
                    CrystalPlate::expanse(contour),
                    contour,
                    Vec3::new(0.82, 0.95, 1.0),
                ),
                contour,
                accent,
            ),
            contour,
            accent,
        )
        .emit(&slate, target);

        self.emit_tabs(&slate, &contour, rx, ry, target);
        self.emit_rows(&slate, &contour, rx, ry, mounted, target);
        self.emit_preview(&slate, armed_mold, mounted, target);
        let mut ink = LuminousInkTarget::radiant(target);
        PixelStamp::new(0.0017, 0.0017, Vec3::new(0.42, 0.86, 0.96)).emit_on_frame(
            "A/D: CATEGORY   W/S: SELECT   ENTER: CONFIRM   C/ESC: STOW",
            -0.012,
            -ry + 0.018,
            0.014,
            &slate,
            &mut ink,
        );
    }

    fn emit_tabs(&self, slate: &LimbFrame, contour: &SlabContour, rx: f32, ry: f32, target: &mut dyn MeshTarget) {
        let tabs = SlateCategory::all();
        let step = (rx * 1.88) / (tabs.len() as f32);
        let start_x = -rx * 0.94 + step * 0.5;
        let tab_y = ry - 0.022;
        let normal = contour.normal_on(slate);
        for (idx, tab) in tabs.iter().enumerate() {
            let cx = start_x + (idx as f32) * step;
            let active = *tab == self.category;
            let ink_color = if active {
                Vec3::new(0.46, 0.96, 1.0)
            } else {
                Vec3::new(0.48, 0.72, 0.86)
            };
            let mut ink = LuminousInkTarget::radiant(target);
            PixelStamp::new(0.0022, 0.0022, ink_color)
                .emit_on_frame(tab.tab_label(), cx, tab_y, 0.014, slate, &mut ink);
            if active {
                target.push_quad(Quad::glowing(
                    slate.point(cx - step * 0.42, ry - 0.039, 0.0144),
                    slate.point(cx + step * 0.42, ry - 0.039, 0.0144),
                    slate.point(cx + step * 0.42, ry - 0.036, 0.0144),
                    slate.point(cx - step * 0.42, ry - 0.036, 0.0144),
                    normal,
                    tab.accent_tint(),
                    1.0,
                ));
            }
        }
    }

    fn emit_rows(&self, slate: &LimbFrame, contour: &SlabContour, rx: f32, ry: f32, mounted: ToolNozzle, target: &mut dyn MeshTarget) {
        if self.entries.is_empty() {
            return;
        }
        let sel = self.cursor_and_spin.0 % self.entries.len();
        let normal = contour.normal_on(slate);
        for (idx, entry) in self.entries.iter().take(8).enumerate() {
            let row_y = ry - 0.064 - (idx as f32) * 0.034;
            let ready = entry
                .nozzle_extension()
                .map_or_else(|| entry.affordable_in(self.manifest), |n| n.owned_in(self.manifest) || entry.affordable_in(self.manifest));
            let active_mod = entry.nozzle_extension() == Some(mounted);
            let focused = idx == sel;
            if focused {
                target.push_quad(Quad::glowing(
                    slate.point(-rx + 0.018, row_y - 0.013, 0.0150),
                    slate.point(0.018, row_y - 0.013, 0.0150),
                    slate.point(0.018, row_y + 0.013, 0.0150),
                    slate.point(-rx + 0.018, row_y + 0.013, 0.0150),
                    normal,
                    Vec3::new(0.14, 0.54, 0.78),
                    FOCUS_PILL_GLOW,
                ));
            }
            let badge = if active_mod { "*" } else if ready { "+" } else { "-" };
            let ink_color = if focused && ready {
                Vec3::new(0.42, 0.96, 1.0)
            } else if focused {
                Vec3::new(1.0, 0.68, 0.24)
            } else if ready {
                Vec3::new(0.76, 0.92, 0.98)
            } else {
                Vec3::new(0.46, 0.58, 0.68)
            };
            let title = match entry.nozzle_extension() {
                Some(ToolNozzle::RegolithNozzle) => "REGOLITH NOZZLE",
                _ => entry.product().title(),
            };
            let line = format!("{badge} {title}");
            let mut ink = LuminousInkTarget::radiant(target);
            PixelStamp::new(0.0019, 0.0019, ink_color)
                .emit_on_frame(&line, -0.140, row_y, 0.014, slate, &mut ink);
        }
    }

    fn emit_preview(&self, slate: &LimbFrame, armed_mold: BlockMold, mounted: ToolNozzle, target: &mut dyn MeshTarget) {
        if self.entries.is_empty() {
            return;
        }
        let entry = self.entries[self.cursor_and_spin.0 % self.entries.len()];
        let ready = entry
            .nozzle_extension()
            .map_or_else(|| entry.affordable_in(self.manifest), |n| n.owned_in(self.manifest) || entry.affordable_in(self.manifest));
        let holo_tint = if ready {
            Vec3::new(0.32, 0.88, 1.0)
        } else {
            Vec3::new(1.0, 0.58, 0.18)
        };
        let preview_frame = slate.shifted(0.160, 0.036, -0.022).yawed(self.cursor_and_spin.1).scaled(1.25);
        let mut holo_sink = HoloTintTarget::new(holo_tint, target);
        entry.product().figure(entry.print_mold(armed_mold)).emit_showcase(&preview_frame, &mut holo_sink);

        let mode_caption = match entry.nozzle_extension() {
            Some(n) if n == mounted => "MOUNTED ON MULTI-TOOL",
            Some(n) if n.owned_in(self.manifest) => "EQUIP MULTI-TOOL MOD",
            Some(_) => "CRAFT & MOUNT MOD",
            None if entry.world_printable() => "MULTI-TOOL HOLO PRINT",
            None => "DIRECT FABRICATION",
        };
        let mut ink = LuminousInkTarget::radiant(target);
        PixelStamp::new(0.0018, 0.0018, Vec3::new(0.46, 0.94, 1.0))
            .emit_on_frame(mode_caption, 0.156, -0.070, 0.014, slate, &mut ink);
        let req = entry.requirement_caption(self.manifest);
        let req_ink = if ready {
            Vec3::new(0.34, 0.96, 0.64)
        } else {
            Vec3::new(1.0, 0.58, 0.22)
        };
        PixelStamp::new(0.0016, 0.0016, req_ink)
            .emit_on_frame(&req, 0.156, -0.104, 0.014, slate, &mut ink);
        let yield_text = format!("YIELD: {}X", entry.batch_yield());
        PixelStamp::new(0.0017, 0.0017, Vec3::new(0.84, 0.94, 1.0))
            .emit_on_frame(&yield_text, 0.156, -0.134, 0.014, slate, &mut ink);
    }
}
