use super::{
    EmbeddedWgsl, RadianceOpticsWgsl, WgslProgram, FIRMAMENT_LUT_WGSL, FREE_QUAD_WGSL,
    MODULE_INSTANCE_WGSL, MONITOR_BLIT_WGSL, PACKED_QUAD_WGSL,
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
    ] {
        WgslInspection::new(label, EmbeddedWgsl::new(body).assemble()).verify();
    }
}
