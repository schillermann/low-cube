use super::{
    EmbeddedWgsl, FlatGlowWgsl, RadianceOpticsWgsl, WgslProgram, COCKPIT_SCREEN_WGSL,
    FIRMAMENT_LUT_WGSL, FREE_QUAD_WGSL, MODULE_INSTANCE_WGSL, MONITOR_BLIT_WGSL, PACKED_QUAD_WGSL,
};

struct WgslInspection<'a> {
    label: &'a str,
    source: String,
}

impl<'a> WgslInspection<'a> {
    fn new(label: &'a str, source: String) -> Self {
        Self { label, source }
    }

    fn verify(&self) -> wgpu::naga::Module {
        let module = wgpu::naga::front::wgsl::parse_str(&self.source)
            .unwrap_or_else(|e| panic!("WGSL parse failed in {}: {}", self.label, e.emit_to_string(&self.source)));
        let mut validator = wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::empty(),
        );
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("WGSL validation failed in {}: {e:?}", self.label));
        module
    }

    fn verify_early_z_preserved(&self) {
        let module = self.verify();
        let writes_depth = module.types.iter().any(|(_, ty)| match &ty.inner {
            wgpu::naga::TypeInner::Struct { members, .. } => members
                .iter()
                .any(|m| m.binding == Some(wgpu::naga::Binding::BuiltIn(wgpu::naga::BuiltIn::FragDepth))),
            _ => false,
        });
        assert!(
            !writes_depth,
            "{} must use vertex Reversed-Z without BuiltIn::FragDepth to preserve Hardware Early-Z",
            self.label
        );
    }
}

#[test]
fn test_all_five_wgsl_pipelines_pass_naga_full_validation() {
    for (label, body) in [
        ("packed_quad.wgsl", PACKED_QUAD_WGSL),
        ("free_quad.wgsl", FREE_QUAD_WGSL),
        ("module_instance.wgsl", MODULE_INSTANCE_WGSL),
    ] {
        let assembled = RadianceOpticsWgsl::solar(EmbeddedWgsl::new(body)).assemble();
        WgslInspection::new(label, assembled).verify_early_z_preserved();
    }
    for (label, body) in [
        ("firmament_lut.wgsl", FIRMAMENT_LUT_WGSL),
        ("monitor_blit.wgsl", MONITOR_BLIT_WGSL),
        ("cockpit_screen.wgsl", COCKPIT_SCREEN_WGSL),
    ] {
        WgslInspection::new(label, EmbeddedWgsl::new(body).assemble()).verify_early_z_preserved();
    }
}

#[test]
fn test_free_quad_wgsl_passes_glow_and_holo_discriminants_with_flat_interpolation() {
    let assembled = FlatGlowWgsl::new(RadianceOpticsWgsl::solar(EmbeddedWgsl::new(FREE_QUAD_WGSL))).assemble();
    let module = WgslInspection::new("free_quad.wgsl", assembled).verify();
    for field in ["glow", "holo"] {
        let flat = module.types.iter().any(|(_, ty)| match &ty.inner {
            wgpu::naga::TypeInner::Struct { members, .. } => members.iter().any(|m| {
                m.name.as_deref() == Some(field)
                    && matches!(
                        m.binding,
                        Some(wgpu::naga::Binding::Location {
                            interpolation: Some(wgpu::naga::Interpolation::Flat),
                            ..
                        })
                    )
            }),
            _ => false,
        });
        assert!(flat, "VsOut.{field} in free_quad.wgsl must be @interpolate(flat) in Naga IR");
    }
}

#[test]
#[should_panic(expected = "@interpolate(flat)")]
fn test_flat_glow_wgsl_decorator_fails_fast_when_glow_is_interpolated() {
    let decoy = "// @interpolate(flat) glow: f32\nstruct VsOut { @location(4) uv_glow: vec3<f32>, };";
    let _ = FlatGlowWgsl::new(EmbeddedWgsl::new(decoy)).assemble();
}

#[test]
#[should_panic(expected = "@interpolate(flat)")]
fn test_flat_glow_wgsl_decorator_fails_fast_when_holo_is_not_flat() {
    let decoy = "struct VsOut { @location(5) @interpolate(flat) glow: f32, @location(6) holo: f32, };";
    let _ = FlatGlowWgsl::new(EmbeddedWgsl::new(decoy)).assemble();
}

#[test]
fn test_free_quad_wgsl_preserves_mip0_sdf_crispness_and_porter_duff_halo_compositing() {
    assert!(
        FREE_QUAD_WGSL.contains("sdf_median(t0.r, t0.g, t0.b)"),
        "Fragment shader must evaluate 3-channel MSDF median for razor-sharp corners"
    );
    assert!(
        FREE_QUAD_WGSL.contains("smoothstep(0.41 - aa, 0.41 + aa, t0.a)"),
        "Daylight halo must sample true Euclidean SDF alpha channel without MSDF corner spikes"
    );
    assert!(
        FREE_QUAD_WGSL.contains("log2(max(duv * 4.0, 1.0))"),
        "SDF fragment shader must keep mip-0 (lod=0) for all readable >=4px glyphs instead of box-filtered mip blurring"
    );
    assert!(
        FREE_QUAD_WGSL.contains("0.18 / SDF_SPREAD"),
        "4-tap RGSS SDF AA must match sub-pixel Nyquist width without double-blurring small stems"
    );
    assert!(
        FREE_QUAD_WGSL.contains("fill_a + halo_a * (1.0 - fill_a)"),
        "Daylight halo must composite glyph-over-outline via Porter-Duff so antialiased strokes never darken"
    );
}
