//! Glow-band encodings for physical solid-glass surfaces (inventory & crafting tablets).
//!
//! The `free_quad.wgsl` shader applies the Star Wars `holo_flicker` to translucent
//! (`-15.5 < glow < -7.5`), SDF glyph (`glow <= -15.5`) and radiant (`glow >= 0.55`)
//! quads. Solid glass must stay perfectly steady, so it is re-encoded into dedicated
//! bands the shader renders identically but without any flicker.

/// Lowest glow of the hologram translucent band; values below belong to the steady glass band.
pub const HOLO_GLASS_FLOOR: f32 = -11.5;

/// Offset moving a translucent hologram glow (`-8.0 - alpha`) into the steady glass band (`-12.0 - alpha`).
pub const SOLID_GLASS_SHIFT: f32 = -4.0;

/// Fully radiant steady ink glow (`1.20 ≤ glow < 1.30` in the shader) for diodes and accent bars.
pub const SOLID_RADIANCE: f32 = 1.25;

/// Value written into the SDF glyph `normal.y` slot marking steady (non-flickering) typography.
pub const SOLID_INK_MARK: f32 = 1.0;
