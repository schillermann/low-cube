use glam::Vec3;
use world::{BlockMold, MeshTarget, Quad, SatchelManifest};
use crate::attire::{LimbFrame, ToolNozzle};
use crate::menu::PixelStamp;
use super::catalog::{BlueprintEntry, SlateCategory};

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
            Quad::new(v0, v1, v2, v3, n, self.tint * (0.72 + 0.65 * luma))
        });
        self.origin.push_quad(holo);
    }
}

/// Frameless beveled Expanse-style crystal glass pane emitting translucent glass and luminous refraction edges (`3` fields).
struct FramelessGlassPane {
    half_width: f32,
    half_height: f32,
    edge_glow: Vec3,
}

impl FramelessGlassPane {
    /// Primary constructor doing nothing except assigning arguments to fields.
    const fn new(half_width: f32, half_height: f32, edge_glow: Vec3) -> Self {
        Self { half_width, half_height, edge_glow }
    }

    fn emit(&self, frame: &LimbFrame, target: &mut dyn MeshTarget) {
        let (rx, ry) = (self.half_width, self.half_height);
        let normal = (frame.point(0.0, 1.0, 0.0) - frame.point(0.0, 0.0, 0.0))
            .cross(frame.point(1.0, 0.0, 0.0) - frame.point(0.0, 0.0, 0.0))
            .normalize_or_zero();
        let glass_body = Vec3::new(0.04, 0.11, 0.17);
        target.push_quad(Quad::new(
            frame.point(-rx, -ry, 0.020),
            frame.point(rx, -ry, 0.020),
            frame.point(rx, ry, 0.020),
            frame.point(-rx, ry, 0.020),
            normal,
            glass_body,
        ));
        let bevel = 0.0018;
        let edges = [
            (-rx, ry - bevel, rx, ry),
            (-rx, -ry, rx, -ry + bevel),
            (-rx, -ry, -rx + bevel, ry),
            (rx - bevel, -ry, rx, ry),
        ];
        for (x0, y0, x1, y1) in edges {
            target.push_quad(Quad::new(
                frame.point(x0, y0, 0.0185),
                frame.point(x1, y0, 0.0185),
                frame.point(x1, y1, 0.0185),
                frame.point(x0, y1, 0.0185),
                normal,
                self.edge_glow,
            ));
        }
        let divider = Vec3::new(0.18, 0.56, 0.72);
        target.push_quad(Quad::new(
            frame.point(-rx + 0.012, ry - 0.042, 0.0182),
            frame.point(rx - 0.012, ry - 0.042, 0.0182),
            frame.point(rx - 0.012, ry - 0.0405, 0.0182),
            frame.point(-rx + 0.012, ry - 0.0405, 0.0182),
            normal,
            divider,
        ));
        target.push_quad(Quad::new(
            frame.point(0.028, -ry + 0.036, 0.0182),
            frame.point(0.0295, -ry + 0.036, 0.0182),
            frame.point(0.0295, ry - 0.048, 0.0182),
            frame.point(0.028, ry - 0.048, 0.0182),
            normal,
            divider,
        ));
    }
}

/// View-space 3D projection rendering the frameless glass slate, category tabs, recipes, and rotating holo miniature (`4` fields).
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
        FramelessGlassPane::new(rx, ry, self.category.accent_tint()).emit(&slate, target);
        self.emit_tabs(&slate, rx, ry, target);
        self.emit_rows(&slate, rx, ry, mounted, target);
        self.emit_preview(&slate, armed_mold, mounted, target);
        PixelStamp::new(0.0017, 0.0017, Vec3::new(0.68, 1.38, 1.56)).emit_on_frame(
            "A/D: CATEGORY   W/S: SELECT   CLICK/E: ARM OR PRINT   C/ESC: STOW",
            0.0,
            -ry + 0.018,
            0.016,
            &slate,
            target,
        );
    }

    fn emit_tabs(&self, slate: &LimbFrame, rx: f32, ry: f32, target: &mut dyn MeshTarget) {
        let tabs = SlateCategory::all();
        let step = (rx * 1.88) / (tabs.len() as f32);
        let start_x = -rx * 0.94 + step * 0.5;
        let tab_y = ry - 0.022;
        let normal = (slate.point(0.0, 1.0, 0.0) - slate.point(0.0, 0.0, 0.0))
            .cross(slate.point(1.0, 0.0, 0.0) - slate.point(0.0, 0.0, 0.0))
            .normalize_or_zero();
        for (idx, tab) in tabs.iter().enumerate() {
            let cx = start_x + (idx as f32) * step;
            let active = *tab == self.category;
            let ink = if active {
                Vec3::new(0.56, 1.58, 1.72)
            } else {
                Vec3::new(0.42, 0.72, 0.88)
            };
            PixelStamp::new(0.0022, 0.0022, ink)
                .emit_on_frame(tab.tab_label(), cx, tab_y, 0.016, slate, target);
            if active {
                target.push_quad(Quad::new(
                    slate.point(cx - step * 0.42, ry - 0.039, 0.0172),
                    slate.point(cx + step * 0.42, ry - 0.039, 0.0172),
                    slate.point(cx + step * 0.42, ry - 0.036, 0.0172),
                    slate.point(cx - step * 0.42, ry - 0.036, 0.0172),
                    normal,
                    tab.accent_tint() * 1.45,
                ));
            }
        }
    }

    fn emit_rows(&self, slate: &LimbFrame, rx: f32, ry: f32, mounted: ToolNozzle, target: &mut dyn MeshTarget) {
        if self.entries.is_empty() {
            return;
        }
        let sel = self.cursor_and_spin.0 % self.entries.len();
        let normal = (slate.point(0.0, 1.0, 0.0) - slate.point(0.0, 0.0, 0.0))
            .cross(slate.point(1.0, 0.0, 0.0) - slate.point(0.0, 0.0, 0.0))
            .normalize_or_zero();
        for (idx, entry) in self.entries.iter().take(8).enumerate() {
            let row_y = ry - 0.064 - (idx as f32) * 0.034;
            let ready = entry
                .nozzle_extension()
                .map_or_else(|| entry.affordable_in(self.manifest), |n| n.owned_in(self.manifest) || entry.affordable_in(self.manifest));
            let active_mod = entry.nozzle_extension() == Some(mounted);
            let focused = idx == sel;
            if focused {
                target.push_quad(Quad::new(
                    slate.point(-rx + 0.014, row_y - 0.013, 0.0180),
                    slate.point(0.020, row_y - 0.013, 0.0180),
                    slate.point(0.020, row_y + 0.013, 0.0180),
                    slate.point(-rx + 0.014, row_y + 0.013, 0.0180),
                    normal,
                    Vec3::new(0.10, 0.34, 0.46),
                ));
            }
            let badge = if active_mod { "*" } else if ready { "+" } else { "-" };
            let ink = if focused && ready {
                Vec3::new(0.68, 1.65, 1.72)
            } else if focused {
                Vec3::new(1.58, 1.12, 0.48)
            } else if ready {
                Vec3::new(0.56, 1.24, 1.32)
            } else {
                Vec3::new(0.52, 0.64, 0.74)
            };
            let title = match entry.nozzle_extension() {
                Some(ToolNozzle::RegolithNozzle) => "REGOLITH NOZZLE",
                _ => entry.product().title(),
            };
            let line = format!("{badge} {title}");
            PixelStamp::new(0.0019, 0.0019, ink)
                .emit_on_frame(&line, -0.140, row_y, 0.016, slate, target);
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
            Vec3::new(0.36, 1.18, 1.38)
        } else {
            Vec3::new(1.24, 0.72, 0.24)
        };
        let preview_frame = slate.shifted(0.168, 0.036, -0.022).yawed(self.cursor_and_spin.1).scaled(1.25);
        let mut holo_sink = HoloTintTarget::new(holo_tint, target);
        entry.product().figure(entry.print_mold(armed_mold)).emit_showcase(&preview_frame, &mut holo_sink);

        let mode_caption = match entry.nozzle_extension() {
            Some(n) if n == mounted => "MOUNTED ON MULTI-TOOL",
            Some(n) if n.owned_in(self.manifest) => "EQUIP MULTI-TOOL MOD",
            Some(_) => "CRAFT & MOUNT MOD",
            None if entry.world_printable() => "MULTI-TOOL HOLO PRINT",
            None => "DIRECT FABRICATION",
        };
        PixelStamp::new(0.0018, 0.0018, Vec3::new(0.72, 1.48, 1.65))
            .emit_on_frame(mode_caption, 0.168, -0.070, 0.016, slate, target);
        let req = entry.requirement_caption(self.manifest);
        let req_ink = if ready {
            Vec3::new(0.46, 1.56, 0.96)
        } else {
            Vec3::new(1.56, 0.82, 0.36)
        };
        PixelStamp::new(0.0016, 0.0016, req_ink)
            .emit_on_frame(&req, 0.168, -0.104, 0.016, slate, target);
        let yield_text = format!("YIELD: {}X", entry.batch_yield());
        PixelStamp::new(0.0017, 0.0017, Vec3::new(0.92, 1.24, 1.44))
            .emit_on_frame(&yield_text, 0.168, -0.134, 0.016, slate, target);
    }
}
